# LinkFinder-RS performance results

Status: **completed**

All implementations completed and normalized endpoint-set parity held for every accepted run.

Timing is end-to-end CLI runtime, including process startup and captured output.
Setup and dataset generation are outside the timed interval.

| Profile | MiB | Files | Endpoints | Python median s | Baseline Rust s | Optimized Rust s | Baseline / optimized | Python / optimized | Optimized MiB/s | Peak WS max MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| one-minified | 1 | 1 | 257 | 0.579 | 0.037 | 0.037 | 0.987x | 15.486x | 26.75 | 7.8 |
| one-minified | 4 | 1 | 1025 | 0.465 | 0.031 | 0.024 | 1.283x | 19.095x | 164.36 | 10.9 |
| one-minified | 16 | 1 | 4098 | 0.987 | 0.136 | 0.086 | 1.577x | 11.425x | 185.16 | 23.3 |
| one-minified | 64 | 1 | 16389 | 1.712 | 0.390 | 0.184 | 2.120x | 9.298x | 347.58 | 72.6 |
| one-minified | 128 | 1 | 32774 | 2.836 | 0.756 | 0.421 | 1.796x | 6.736x | 303.99 | 138.5 |
| many-files | 1 | 128 | 256 | 5.650 | 0.105 | 0.094 | 1.119x | 60.103x | 10.64 | 8.0 |
| many-files | 4 | 128 | 1024 | 5.838 | 0.159 | 0.099 | 1.610x | 59.003x | 40.42 | 8.2 |
| many-files | 16 | 128 | 4187 | 4.926 | 0.179 | 0.098 | 1.830x | 50.473x | 163.94 | 9.1 |
| many-files | 64 | 128 | 16475 | 5.928 | 0.465 | 0.137 | 3.399x | 43.314x | 467.63 | 13.8 |
| many-files | 128 | 128 | 32859 | 6.455 | 0.700 | 0.185 | 3.788x | 34.902x | 692.15 | 19.7 |
| endpoint-heavy | 1 | 32 | 8282 | 1.834 | 0.177 | 0.066 | 2.697x | 27.955x | 15.24 | 9.9 |
| endpoint-heavy | 4 | 32 | 33154 | 2.289 | 0.565 | 0.133 | 4.255x | 17.256x | 30.15 | 13.4 |
| endpoint-heavy | 16 | 32 | 132649 | 2.959 | 1.822 | 0.363 | 5.020x | 8.155x | 44.09 | 29.0 |
| endpoint-heavy | 64 | 32 | 530588 | 8.958 | 9.747 | 2.684 | 3.632x | 3.338x | 23.85 | 93.0 |
| endpoint-heavy | 128 | 32 | 1061013 | 16.665 | 24.568 | 7.801 | 3.149x | 2.136x | 16.41 | 179.2 |

Speedup columns use median runtime ratios; values above 1 mean the denominator implementation ran faster.
Every warm-up and measured invocation was parity-checked against Python before its timing was accepted.

See `README.md` for workload definitions and limitations.


## Preserved historical baseline

These measurements use the previous benchmark workload and are not directly comparable to the profile matrix above.

| Requested MiB | Bytes | Python median s | Rust median s | Historical Python / Rust |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 1048600 | 0.305 | 0.064 | 4.736x |
| 4 | 4194324 | 1.056 | 0.385 | 2.745x |
| 16 | 16777230 | 2.064 | 1.949 | 1.059x |
