# LinkFinder-RS performance results

Status: **completed**

All implementations completed and normalized endpoint-set parity held for every accepted run.

Timing is end-to-end CLI runtime, including process startup and captured output.
Setup and dataset generation are outside the timed interval.

| Profile | MiB | Files | Endpoints | Python median s | Baseline Rust s | Optimized Rust s | Baseline / optimized | Python / optimized | Optimized MiB/s | Peak WS max MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| one-minified | 1 | 1 | 257 | 0.326 | 0.026 | 0.026 | 1.026x | 12.675x | 38.93 | 7.8 |
| one-minified | 4 | 1 | 1025 | 0.328 | 0.027 | 0.029 | 0.912x | 11.124x | 135.70 | 11.0 |
| one-minified | 16 | 1 | 4098 | 1.012 | 0.109 | 0.095 | 1.139x | 10.616x | 167.81 | 23.3 |
| many-files | 1 | 128 | 256 | 5.375 | 0.102 | 0.109 | 0.935x | 49.106x | 9.14 | 8.8 |
| many-files | 4 | 128 | 1024 | 4.443 | 0.125 | 0.115 | 1.088x | 38.781x | 34.91 | 11.5 |
| many-files | 16 | 128 | 4187 | 4.644 | 0.170 | 0.165 | 1.027x | 28.081x | 96.74 | 24.0 |
| endpoint-heavy | 1 | 32 | 8282 | 1.589 | 0.143 | 0.156 | 0.920x | 10.208x | 6.42 | 9.6 |
| endpoint-heavy | 4 | 32 | 33154 | 2.064 | 0.537 | 0.539 | 0.995x | 3.827x | 7.42 | 16.4 |
| endpoint-heavy | 16 | 32 | 132649 | 2.907 | 1.989 | 1.992 | 0.998x | 1.459x | 8.03 | 41.7 |

Speedup columns use median runtime ratios; values above 1 mean the denominator implementation ran faster.
Every warm-up and measured invocation was parity-checked against Python before its timing was accepted.

See `README.md` for workload definitions and limitations.
