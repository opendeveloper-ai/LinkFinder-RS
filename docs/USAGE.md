# Usage

Run `linkfinder --help` to see the options supported by the executable.

## Local files

Scan one JavaScript file:

```sh
linkfinder --input ./public/app.js --output cli
```

Scan a directory recursively. Only `.js` files are read:

```sh
linkfinder --input ./public --output cli
```

Scan a wildcard. Quote the wildcard so the program receives it directly:

```sh
linkfinder --input './public/*.js' --output cli
```

The implementation expands supported `*` and `?` patterns, then scans matching JavaScript files. Wildcards are not shell-expanded by the application itself; quoting them is the portable approach.

## Standard input

Pass JavaScript text on standard input with `--input -`:

```sh
cat app.js | linkfinder --input - --output cli
```

PowerShell:

```powershell
Get-Content -Raw .\app.js | .\target\release\linkfinder.exe --input - --output cli
```

When every non-empty input line is an HTTP(S) URL, the Rust CLI treats the lines as URL inputs. Otherwise it scans the supplied text as JavaScript.

## HTTP input and script-page mode

Fetch a JavaScript URL directly:

```sh
linkfinder --input https://example.test/assets/app.js --output cli
```

For an HTML page, `--domain` fetches the page and scans JavaScript files referenced by its `<script src>` tags:

```sh
linkfinder --input https://example.test/ --domain --output cli
```

Relative script paths are resolved against the page URL. Absolute-path script sources are resolved against the origin. This is one page-to-script pass; it does not recursively crawl endpoints found in those scripts. HTTP requests use a fixed 30-second timeout.

## Filtering

`--regex` filters the extracted endpoint text using Rust's `regex` syntax:

```sh
linkfinder --input './public/*.js' --regex '^/api/' --output cli
```

The expression is applied to each extracted endpoint. It does not replace the built-in endpoint matching pattern.

## Cookies

Send a Cookie header with HTTP requests:

```sh
linkfinder --input https://example.test/app.js --cookies 'session=VALUE' --output cli
```

Avoid saving real credentials in shell history, shared scripts, or issue reports.

## HTML output

Any output value other than `cli` is treated as an HTML report path:

```sh
linkfinder --input ./public --output ./endpoints.html
```

Endpoint text is HTML-escaped before it is written. Output is globally deduplicated and sorted, so each unique endpoint appears once in stable order.

## Differences from the original Python CLI

The Rust CLI does not implement Burp XML input, a custom request timeout option, or Python's beautified context report. The Rust report is an escaped endpoint list. The original Python CLI remains in `linkfinder.py` and is used as the benchmark reference; it has not been modified.
