# Development

## Repository layout

- `src/main.rs` — Rust CLI, endpoint matching, file and HTTP processing, report output, and Rust tests.
- `src/template.html` — Rust HTML report template.
- `linkfinder.py`, `setup.py`, `requirements.txt`, `test_parser.py` — original Python LinkFinder and its project files. Keep these upstream files intact.
- `benchmarks/` — standalone standard-library benchmark harness, methodology, and results.
- `assets/` — project logo assets and supplied social preview image.

The Rust crate has four direct dependencies: `clap`, `regex`, `reqwest`, and `rayon`. Do not add a dependency for routine implementation work without first revisiting the project's dependency policy.

## Local validation

Run the same checks used for the validated v0.1/P1 source:

```sh
cargo fmt --check
cargo check --offline
cargo test --offline
cargo build --release --offline
```

The test suite includes local-only standard-library HTTP server tests. They cover direct JavaScript fetches, page-to-script resolution, cookies, parallel script requests, HTTP errors, endpoint extraction, and report escaping. No external website is contacted by the tests.

For an ordinary CLI smoke test after building:

```sh
./target/release/linkfinder --help
```

Use `target\release\linkfinder.exe` on Windows.

## Safe matching changes

The built-in regex runs with Rust verbose mode. A literal `#` must remain escaped. Preserve the original endpoint exclusions and the regression cases in `src/main.rs`. Do not split arbitrary JavaScript byte ranges to parallelize one file: an endpoint can cross a split boundary. Current parallel extraction distributes independent files and sorts the globally deduplicated set at the end.

## Benchmark development

See [BENCHMARKS.md](BENCHMARKS.md). The benchmark uses the original Python CLI and a saved pre-P1 Rust executable. Keep `benchmarks/results/benchmark-baseline-v0.1.*` and `target/release/linkfinder-baseline-v0.1.exe` intact when rebuilding the current release executable. The executable is a local ignored artifact and is not committed; reproduce it from the pre-P1 source revision when setting up a new checkout.

The benchmark requires the original Python dependency `jsbeautifier`; use a local virtual environment as described in the benchmark guide. Its input generation is outside timed intervals. Every accepted CLI run must pass endpoint-set parity.

## Platform status

Windows 11 x64 is the verified development platform. Linux and macOS instructions exist, but their builds and test suites remain unverified. There is no CI workflow yet.
