# Changelog

Changes are recorded here for the Rust implementation. The original Python project files remain unchanged.

## 0.1.0 — unreleased

- Added the Rust CLI for local JavaScript, standard input, HTTP(S), and page-referenced script scanning.
- Added deterministic global endpoint deduplication, regex filtering, and escaped HTML reports.
- Added local-only HTTP integration tests alongside the original Rust unit tests.
- Optimized endpoint deduplication, independent local-file reading and scanning, and buffered report output.
- Added parity-checked Python-versus-Rust and baseline-versus-optimized benchmark tooling and measurements.
- Added native five-platform GitHub Actions CI and draft-only release packaging with checksums and build provenance attestations.
