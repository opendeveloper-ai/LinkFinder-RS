# Releasing

This is a release checklist for a future maintainer. No release, tag, CI workflow, or publishing action has been performed for this documentation update.

## Before preparing a release

1. Confirm release access for the official [opendeveloper-ai/LinkFinder-RS repository](https://github.com/opendeveloper-ai/LinkFinder-RS). Keep its identity separate from the upstream Python repository.
2. Check the working tree and review changes, including the original Python files and preserved benchmark artifacts.
3. Run:

   ```sh
   cargo fmt --check
   cargo check --offline
   cargo test --offline
   cargo build --release --offline
   ```

4. Run the benchmark from a local Python virtual environment. Confirm parity and keep the baseline files unchanged.
5. Verify builds and tests on each platform before marking that platform supported. The current verified platform is Windows 11 x64.
6. Update `CHANGELOG.md` and the crate version in `Cargo.toml` for an approved release. Keep `Cargo.lock` committed and consistent.
7. Review the license, attribution, security guidance, and release notes.

## GitHub setup still required

- Add CI only after platform runners and commands are verified.
- Enable GitHub Releases and configure the repository social preview from `assets/social-preview.jpg`.
- Enable the CI and release badges after L3 workflows and releases are configured.
- Decide whether release binaries, checksums, and provenance records will be provided.

Do not publish, push, tag, or create a release as part of this checklist without separate authorization.
