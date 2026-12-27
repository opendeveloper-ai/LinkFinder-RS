# LinkFinder CLI benchmark results

Status: **completed**

Both implementations completed successfully and endpoint-set parity was verified.

Measurement: end-to-end CLI runtime, including process startup and captured output.

| Dataset (MiB) | Actual bytes | Python median (s) | Rust median (s) | Python MiB/s | Rust MiB/s | Speedup |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1048600 | 0.304540 | 0.064308 | 3.28 | 15.55 | 4.736x |
| 4 | 4194324 | 1.055508 | 0.384506 | 3.79 | 10.40 | 2.745x |
| 16 | 16777230 | 2.063713 | 1.948540 | 7.75 | 8.21 | 1.059x |

Endpoint parity was verified before timing and after every measured invocation.

See `README.md` for methodology and limitations.
