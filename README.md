<p align="center">
  <img src="assets/logo.svg" alt="LinkFinder-RS: JavaScript endpoint discovery" width="760">
</p>

<p align="center">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
  <img alt="Rust edition 2021" src="https://img.shields.io/badge/Rust%20edition-2021-orange.svg">
  <img alt="4 direct Rust dependencies" src="https://img.shields.io/badge/direct%20dependencies-4-blue.svg">
  <img alt="16 tests passing" src="https://img.shields.io/badge/tests-16%20passing-brightgreen.svg">
  <img alt="Benchmark parity verified for 15 workloads" src="https://img.shields.io/badge/benchmark%20parity-15%20workloads%20verified-brightgreen.svg">
</p>

<p align="center"><sub>Release and download badges will be activated when a release is available.</sub></p>

<p align="center">
  <a href="https://github.com/opendeveloper-ai/LinkFinder-RS/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/opendeveloper-ai/LinkFinder-RS"></a>
</p>

<p align="center">
  <a href="https://github.com/opendeveloper-ai/LinkFinder-RS/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/opendeveloper-ai/LinkFinder-RS/actions/workflows/ci.yml/badge.svg"></a>
</p>

<!-- Activate after the first non-draft release.
[![Latest release](https://img.shields.io/github/v/release/opendeveloper-ai/LinkFinder-RS)](https://github.com/opendeveloper-ai/LinkFinder-RS/releases/latest)
[![Release downloads](https://img.shields.io/github/downloads/opendeveloper-ai/LinkFinder-RS/latest/total)](https://github.com/opendeveloper-ai/LinkFinder-RS/releases/latest)
-->

# LinkFinder-RS

[GitHub repository](https://github.com/opendeveloper-ai/LinkFinder-RS)

LinkFinder-RS scans JavaScript source for URL and endpoint-like strings. This Rust implementation preserves the endpoint pattern and CLI workflow of the original Python LinkFinder while adding parallel local-file scanning and deterministic output.

> Use it only on code and systems you own or are authorized to assess. Network modes make HTTP requests to the URL you provide and, with `--domain`, to JavaScript files referenced by that page.

## Features

- Extracts absolute URLs, root and relative paths, REST-style paths, and common web resource filenames.
- Scans a JavaScript file, a directory tree, a wildcard match, standard input, or an HTTP(S) URL.
- Reads independent local JavaScript files in parallel.
- Deduplicates endpoints across inputs and prints them in stable sorted order.
- Filters matches with `--regex`.
- Writes plain CLI output or an escaped HTML report.
- Supports cookies for HTTP requests.
- Uses the Rust standard library with four direct dependencies: `clap`, `regex`, `reqwest`, and `rayon`.

## Installation and quick start

Install a Rust toolchain with Cargo, then build from this checkout:

```sh
cargo build --release --locked
```

On Windows, run `target\release\linkfinder.exe`; on Linux and macOS, the expected path is `target/release/linkfinder`. See [installation details](docs/INSTALLATION.md) for source builds and [releases](https://github.com/opendeveloper-ai/LinkFinder-RS/releases) for platform archives when available.

Scan a local JavaScript file and print endpoints:

```sh
linkfinder --input ./app.js --output cli
```

Scan a directory recursively and write an HTML report:

```sh
linkfinder --input ./dist --output ./endpoints.html
```

Filter output to API paths:

```sh
linkfinder --input './dist/*.js' --regex '^/api/' --output cli
```

The executable name in examples assumes it is on `PATH`. Otherwise use its path under `target/release`. More examples are in [Usage](docs/USAGE.md).

## CLI options

| Option | Default | Description |
| --- | --- | --- |
| `-i`, `--input <INPUT>` | Required | Local `.js` file, directory, wildcard, `-` for standard input, or HTTP(S) URL. |
| `-o`, `--output <OUTPUT>` | `cli` | Print endpoints when set to `cli`; any other value is the HTML report path. |
| `-r`, `--regex <REGEX>` | None | Keep endpoints matching this Rust regular expression. |
| `-d`, `--domain` | Off | For an HTTP(S) page input, fetch and scan its referenced JavaScript files. |
| `-c`, `--cookies <COOKIES>` | Empty | Send this Cookie header with HTTP requests. |
| `-h`, `--help` | — | Show help. |
| `-V`, `--version` | — | Show version. |

The HTTP client timeout is currently fixed at 30 seconds. `--domain` scans script tags found on the supplied page; it does not recursively crawl discovered endpoints.

## Demo

Pipe JavaScript into the scanner:

```powershell
"const api = '/api/users';" | .\target\release\linkfinder.exe --input - --output cli
```

Expected output:

```text
/api/users
```

The command was checked against the release executable. The supplied social preview is [assets/social-preview.jpg](assets/social-preview.jpg); it is artwork, not a product screenshot. No fabricated screenshots are included.

## Platform support

| Platform | Status |
| --- | --- |
| Windows x64 (`x86_64-pc-windows-msvc`) | Locally tested on Windows 11 x64; [hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561). |
| Linux x64 (`x86_64-unknown-linux-gnu`) | [Hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561). |
| Linux ARM64 (`aarch64-unknown-linux-gnu`) | [Hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561). |
| macOS Intel (`x86_64-apple-darwin`) | [Hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561). |
| macOS Apple Silicon (`aarch64-apple-darwin`) | [Hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561). |

The [CI workflow](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/workflows/ci.yml) builds, tests, and smoke-tests each native target. All five targets passed in the linked run. **No public release binaries are available yet.** The tag-triggered release workflow creates a draft only; a maintainer must review and publish it before downloads are available.

Release archives are named `linkfinder-rs-VERSION-TARGET.zip` on Windows and `linkfinder-rs-VERSION-TARGET.tar.gz` on Linux and macOS. Each release includes `SHA256SUMS.txt`; verify downloads with `sha256sum -c SHA256SUMS.txt` on Linux/macOS, or `Get-FileHash -Algorithm SHA256 <archive>` in PowerShell and compare the result with its entry in the manifest. Linux binaries target glibc and may not run on systems with an older glibc than the Ubuntu 24.04 build environment. See [release and platform details](docs/RELEASING.md).

## Benchmarks

The benchmark compares the original Python CLI, the preserved pre-P1 Rust executable, and the optimized Rust executable. It uses the same generated local files for all implementations, verifies normalized endpoint-set parity before timing and on every warm-up and measured run, and reports end-to-end CLI runtime.

At 128 MiB, measured on Windows 11 x64, AMD64, Intel Core i3-1215U, 8 logical CPUs, Python 3.14.10, and rustc 1.95.0:

| Workload | Files | Endpoints | Python median | Baseline Rust median | Optimized Rust median | Baseline → optimized | Python → optimized |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| One minified file | 1 | 32,774 | 2.836 s | 0.756 s | 0.421 s | 1.80× | 6.74× |
| Many files | 128 | 32,859 | 6.455 s | 0.700 s | 0.185 s | 3.79× | 34.90× |
| Endpoint-heavy corpus | 32 | 1,061,013 | 16.665 s | 24.568 s | 7.801 s | 3.15× | 2.14× |

Across all 15 profile/size combinations (1, 4, 16, 64, and 128 MiB for each profile), the baseline-Rust/optimized-Rust ratio has a **2.27× geometric mean** and **2.12× median**. These are separate from Python-vs-Rust results: Python/optimized Rust at 128 MiB was 6.74×, 34.90×, and 2.14× for the three profiles above.

Peak working set at 128 MiB, sampled from process high-water counters during the ten measured runs:

| Workload | Baseline Rust | Optimized Rust | Change |
| --- | ---: | ---: | ---: |
| One minified file | 139.4 MiB | 138.5 MiB | About the same; the source file itself is held in memory. |
| Many files | 140.7 MiB | 19.7 MiB | About 86% lower. |
| Endpoint-heavy corpus | 264.8 MiB | 179.2 MiB | About 32% lower. |

The Python CLI receives one wildcard invocation for the 128-file profile and processes the matched file URLs serially. The Rust CLI receives the same wildcard in one invocation and scans independent files with Rayon. Thus the multi-file comparison is a fair end-to-end workflow comparison on the same inputs, but its speedup includes Rust parallelism and does not isolate the regex engine.

All timings include process startup, input reading, extraction, output formatting, and writing captured output. Dataset generation and endpoint normalization are outside the timed interval. The 128 MiB single-file and endpoint-heavy cases show the source and endpoint-set memory costs that remain. Results are specific to this machine and synthetic workloads; see [benchmark methodology](docs/BENCHMARKS.md) and the [raw JSON](benchmarks/results/benchmark-results.json).

## Documentation

- [Installation](docs/INSTALLATION.md)
- [Usage](docs/USAGE.md)
- [Development and tests](docs/DEVELOPMENT.md)
- [Benchmark methodology](docs/BENCHMARKS.md)
- [FAQ](docs/FAQ.md)
- [Release checklist](docs/RELEASING.md)
- [Changelog](CHANGELOG.md)
- [Contribution guide](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Upstream Python README archive](docs/UPSTREAM_README.md)

## GitHub social preview

The prepared image is `assets/social-preview.jpg` (1280 × 640, under 1 MB). Configure it in the [LinkFinder-RS repository](https://github.com/opendeveloper-ai/LinkFinder-RS) under **Settings → General → Social preview**.

## Security notice

LinkFinder-RS is a discovery aid, not a vulnerability scanner or proof that an endpoint is reachable. Review output before testing it. Only scan authorized material. When using HTTP mode, the tool contacts the supplied URL; with `--domain`, it also requests script URLs present in the page. Cookies are sent in request headers and should not be placed in shared command logs or issue reports. See [SECURITY.md](SECURITY.md).

## Attribution and license

This Rust implementation is based on the endpoint-discovery workflow and matching pattern of [LinkFinder by Gerben Janssen van Doorn](https://github.com/GerbenJavado/LinkFinder). The original Python source remains in `linkfinder.py` and was not modified for this Rust implementation or its benchmarks. The repository license is MIT; see [LICENSE](LICENSE).

## Contributing and roadmap

Bug reports, reproducible performance observations, and focused pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first. The next planned work is confirming native CI results, broader real-world parity corpora, and continued memory-safe large-input work. Release binaries remain draft-only until reviewed and published by a maintainer.
