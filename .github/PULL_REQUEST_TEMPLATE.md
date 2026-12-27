## Summary

Describe the change and the problem it addresses.

## Validation

- [ ] `cargo fmt --check`
- [ ] `cargo check --offline`
- [ ] `cargo test --offline`
- [ ] `cargo build --release --offline`
- [ ] Benchmark parity checked when extraction or performance behavior changed

Commands and results:

```text
Add validation output here.
```

## Review checklist

- [ ] Original `linkfinder.py` and upstream attribution are unchanged
- [ ] Endpoint behavior and deterministic output are preserved or covered by regression tests
- [ ] No dependencies were added without explanation
- [ ] Documentation and platform claims match what was verified
- [ ] No secrets or private target data are included
