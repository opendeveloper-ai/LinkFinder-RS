# Security policy

## Scope

LinkFinder-RS extracts endpoint-like strings. It is not a vulnerability scanner and does not establish whether an endpoint is reachable or exploitable.

## Safe use

Only scan code and systems you own or have explicit authorization to assess. HTTP input makes a request to the specified URL; `--domain` also requests script URLs found in the page. Cookies are sent as request headers. Keep credentials out of terminal recordings, shell history, benchmark artifacts, and public reports.

## Reporting a vulnerability

The official repository is [opendeveloper-ai/LinkFinder-RS](https://github.com/opendeveloper-ai/LinkFinder-RS). If GitHub private vulnerability reporting is enabled there, use its [private advisory form](https://github.com/opendeveloper-ai/LinkFinder-RS/security/advisories/new). Its availability has not been verified. Do not post credentials, exploit payloads, or sensitive target details in a public issue. If private reporting is unavailable, contact a maintainer through a private route published in the repository before sharing sensitive information.

## Dependency and build review

The Rust dependency list is in `Cargo.toml` and locked by `Cargo.lock`. Review dependency updates and build changes before using the executable in a sensitive environment.
