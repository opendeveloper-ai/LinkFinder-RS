# Benchmarks

The full method and executable harness are documented in [`benchmarks/README.md`](../benchmarks/README.md). Run it with the Python virtual environment that has the original Python requirement installed:

```powershell
.\.venv\Scripts\python.exe benchmarks\benchmark.py
```

The LinkFinder-RS harness compares three CLIs: original Python LinkFinder, the saved pre-P1 Rust executable, and current optimized Rust. It generates each data set once and passes the same flat wildcard file set to each implementation. The Python CLI makes one process invocation and iterates its matched `file://` paths serially; Rust also makes one process invocation but parallelizes independent local files. Therefore multi-file results compare actual CLI workflows, and the difference includes Rust parallelism.

## Current measurements

Environment: Windows 11 10.0.26300 x64, Intel Core i3-1215U, 8 logical CPUs, Python 3.14.10 with jsbeautifier 2.0.3, rustc 1.95.0. The complete run used three profiles at 1, 4, 16, 64, and 128 MiB, two warm-ups, and ten measured iterations per implementation and workload. It verified normalized endpoint-set parity before timing and after every warm-up and measured invocation.

At 128 MiB:

| Profile | Files | Unique endpoints | Python median | Baseline Rust median | Optimized Rust median | Baseline / optimized | Python / optimized |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| One minified file | 1 | 32,774 | 2.836 s | 0.756 s | 0.421 s | 1.80× | 6.74× |
| Many files | 128 | 32,859 | 6.455 s | 0.700 s | 0.185 s | 3.79× | 34.90× |
| Endpoint-heavy corpus | 32 | 1,061,013 | 16.665 s | 24.568 s | 7.801 s | 3.15× | 2.14× |

Across all 15 workload/size combinations, baseline-Rust median divided by optimized-Rust median has a 2.27× geometric mean and 2.12× median. This is a baseline-Rust-versus-optimized-Rust result. Python-versus-optimized-Rust ratios are listed separately in the table.

At 128 MiB, sampled peak working set was:

| Profile | Baseline Rust | Optimized Rust |
| --- | ---: | ---: |
| One minified file | 139.4 MiB | 138.5 MiB |
| Many files | 140.7 MiB | 19.7 MiB |
| Endpoint-heavy corpus | 264.8 MiB | 179.2 MiB |

The memory figure is the maximum sampled high-water working set over ten measured runs on Windows. The sampler queried process high-water counters while each child ran. This is not a whole-system memory measurement and does not identify allocator-internal peaks beyond the OS counter.

## Workload profiles

- **One minified file:** one single-line file with a sparse endpoint (roughly one endpoint per 4 KiB).
- **Many files:** 128 independent flat files with the same sparse density. This matches the original Python CLI's non-recursive wildcard input behavior.
- **Endpoint-heavy:** 32 files with an endpoint about every 128 bytes, stressing unique endpoint storage and output volume.

The exact actual file sizes and unique endpoint counts are in [`benchmark-results.json`](../benchmarks/results/benchmark-results.json). Dataset generation and output normalization are outside the timer. Timing includes process startup, input reading, extraction, formatting, and writing captured output to a temporary file. Measured order rotates evenly across Python, baseline Rust, and optimized Rust.

## Interpretation and limitations

- The files are deterministic synthetic JavaScript, not a representative corpus of all production bundles.
- Python's single-process 128-file wildcard scan is serial; Rust scans files in parallel. This is a workflow comparison, not a regex-only comparison.
- Endpoint-heavy output is large and is included in end-to-end timing. Output encoding is normalized only after timing for parity checks.
- The Windows sampler and other background processes can influence short-run measurements. Values are local observations, not portable guarantees.
- Historical `benchmark-baseline-v0.1.json` and `.md` preserve the previous single-corpus benchmark. Its 1/4/16 MiB, five-iteration results use a different harness and should not be compared directly with this profile matrix.
- Baseline-versus-optimized comparisons in the current JSON use the saved baseline executable and optimized executable on identical files with the same parity checks and iteration schedule.

## Re-running

The defaults are 1, 4, 16, 64, and 128 MiB; three profiles; two warm-ups; and ten measured runs. The harness refuses fewer than three sizes, fewer than two warm-ups, or fewer than ten measured iterations. It writes no completed result when an implementation exits unsuccessfully or parity differs.
