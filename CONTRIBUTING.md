# Contributing

Thanks for helping improve LinkFinder-RS. The original Python LinkFinder remains in this repository as the source reference. Keep its source and upstream attribution intact.

## Before opening a change

- Search [existing issues](https://github.com/opendeveloper-ai/LinkFinder-RS/issues) and [pull requests](https://github.com/opendeveloper-ai/LinkFinder-RS/pulls) before opening a report.
- For bugs, include the exact command, a small sanitized input, expected output, actual output, and platform/toolchain details.
- Never include real credentials, session cookies, private URLs, or customer JavaScript.
- Keep runtime changes focused and do not add dependencies without explaining why the standard library and current crates are insufficient.
- Preserve endpoint matching and global deterministic output. Add a regression test for behavior changes.

## Local checks

Run:

```sh
cargo fmt --check
cargo check --offline
cargo test --offline
cargo build --release --offline
```

The tests include local-only HTTP integration cases. Do not replace them with external services. If changing extraction or performance code, run the benchmark with Python's original dependency in a virtual environment and require endpoint parity.

## Pull requests

Explain the problem, behavior change, test commands and results, and any benchmark comparison. Document platform verification precisely. Keep `Cargo.lock`, historical benchmark results, and the saved baseline executable intact unless a maintainer explicitly approves a baseline refresh.

## Current roadmap

- Verify Linux and macOS builds and test suites.
- Add platform CI in the L3 stage after supported platform runners are verified.
- Expand parity corpora with sanitized real-world fixtures.
- Continue memory-safe large-input improvements without splitting arbitrary JavaScript chunks.
