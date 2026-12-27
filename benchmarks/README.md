# LinkFinder-RS performance benchmark

`benchmark.py` compares the original upstream `linkfinder.py`, the saved
pre-optimization Rust release executable, and the current Rust release
executable. It generates deterministic local JavaScript inputs and gives the
same wildcard to all three CLIs. It does not make HTTP requests.

## Prerequisites and command

- Python 3 and the original CLI requirement `jsbeautifier` from
  `requirements.txt`.
- `cargo build --release --offline` for the current Rust executable.
- `target/release/linkfinder-baseline-v0.1.exe` (Windows) or
  `target/release/linkfinder-baseline-v0.1` (POSIX), copied before P1 changes.

Use a local virtual environment so the global Python installation is not
changed:

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements.txt
.\.venv\Scripts\python.exe benchmarks\benchmark.py
```

The default run uses sizes 1, 4, 16, 64, and 128 MiB, all three profiles,
two warm-ups, and ten measured iterations. A smaller check can select at least
three sizes and keep the required minimum iteration counts:

```powershell
.\.venv\Scripts\python.exe benchmarks\benchmark.py --sizes-mib 1,4,16 --iterations 10 --warmups 2
```

Use `--baseline-rust-exe` and `--rust-exe` to select the two Rust binaries.
Dataset setup is outside timed intervals. Each measured CLI run includes
process startup, argument parsing, reading and scanning, output generation,
and writing captured output to a temporary file. Output normalization and
parity verification happen after the timer stops.

## Workloads

- `one-minified`: one single-line JavaScript file, with a sparse endpoint among
  ordinary assignments.
- `many-files`: 128 independent `.js` files, with the same sparse endpoint
  density. Inputs are flat because the Python CLI accepts wildcard matches,
  not a directory recursively.
- `endpoint-heavy`: 32 files with an endpoint about every 128 bytes. The
  resulting CLI output is part of the measured workload.

These are synthetic local-file workloads. They cover scan size, file count,
and endpoint-output pressure; they do not represent every real-world JS file.
The original Python CLI requires `jsbeautifier` at import time even though
`--output cli` does not beautify its input.

## Parity and statistics

Before accepting a workload, the harness compares normalized endpoint sets
from Python, baseline Rust, and current Rust. It repeats that check on both
warm-ups and every measured run. Python's HTML-escaped output is HTML-decoded
for comparison. Any nonzero exit or parity mismatch stops the run and does
not write benchmark results.

Measured order rotates across Python, baseline Rust, and current Rust so each
implementation occupies each run position as evenly as possible. The report
contains median, minimum, maximum, nearest-rank p90, MiB/s, endpoint count,
actual bytes, and raw timings. On Windows, peak working set is sampled from
the OS process memory counters; Linux uses `/proc` high-water RSS. Other
platforms report memory as unavailable. The sampling is observational and can
miss transient peaks on platforms without kernel-maintained high-water data.

The original `benchmark-baseline-v0.1.json` and `.md` files preserve the
pre-P1 run. Their 1/4/16 MiB, five-iteration single-corpus measurements use a
different harness and are historical context only. The direct before/after
Rust comparison in the current result uses the saved baseline executable and
the optimized executable on identical new workload files and iteration order.

Results describe one system and can vary with cache state, scheduling, file
system behavior, CPU load, and runtime versions. They are end-to-end CLI
measurements, not isolated regex benchmarks. No benchmark result is emitted
unless all endpoint sets match.
