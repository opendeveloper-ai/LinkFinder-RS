# Releasing

LinkFinder-RS uses GitHub Actions for five native builds. Pushing a `v*.*.*` tag starts tests and packaging, then creates a **draft** GitHub Release with the archives and checksums. The workflow never publishes the release. A maintainer must review the draft and publish it manually. **No public release binaries are available yet.**

## Before preparing a release

1. Confirm release access for the official [opendeveloper-ai/LinkFinder-RS repository](https://github.com/opendeveloper-ai/LinkFinder-RS). Keep its identity separate from the upstream Python repository.
2. Review changes, preserve the original Python files and historical benchmark artifacts, and confirm `Cargo.toml` and `Cargo.lock` agree.
3. Run locally:

   ```sh
   cargo fmt --check
   cargo check --offline
   cargo test --offline
   cargo build --release --offline
   ```

4. Run the benchmark from a local Python virtual environment when benchmark inputs or implementation change. Confirm parity and keep the baseline files unchanged.
5. Update `CHANGELOG.md` and the crate version in `Cargo.toml` for an approved release. Keep `Cargo.lock` committed and consistent.
6. Review the license, attribution, security guidance, and release notes.
7. Confirm all five CI jobs passed for the release commit before creating a version tag.

## Supported release targets

| Runner | Target | Archive | Verification status |
| --- | --- | --- | --- |
| `windows-2025` | `x86_64-pc-windows-msvc` | `linkfinder-rs-VERSION-x86_64-pc-windows-msvc.zip` | Local check and [hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561) |
| `ubuntu-24.04` | `x86_64-unknown-linux-gnu` | `linkfinder-rs-VERSION-x86_64-unknown-linux-gnu.tar.gz` | [Hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561) |
| `ubuntu-24.04-arm` | `aarch64-unknown-linux-gnu` | `linkfinder-rs-VERSION-aarch64-unknown-linux-gnu.tar.gz` | [Hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561) |
| `macos-15-intel` | `x86_64-apple-darwin` | `linkfinder-rs-VERSION-x86_64-apple-darwin.tar.gz` | [Hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561) |
| `macos-15` | `aarch64-apple-darwin` | `linkfinder-rs-VERSION-aarch64-apple-darwin.tar.gz` | [Hosted CI passed](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561) |

Linux archives are dynamically linked against glibc from Ubuntu 24.04. A binary may not run on a Linux distribution with an older glibc; build from source there if needed. macOS builds use the deployment target provided by the native GitHub-hosted runner and are not cross-compiled.

## Download and verify

After a maintainer publishes a reviewed release, download the archive matching your operating system and architecture plus `SHA256SUMS.txt` from the [Releases page](https://github.com/opendeveloper-ai/LinkFinder-RS/releases). On Linux and macOS, place both in the same directory and run:

```sh
sha256sum -c SHA256SUMS.txt
```

On Windows PowerShell, calculate the archive hash and compare it with the matching line in `SHA256SUMS.txt`:

```powershell
Get-FileHash -Algorithm SHA256 .\linkfinder-rs-VERSION-x86_64-pc-windows-msvc.zip
```

## Draft review and publication

The release workflow requires an existing pushed tag and a version matching `Cargo.toml`. All five matrix builds and tests must succeed. The publishing job verifies exactly five archives, writes a SHA-256 manifest, creates GitHub artifact provenance attestations, and uses GitHub CLI to create a draft with generated release notes. It does not create tags or publish releases. No public release binaries are available until a maintainer reviews and manually publishes a draft. Do not mark it latest until the release is ready.

## GitHub setup and CI status

- CI workflow: [`.github/workflows/ci.yml`](../.github/workflows/ci.yml), triggered by pushes and pull requests to `main`, or manually.
- Release workflow: [`.github/workflows/release.yml`](../.github/workflows/release.yml), triggered only by matching version tags.
- The README CI badge is active. Latest-release and download badges remain inactive until a real release is published.
- The platform table above records hosted CI verification. All five targets passed in [run 52129132561](https://github.com/opendeveloper-ai/LinkFinder-RS/actions/runs/52129132561).
- Configure the repository social preview from `assets/social-preview.jpg` in **Settings → General → Social preview**.
