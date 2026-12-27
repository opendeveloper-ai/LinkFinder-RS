use clap::Parser;
use rayon::prelude::*;
use regex::Regex;
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, COOKIE};
use reqwest::Url;
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::Duration;

const ENDPOINT_PATTERN: &str = r#"(?x)
(?:"|')
(
 (?:
   (?:[a-zA-Z]{1,10}://|//)[^"'/]{1,}\.[a-zA-Z]{2,}[^"']{0,}
  |(?:/|\.\./|\./)[^"'><,;| *()(%%$^/\\\[\]][^"'><,;|()]{1,}
  |[a-zA-Z0-9_\-/]{1,}/[a-zA-Z0-9_\-/.]{1,}\.(?:[a-zA-Z]{1,4}|action)(?:[?\#][^"|']{0,}|)
  |[a-zA-Z0-9_\-/]{1,}/[a-zA-Z0-9_\-/]{3,}(?:[?\#][^"|']{0,}|)
  |[a-zA-Z0-9_\-]{1,}\.(?:php|asp|aspx|jsp|json|action|html|js|txt|xml)(?:[?\#][^"|']{0,}|)
 )
)
(?:"|')"#;

#[derive(Parser, Debug)]
#[command(name = "linkfinder", version = "0.1.0")]
struct Args {
    #[arg(short, long)]
    input: String,
    #[arg(short, long, default_value = "cli")]
    output: String,
    #[arg(short, long)]
    regex: Option<String>,
    #[arg(short, long)]
    domain: bool,
    #[arg(short, long, default_value = "")]
    cookies: String,
}

fn add_endpoints(
    content: &str,
    pattern: &Regex,
    filter: Option<&Regex>,
    found: &mut HashSet<String>,
) {
    for captures in pattern.captures_iter(content) {
        let value = captures.get(1).unwrap().as_str();
        if filter.is_none_or(|r| r.is_match(value)) && !found.contains(value) {
            found.insert(value.to_owned());
        }
    }
}

fn sorted_endpoints(found: HashSet<String>) -> Vec<String> {
    let mut endpoints: Vec<_> = found.into_iter().collect();
    endpoints.sort_unstable();
    endpoints
}

#[cfg(test)]
fn endpoints(content: &str, pattern: &Regex, filter: Option<&Regex>) -> Vec<String> {
    let mut found = HashSet::new();
    add_endpoints(content, pattern, filter, &mut found);
    sorted_endpoints(found)
}

#[cfg(test)]
fn escape_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn script_sources(html: &str) -> Vec<String> {
    let tag_re = Regex::new(r"(?is)<script\b[^>]*>").unwrap();
    let src_re = Regex::new(r#"(?is)\bsrc\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#).unwrap();
    let mut out = BTreeSet::new();
    for tag in tag_re.find_iter(html) {
        if let Some(c) = src_re.captures(tag.as_str()) {
            if let Some(v) = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3)) {
                out.insert(v.as_str().to_string());
            }
        }
    }
    out.into_iter().collect()
}

fn resolve_script_urls(base: &Url, html: &str) -> Vec<Url> {
    let mut urls = BTreeSet::new();
    for src in script_sources(html) {
        if let Ok(url) = base.join(&src) {
            if matches!(url.scheme(), "http" | "https") {
                urls.insert(url.to_string());
            }
        }
    }
    urls.into_iter()
        .filter_map(|s| Url::parse(&s).ok())
        .collect()
}

fn fetch(client: &Client, url: &Url) -> Result<String, String> {
    let response = client
        .get(url.clone())
        .send()
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    response.text().map_err(|e| e.to_string())
}

fn is_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

fn wildcard_match(pattern: &[u8], text: &[u8]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    if pattern.starts_with(b"**/") {
        return wildcard_match(&pattern[3..], text)
            || text
                .iter()
                .enumerate()
                .any(|(i, b)| *b == b'/' && wildcard_match(pattern, &text[i + 1..]));
    }
    match pattern[0] {
        b'*' => {
            wildcard_match(&pattern[1..], text)
                || (!text.is_empty() && text[0] != b'/' && wildcard_match(pattern, &text[1..]))
        }
        b'?' => !text.is_empty() && text[0] != b'/' && wildcard_match(&pattern[1..], &text[1..]),
        c => !text.is_empty() && c == text[0] && wildcard_match(&pattern[1..], &text[1..]),
    }
}

fn glob_root_and_pattern(input: &str) -> Result<(PathBuf, String), String> {
    let normalized = input.replace('\\', "/");
    let wildcard_at = normalized
        .find(['*', '?'])
        .ok_or_else(|| "not a glob".to_string())?;
    match normalized[..wildcard_at].rfind('/') {
        Some(index) => {
            let root = if index == 0 {
                "/"
            } else {
                &normalized[..index]
            };
            Ok((PathBuf::from(root), normalized[index + 1..].to_string()))
        }
        None => Ok((PathBuf::from("."), normalized)),
    }
}

fn expand_glob(input: &str) -> Result<Vec<PathBuf>, String> {
    let (root, pattern) = glob_root_and_pattern(input)?;
    if !root.exists() {
        return Err(format!("glob root does not exist: {}", root.display()));
    }
    fn walk(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(&path, files)?;
            } else if path.is_file() {
                files.push(path);
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(&root, &mut files).map_err(|e| e.to_string())?;
    let mut matches: Vec<_> = files
        .into_iter()
        .filter(|p| {
            p.extension().is_some_and(|e| e.eq_ignore_ascii_case("js"))
                && p.strip_prefix(&root).ok().is_some_and(|relative| {
                    let relative = relative.to_string_lossy().replace('\\', "/");
                    wildcard_match(pattern.as_bytes(), relative.as_bytes())
                })
        })
        .collect();
    matches.sort();
    if matches.is_empty() {
        return Err(format!("glob matched no JavaScript files: {input}"));
    }
    Ok(matches)
}

fn local_files(input: &str) -> Result<Vec<PathBuf>, String> {
    let path = Path::new(input);
    if input.contains('*') || input.contains('?') {
        return expand_glob(input);
    }
    if !path.exists() {
        return Err(format!("input path does not exist: {input}"));
    }
    let mut files = Vec::new();
    if path.is_dir() {
        fn walk(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
            for entry in fs::read_dir(dir)? {
                let p = entry?.path();
                if p.is_dir() {
                    walk(&p, files)?;
                } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("js")) {
                    files.push(p);
                }
            }
            Ok(())
        }
        walk(path, &mut files).map_err(|e| e.to_string())?;
    } else if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("js"))
    {
        files.push(path.to_path_buf());
    } else {
        return Err(format!("input file is not a .js file: {input}"));
    }
    files.sort();
    Ok(files)
}

fn process_url_input(
    client: &Client,
    url: &Url,
    domain: bool,
) -> Result<Vec<(String, String)>, String> {
    if is_domain_page(url, domain) {
        let page = fetch(client, url)?;
        let scripts = resolve_script_urls(url, &page);
        let fetched: Vec<_> = scripts
            .par_iter()
            .map(|script| (script.to_string(), fetch(client, script)))
            .collect();
        let mut inputs = Vec::new();
        for (script, result) in fetched {
            match result {
                Ok(text) => inputs.push((script, text)),
                Err(error) => eprintln!("linkfinder: failed to fetch script {script}: {error}"),
            }
        }
        Ok(inputs)
    } else {
        Ok(vec![(url.to_string(), fetch(client, url)?)])
    }
}

fn is_domain_page(url: &Url, domain: bool) -> bool {
    domain && !url.path().to_ascii_lowercase().ends_with(".js")
}

fn stdin_urls(data: &str) -> Option<Vec<&str>> {
    let lines: Vec<_> = data
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    (!lines.is_empty() && lines.iter().all(|line| is_url(line))).then_some(lines)
}

fn extract_sources_parallel(
    inputs: &[(String, String)],
    pattern: &Regex,
    filter: Option<&Regex>,
) -> Vec<String> {
    let found = inputs
        .par_iter()
        .fold(HashSet::new, |mut found, (_, text)| {
            add_endpoints(text, pattern, filter, &mut found);
            found
        })
        .reduce(HashSet::new, |mut left, right| {
            left.extend(right);
            left
        });
    sorted_endpoints(found)
}

fn extract_files_parallel(
    paths: &[PathBuf],
    pattern: &Regex,
    filter: Option<&Regex>,
) -> Result<Vec<String>, String> {
    let found = paths
        .par_iter()
        .try_fold(HashSet::new, |mut found, path| {
            let text =
                fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
            add_endpoints(&text, pattern, filter, &mut found);
            Ok::<_, String>(found)
        })
        .try_reduce(HashSet::new, |mut left, right| {
            left.extend(right);
            Ok(left)
        })?;
    Ok(sorted_endpoints(found))
}

fn write_html_escaped<W: Write>(writer: &mut W, value: &str) -> io::Result<()> {
    for character in value.chars() {
        match character {
            '&' => writer.write_all(b"&amp;")?,
            '<' => writer.write_all(b"&lt;")?,
            '>' => writer.write_all(b"&gt;")?,
            '"' => writer.write_all(b"&quot;")?,
            '\'' => writer.write_all(b"&#39;")?,
            other => {
                let mut buffer = [0; 4];
                writer.write_all(other.encode_utf8(&mut buffer).as_bytes())?;
            }
        }
    }
    Ok(())
}

fn write_html_report<W: Write>(writer: &mut W, all: &[String]) -> io::Result<()> {
    let template = include_str!("template.html").replace("{{COUNT}}", &all.len().to_string());
    let (prefix, suffix) = template
        .split_once("{{CONTENT}}")
        .expect("report template must contain {{CONTENT}}");
    writer.write_all(prefix.as_bytes())?;
    if all.is_empty() {
        writer.write_all(b"<p>No endpoints were found.</p>")?;
    } else {
        writer.write_all(b"<ul>")?;
        for endpoint in all {
            writer.write_all(b"<li>")?;
            write_html_escaped(writer, endpoint)?;
            writer.write_all(b"</li>")?;
        }
        writer.write_all(b"</ul>")?;
    }
    writer.write_all(suffix.as_bytes())
}

fn run() -> Result<(), String> {
    let args = Args::parse();
    let pattern =
        Regex::new(ENDPOINT_PATTERN).map_err(|e| format!("internal endpoint regex error: {e}"))?;
    let filter = args
        .regex
        .as_deref()
        .map(Regex::new)
        .transpose()
        .map_err(|e| format!("invalid --regex: {e}"))?;
    let mut builder = Client::builder().timeout(Duration::from_secs(30));
    if !args.cookies.is_empty() {
        let value = HeaderValue::from_str(&args.cookies)
            .map_err(|e| format!("invalid Cookie header: {e}"))?;
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, value);
        builder = builder.default_headers(headers);
    }
    let client = builder.build().map_err(|e| e.to_string())?;
    let mut local_paths = None;
    let mut inputs: Vec<(String, String)> = Vec::new();
    if args.input == "-" {
        let mut data = String::new();
        io::stdin()
            .read_to_string(&mut data)
            .map_err(|e| e.to_string())?;
        if let Some(lines) = stdin_urls(&data) {
            for line in lines {
                let url = Url::parse(line).map_err(|e| format!("invalid URL {line}: {e}"))?;
                inputs.extend(process_url_input(&client, &url, args.domain)?);
            }
        } else {
            inputs.push(("stdin".into(), data));
        }
    } else if is_url(&args.input) {
        let url = Url::parse(&args.input).map_err(|e| format!("invalid URL: {e}"))?;
        inputs.extend(process_url_input(&client, &url, args.domain)?);
    } else {
        local_paths = Some(local_files(&args.input)?);
    }
    let all = if let Some(paths) = local_paths {
        extract_files_parallel(&paths, &pattern, filter.as_ref())?
    } else {
        extract_sources_parallel(&inputs, &pattern, filter.as_ref())
    };
    if args.output == "cli" {
        let stdout = io::stdout();
        let mut output = BufWriter::new(stdout.lock());
        for e in &all {
            output
                .write_all(e.as_bytes())
                .and_then(|_| output.write_all(b"\n"))
                .map_err(|error| format!("cannot write stdout: {error}"))?;
        }
        output
            .flush()
            .map_err(|error| format!("cannot flush stdout: {error}"))?;
    } else {
        let file = fs::File::create(&args.output)
            .map_err(|error| format!("cannot write {}: {error}", args.output))?;
        let mut output = BufWriter::new(file);
        write_html_report(&mut output, &all)
            .and_then(|_| output.flush())
            .map_err(|error| format!("cannot write {}: {error}", args.output))?;
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("linkfinder: {e}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread::JoinHandle;

    fn local_server<F>(requests: usize, handler: F) -> (String, JoinHandle<(Vec<String>, usize)>)
    where
        F: Fn(&str) -> (u16, String) + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let handler = Arc::new(handler);
        let server = std::thread::spawn(move || {
            let active = Arc::new(AtomicUsize::new(0));
            let maximum = Arc::new(AtomicUsize::new(0));
            let mut workers = Vec::new();
            for _ in 0..requests {
                let (stream, _) = listener.accept().unwrap();
                let handler = Arc::clone(&handler);
                let active = Arc::clone(&active);
                let maximum = Arc::clone(&maximum);
                workers.push(std::thread::spawn(move || {
                    serve_connection(stream, handler, active, maximum)
                }));
            }
            let observed = workers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect();
            (observed, maximum.load(Ordering::SeqCst))
        });
        (format!("http://{address}"), server)
    }

    fn serve_connection<F>(
        mut stream: TcpStream,
        handler: Arc<F>,
        active: Arc<AtomicUsize>,
        maximum: Arc<AtomicUsize>,
    ) -> String
    where
        F: Fn(&str) -> (u16, String),
    {
        let mut request = Vec::new();
        let mut chunk = [0u8; 1024];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            let count = stream.read(&mut chunk).unwrap();
            if count == 0 {
                break;
            }
            request.extend_from_slice(&chunk[..count]);
        }
        let request = String::from_utf8_lossy(&request).into_owned();
        let current = active.fetch_add(1, Ordering::SeqCst) + 1;
        maximum.fetch_max(current, Ordering::SeqCst);
        let (status, body) = handler(&request);
        active.fetch_sub(1, Ordering::SeqCst);
        let reason = if status == 200 { "OK" } else { "Not Found" };
        write!(
            stream,
            "HTTP/1.1 {status} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        request
    }

    fn client_with_cookie() -> Client {
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, HeaderValue::from_static("session=integration-test"));
        Client::builder()
            .no_proxy()
            .default_headers(headers)
            .build()
            .unwrap()
    }

    #[test]
    fn direct_http_javascript_fetch_extracts_endpoints() {
        let (base, server) = local_server(1, |request| {
            assert!(request.starts_with("GET /app.js "));
            (200, "const api='/api/direct';".to_string())
        });
        let url = Url::parse(&format!("{base}/app.js")).unwrap();
        let client = Client::builder().no_proxy().build().unwrap();
        let inputs = process_url_input(&client, &url, false).unwrap();
        let observed = server.join().unwrap();
        assert_eq!(observed.0.len(), 1);
        assert_eq!(inputs.len(), 1);
        assert_eq!(endpoints(&inputs[0].1, &regex(), None), vec!["/api/direct"]);
    }

    #[test]
    fn domain_fetch_resolves_scripts_in_parallel_sends_cookies_and_renders_escaped_endpoints() {
        let (base, server) = local_server(3, |request| {
            assert!(request
                .to_ascii_lowercase()
                .contains("cookie: session=integration-test"));
            if request.starts_with("GET /page/index.html ") {
                (
                    200,
                    "<script src='scripts/relative.js'></script><script src='/absolute.js'></script>"
                        .to_string(),
                )
            } else {
                std::thread::sleep(Duration::from_millis(250));
                if request.starts_with("GET /page/scripts/relative.js ") {
                    (200, "let a='/api?x=1&y=2';".to_string())
                } else {
                    assert!(request.starts_with("GET /absolute.js "));
                    (200, "let b='/api/absolute';".to_string())
                }
            }
        });
        let url = Url::parse(&format!("{base}/page/index.html")).unwrap();
        let fetch_pool = rayon::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        let inputs = fetch_pool
            .install(|| process_url_input(&client_with_cookie(), &url, true))
            .unwrap();
        let (requests, maximum_parallel) = server.join().unwrap();
        assert_eq!(requests.len(), 3);
        assert!(requests
            .iter()
            .any(|request| request.starts_with("GET /page/scripts/relative.js ")));
        assert!(requests
            .iter()
            .any(|request| request.starts_with("GET /absolute.js ")));
        assert!(maximum_parallel >= 2, "script requests were not concurrent");
        assert_eq!(inputs.len(), 2);

        let found: BTreeSet<_> = inputs
            .iter()
            .flat_map(|(_, text)| endpoints(text, &regex(), None))
            .collect();
        assert_eq!(
            found,
            BTreeSet::from(["/api?x=1&y=2".to_string(), "/api/absolute".to_string()])
        );
        let mut report = Vec::new();
        write_html_report(&mut report, &found.iter().cloned().collect::<Vec<_>>()).unwrap();
        let report = String::from_utf8(report).unwrap();
        assert!(report.contains("/api?x=1&amp;y=2"));
        assert!(!report.contains("/api?x=1&y=2"));
    }

    #[test]
    fn http_error_status_is_returned_to_caller() {
        let (base, server) = local_server(1, |_| (404, "missing".to_string()));
        let url = Url::parse(&format!("{base}/missing.js")).unwrap();
        let client = Client::builder().no_proxy().build().unwrap();
        assert!(process_url_input(&client, &url, false).is_err());
        assert_eq!(server.join().unwrap().0.len(), 1);
    }

    fn regex() -> Regex {
        Regex::new(ENDPOINT_PATTERN).unwrap()
    }
    #[test]
    fn endpoint_extraction_regressions() {
        let got = endpoints(
            r#"fetch('/api/users'); x="https://example.com/a.js"; y='/assets/app.js'; z='users/listing'; q='./static/app.js';"#,
            &regex(),
            None,
        );
        assert!(got.contains(&"/api/users".into()));
        assert!(got.contains(&"https://example.com/a.js".into()));
        assert!(got.contains(&"/assets/app.js".into()));
        assert!(got.contains(&"users/listing".into()));
        assert!(got.contains(&"./static/app.js".into()));
        assert!(endpoints("x='api/users.js?x=a|b';", &regex(), None).is_empty());
    }
    #[test]
    fn regex_filtering() {
        assert_eq!(
            endpoints(
                "x='/api/users';y='/img/a.png';",
                &regex(),
                Some(&Regex::new("^/api").unwrap())
            ),
            vec!["/api/users"]
        );
    }
    #[test]
    fn deduplicates() {
        assert_eq!(
            endpoints("x='/api/users';y='/api/users';", &regex(), None).len(),
            1
        );
    }
    #[test]
    fn html_escaping() {
        assert_eq!(escape_html("<&>\"'"), "&lt;&amp;&gt;&quot;&#39;");
    }
    #[test]
    fn scripts_src_forms() {
        assert_eq!(
            script_sources(
                "<SCRIPT SRC='a.js'></SCRIPT><script src=\"b.js\"></script><script SRC=c.js>"
            ),
            vec!["a.js", "b.js", "c.js"]
        );
    }
    #[test]
    fn relative_resolution() {
        let base = Url::parse("https://example.test/path/page.html").unwrap();
        let got = resolve_script_urls(&base, "<script src='../a.js'></script><script src='/b.js'></script><script src='javascript:void(0)'></script>");
        assert_eq!(
            got.iter().map(Url::as_str).collect::<Vec<_>>(),
            vec!["https://example.test/a.js", "https://example.test/b.js"]
        );
    }
    #[test]
    fn glob_matching() {
        assert!(wildcard_match(b"*.js", b"app.js"));
        assert!(wildcard_match(b"src/**/*.js", b"src/x/y.js"));
        assert!(wildcard_match(b"src/*.js", b"src/a.js"));
        assert!(wildcard_match(b"src/**/*.js", b"src/a.js"));
        assert!(!wildcard_match(b"src/*.js", b"src/x/a.js"));
        assert!(wildcard_match(b"file?.js", b"file1.js"));
    }

    #[test]
    fn glob_root_handles_relative_and_windows_absolute_patterns() {
        let (root, pattern) = glob_root_and_pattern("*.js").unwrap();
        assert_eq!(root, PathBuf::from("."));
        assert_eq!(pattern, "*.js");

        let (root, pattern) = glob_root_and_pattern("src/*.js").unwrap();
        assert_eq!(root, PathBuf::from("src"));
        assert_eq!(pattern, "*.js");

        let (root, pattern) = glob_root_and_pattern(r"D:\projects\*.js").unwrap();
        assert_eq!(root, PathBuf::from("D:/projects"));
        assert_eq!(pattern, "*.js");
    }

    #[test]
    fn stdin_url_lines_are_classified_for_shared_url_pipeline() {
        assert_eq!(
            stdin_urls("  https://example.test/app.js\nhttp://example.test/page\n"),
            Some(vec![
                "https://example.test/app.js",
                "http://example.test/page"
            ])
        );
        assert_eq!(stdin_urls("const x = '/api';\nhttps://example.test"), None);
    }

    #[test]
    fn stdin_domain_urls_use_page_or_direct_javascript_mode() {
        let page = Url::parse("https://example.test/page").unwrap();
        let script = Url::parse("https://example.test/app.js").unwrap();
        assert!(is_domain_page(&page, true));
        assert!(!is_domain_page(&script, true));
        assert!(!is_domain_page(&page, false));
    }

    #[test]
    fn endpoint_extraction_runs_across_sources_and_deduplicates_globally() {
        let inputs = vec![
            ("one.js".to_string(), "a='/api/users';".to_string()),
            (
                "two.js".to_string(),
                "b='/api/users';c='https://example.test/v1';".to_string(),
            ),
        ];
        assert_eq!(
            extract_sources_parallel(&inputs, &regex(), None),
            vec![
                "/api/users".to_string(),
                "https://example.test/v1".to_string()
            ]
        );
    }

    #[test]
    fn parallel_file_scan_filters_deduplicates_globally_and_sorts_once() {
        let directory =
            std::env::temp_dir().join(format!("linkfinder-scan-test-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("one.js"), "a='/api/users';b='/api/alpha';").unwrap();
        fs::write(
            directory.join("two.js"),
            "a='/api/users';b='/ignored/path';c='/api/zebra';",
        )
        .unwrap();
        let filter = Regex::new("^/api").unwrap();
        let paths = local_files(directory.to_str().unwrap()).unwrap();
        let found = extract_files_parallel(&paths, &regex(), Some(&filter)).unwrap();
        assert_eq!(
            found,
            vec![
                "/api/alpha".to_string(),
                "/api/users".to_string(),
                "/api/zebra".to_string()
            ]
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn empty_results() {
        assert!(endpoints("const n = 1;", &regex(), None).is_empty());
    }
}
