# FAQ

## Does this tool test endpoints or find vulnerabilities?

No. It extracts endpoint-like strings from JavaScript. It does not validate that a route exists, assess access controls, or prove a vulnerability.

## Does a local scan contact a website?

No. Local file, directory, wildcard, and JavaScript standard-input modes do not make HTTP requests. HTTP(S) input fetches the URL you provide. With `--domain`, the program also fetches script sources referenced by the page.

## Is `--domain` a recursive crawler?

No. It reads a page's script tags, resolves their `src` values, fetches those scripts in parallel, and scans them. It does not follow endpoints discovered in the scripts.

## Can I scan a directory?

Yes. A directory input is traversed recursively for `.js` files. Wildcard inputs are supported too; quote wildcard patterns in shell commands so they reach the CLI unchanged.

## Why is output sorted?

The program deduplicates results globally and sorts them before output, which gives deterministic CLI and report contents even when files are scanned in parallel.

## Does it support Burp XML input?

The original Python CLI has Burp XML support. The Rust CLI does not currently implement it. See the archived [upstream README](UPSTREAM_README.md) for original Python usage.

## Are Linux and macOS supported?

The code uses Rust and cross-platform libraries, and build instructions are supplied. Only Windows 11 x64 has been verified for this repository; Linux and macOS builds are not yet confirmed.

## Why is Python required for the benchmark?

The benchmark runs the original `linkfinder.py` as the reference. That CLI imports `jsbeautifier` at startup, even in CLI output mode. Install it into a local virtual environment using the repository's `requirements.txt`; no global Python installation is needed.

## Where are benchmark results?

See [`benchmark-results.md`](../benchmarks/results/benchmark-results.md) for the summary and [`benchmark-results.json`](../benchmarks/results/benchmark-results.json) for raw timings and environment data. The pre-P1 historical result remains in `benchmarks/results/benchmark-baseline-v0.1.*`.
