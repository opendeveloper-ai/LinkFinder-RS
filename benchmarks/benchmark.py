#!/usr/bin/env python3
"""Parity-checked local CLI benchmarks for LinkFinder-RS and its upstream reference."""

from __future__ import annotations

import argparse
import ctypes
import html
import json
import math
import os
import platform
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
PYTHON_CLI = ROOT / "linkfinder.py"
DEFAULT_RUST = ROOT / "target" / "release" / ("linkfinder.exe" if os.name == "nt" else "linkfinder")
DEFAULT_BASELINE_RUST = ROOT / "target" / "release" / (
    "linkfinder-baseline-v0.1.exe" if os.name == "nt" else "linkfinder-baseline-v0.1"
)
DEFAULT_RESULTS = ROOT / "benchmarks" / "results"
PROFILES = ("one-minified", "many-files", "endpoint-heavy")


def run_command(command: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, text=True, capture_output=True, check=False)


def require_python_dependency() -> str:
    try:
        import jsbeautifier
    except ImportError as error:
        raise RuntimeError(
            "Original Python LinkFinder dependency is missing: jsbeautifier. "
            "Install it in a local virtual environment with "
            "'python -m pip install -r requirements.txt'."
        ) from error
    return getattr(jsbeautifier, "__version__", "version unavailable")


def endpoint_record(index: int) -> bytes:
    return f"const r{index}='api/v1/resource{index}.json?v={index % 97}&mode=full';".encode()


def write_file(path: Path, target_bytes: int, profile: str, first_index: int) -> int:
    path.parent.mkdir(parents=True, exist_ok=True)
    filler = b"x=1;"
    index = first_index
    written = 0
    stride = 128 if profile == "endpoint-heavy" else 4096
    with path.open("wb") as output:
        while written < target_bytes:
            endpoint = endpoint_record(index)
            record_size = max(stride, len(endpoint) + len(filler))
            record = endpoint + filler * ((record_size - len(endpoint)) // len(filler))
            if written + len(record) > target_bytes:
                remainder = target_bytes - written
                output.write((record * ((remainder // len(record)) + 1))[:remainder])
                written = target_bytes
            else:
                output.write(record)
                written += len(record)
            index += 1
    return path.stat().st_size


def make_dataset(root: Path, profile: str, size_mib: int) -> dict:
    target_bytes = size_mib * 1024 * 1024
    file_count = 1 if profile == "one-minified" else (128 if profile == "many-files" else 32)
    base, remainder = divmod(target_bytes, file_count)
    paths = []
    total_bytes = 0
    for file_index in range(file_count):
        file_bytes = base + (1 if file_index < remainder else 0)
        path = root / f"input-{file_index:04d}.js"
        total_bytes += write_file(path, file_bytes, profile, file_index * 1_000_000)
        paths.append(path)
    return {"root": root, "bytes": total_bytes, "files": len(paths), "wildcard": str(root / "*.js")}


def normalized_endpoints(output_path: Path) -> set[str]:
    endpoints = set()
    with output_path.open("r", encoding="utf-8", errors="replace") as output:
        for line in output:
            value = html.unescape(line.strip())
            if value:
                endpoints.add(value)
    return endpoints


class PeakMemorySampler:
    """Sample child high-water working set on Windows; report unavailable elsewhere."""

    def __init__(self, pid: int):
        self.handle = None
        self.api = None
        self.peak = None
        if os.name == "nt":
            class Counters(ctypes.Structure):
                _fields_ = [
                    ("cb", ctypes.c_ulong),
                    ("PageFaultCount", ctypes.c_ulong),
                    ("PeakWorkingSetSize", ctypes.c_size_t),
                    ("WorkingSetSize", ctypes.c_size_t),
                    ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
                    ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                    ("PagefileUsage", ctypes.c_size_t),
                    ("PeakPagefileUsage", ctypes.c_size_t),
                ]

            self.counters_type = Counters
            kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
            kernel32.OpenProcess.restype = ctypes.c_void_p
            self.handle = kernel32.OpenProcess(0x0410, False, pid)
            psapi = ctypes.WinDLL("psapi", use_last_error=True)
            self.api = psapi.GetProcessMemoryInfo
            self.api.argtypes = [ctypes.c_void_p, ctypes.POINTER(Counters), ctypes.c_ulong]
            self.api.restype = ctypes.c_bool

    def sample(self, pid: int) -> None:
        if self.handle and self.api:
            counters = self.counters_type()
            counters.cb = ctypes.sizeof(counters)
            if self.api(self.handle, ctypes.byref(counters), counters.cb):
                self.peak = max(self.peak or 0, int(counters.PeakWorkingSetSize))
        elif sys.platform.startswith("linux"):
            try:
                with open(f"/proc/{pid}/status", encoding="ascii") as status:
                    for line in status:
                        if line.startswith("VmHWM:"):
                            self.peak = int(line.split()[1]) * 1024
                            break
            except (FileNotFoundError, ProcessLookupError):
                pass

    def close(self) -> None:
        if self.handle:
            ctypes.WinDLL("kernel32", use_last_error=True).CloseHandle(self.handle)
            self.handle = None


def invoke(label: str, command: list[str], output_path: Path) -> tuple[float, set[str], int | None]:
    with output_path.open("w+b") as stdout, tempfile.TemporaryFile() as stderr:
        started = time.perf_counter()
        process = subprocess.Popen(command, stdout=stdout, stderr=stderr)
        sampler = PeakMemorySampler(process.pid)
        while process.poll() is None:
            sampler.sample(process.pid)
            time.sleep(0.01)
        sampler.sample(process.pid)
        elapsed = time.perf_counter() - started
        sampler.close()
        if process.returncode != 0:
            stderr.seek(0)
            message = stderr.read().decode("utf-8", errors="replace")
            raise RuntimeError(f"{label} exited with status {process.returncode}: {message}")
        endpoints = normalized_endpoints(output_path)
        return elapsed, endpoints, sampler.peak


def percentile90(values: list[float]) -> float:
    ordered = sorted(values)
    return ordered[max(0, math.ceil(0.9 * len(ordered)) - 1)]


def summarize(samples: list[tuple[float, int | None]], mib: float) -> dict:
    times = [sample[0] for sample in samples]
    memory = [sample[1] for sample in samples if sample[1] is not None]
    median = statistics.median(times)
    return {
        "median_seconds": median,
        "minimum_seconds": min(times),
        "maximum_seconds": max(times),
        "p90_seconds": percentile90(times),
        "throughput_mib_per_second": mib / median,
        "peak_working_set_bytes_max": max(memory) if memory else None,
        "run_seconds": times,
        "run_peak_working_set_bytes": [sample[1] for sample in samples],
    }


def commands(wildcard: str, baseline_exe: Path, optimized_exe: Path) -> dict[str, list[str]]:
    return {
        "python": [sys.executable, str(PYTHON_CLI), "--input", wildcard, "--output", "cli"],
        "rust_baseline": [str(baseline_exe), "--input", wildcard, "--output", "cli"],
        "rust_optimized": [str(optimized_exe), "--input", wildcard, "--output", "cli"],
    }


def verify_outputs(outputs: dict[str, set[str]], context: str) -> set[str]:
    reference = outputs["python"]
    for implementation, endpoints in outputs.items():
        if endpoints != reference:
            python_only = sorted(reference - endpoints)[:10]
            implementation_only = sorted(endpoints - reference)[:10]
            raise RuntimeError(
                f"Endpoint parity failed during {context} for {implementation}; "
                f"Python-only sample={python_only!r}; other-only sample={implementation_only!r}. "
                "No benchmark results were written."
            )
    return reference


def markdown_report(results: dict) -> str:
    lines = [
        "# LinkFinder-RS performance results",
        "",
        f"Status: **{results['status']}**",
        "",
        results["message"],
        "",
    ]
    if results["status"] != "completed":
        return "\n".join(lines + [""])
    lines.extend(
        [
            "Timing is end-to-end CLI runtime, including process startup and captured output.",
            "Setup and dataset generation are outside the timed interval.",
            "",
            "| Profile | MiB | Files | Endpoints | Python median s | Baseline Rust s | Optimized Rust s | Baseline / optimized | Python / optimized | Optimized MiB/s | Peak WS max MiB |",
            "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
    )
    for row in results["datasets"]:
        memory = row["rust_optimized"]["peak_working_set_bytes_max"]
        memory_mib = f"{memory / (1024 * 1024):.1f}" if memory is not None else "n/a"
        lines.append(
            f"| {row['profile']} | {row['requested_size_mib']} | {row['file_count']} | {row['endpoint_count']} | "
            f"{row['python']['median_seconds']:.3f} | {row['rust_baseline']['median_seconds']:.3f} | "
            f"{row['rust_optimized']['median_seconds']:.3f} | {row['baseline_over_optimized_speedup']:.3f}x | "
            f"{row['python_over_optimized_speedup']:.3f}x | "
            f"{row['rust_optimized']['throughput_mib_per_second']:.2f} | {memory_mib} |"
        )
    lines.extend(
        [
            "",
            "Speedup columns use median runtime ratios; values above 1 mean the denominator implementation ran faster.",
            "Every warm-up and measured invocation was parity-checked against Python before its timing was accepted.",
            "",
            "See `README.md` for workload definitions and limitations.",
            "",
        ]
    )
    historical = results.get("historical_baseline_v0_1")
    if historical and historical.get("datasets"):
        lines.extend(
            [
                "",
                "## Preserved historical baseline",
                "",
                "These measurements use the previous benchmark workload and are not directly comparable to the profile matrix above.",
                "",
                "| Requested MiB | Bytes | Python median s | Rust median s | Historical Python / Rust |",
                "| ---: | ---: | ---: | ---: | ---: |",
            ]
        )
        for row in historical["datasets"]:
            lines.append(
                f"| {row['requested_size_mib']} | {row['bytes']} | "
                f"{row['python']['median_seconds']:.3f} | {row['rust']['median_seconds']:.3f} | "
                f"{row['speedup_python_over_rust']:.3f}x |"
            )
        lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sizes-mib", default="1,4,16,64,128")
    parser.add_argument("--iterations", type=int, default=10)
    parser.add_argument("--warmups", type=int, default=2)
    parser.add_argument("--profiles", default=",".join(PROFILES))
    parser.add_argument("--baseline-rust-exe", type=Path, default=DEFAULT_BASELINE_RUST)
    parser.add_argument("--rust-exe", type=Path, default=DEFAULT_RUST)
    parser.add_argument("--results-dir", type=Path, default=DEFAULT_RESULTS)
    args = parser.parse_args()

    try:
        sizes = [int(value) for value in args.sizes_mib.split(",")]
        profiles = [value for value in args.profiles.split(",") if value]
        if len(sizes) < 3 or any(size <= 0 for size in sizes):
            raise RuntimeError("Provide at least three positive dataset sizes with --sizes-mib.")
        if args.iterations < 10:
            raise RuntimeError("--iterations must be at least 10.")
        if args.warmups < 2:
            raise RuntimeError("--warmups must be at least 2.")
        if not profiles or any(profile not in PROFILES for profile in profiles):
            raise RuntimeError(f"Profiles must be selected from: {', '.join(PROFILES)}")
        if not PYTHON_CLI.is_file():
            raise RuntimeError(f"Original Python CLI not found: {PYTHON_CLI}")
        for exe in (args.baseline_rust_exe, args.rust_exe):
            if not exe.is_file():
                raise RuntimeError(f"Rust executable not found: {exe}")
        jsbeautifier_version = require_python_dependency()
        rust_version_result = run_command(["rustc", "--version"])
        rust_version = rust_version_result.stdout.strip() if rust_version_result.returncode == 0 else "unavailable"
        environment = {
            "platform": platform.platform(),
            "system": platform.system(),
            "machine": platform.machine(),
            "processor": platform.processor() or "unavailable",
            "logical_cpu_count": os.cpu_count(),
            "python_version": platform.python_version(),
            "python_executable": sys.executable,
            "jsbeautifier_version": jsbeautifier_version,
            "rustc_version": rust_version,
            "baseline_rust_executable": str(args.baseline_rust_exe.resolve()),
            "optimized_rust_executable": str(args.rust_exe.resolve()),
        }
        historical_path = DEFAULT_RESULTS / "benchmark-baseline-v0.1.json"
        if historical_path.is_file():
            historical_results = json.loads(historical_path.read_text(encoding="utf-8"))
            historical_baseline = {
                "file": str(historical_path),
                "status": historical_results.get("status"),
                "measurement": historical_results.get("measurement"),
                "datasets": historical_results.get("datasets", []),
            }
        else:
            historical_baseline = None
        results = {
            "status": "completed",
            "message": "All implementations completed and normalized endpoint-set parity held for every accepted run.",
            "measurement": "end-to-end CLI runtime including process startup and captured output; dataset setup excluded",
            "warmup_runs_per_implementation": args.warmups,
            "measured_iterations_per_implementation": args.iterations,
            "execution_order": "balanced cyclic rotation across Python, baseline Rust, and optimized Rust",
            "environment": environment,
            "historical_baseline_v0_1": historical_baseline,
            "datasets": [],
        }
        with tempfile.TemporaryDirectory(prefix="linkfinder-performance-") as temporary:
            root = Path(temporary)
            for profile in profiles:
                for size in sizes:
                    dataset = make_dataset(root / f"{profile}-{size}mib", profile, size)
                    run_commands = commands(dataset["wildcard"], args.baseline_rust_exe.resolve(), args.rust_exe.resolve())
                    names = ["python", "rust_baseline", "rust_optimized"]
                    output_dir = root / "outputs"
                    output_dir.mkdir(exist_ok=True)
                    preflight = {}
                    for name in names:
                        _, preflight[name], _ = invoke(
                            name, run_commands[name], output_dir / f"{profile}-{size}-{name}.out"
                        )
                    expected = verify_outputs(preflight, f"preflight {profile}/{size} MiB")
                    samples = {name: [] for name in names}
                    for warmup in range(args.warmups):
                        order = names[warmup % len(names):] + names[:warmup % len(names)]
                        for name in order:
                            _, endpoints, _ = invoke(
                                name, run_commands[name], output_dir / f"{profile}-{size}-{name}.out"
                            )
                            if endpoints != expected:
                                raise RuntimeError(f"Endpoint parity failed during {name} warm-up.")
                    for iteration in range(args.iterations):
                        rotation = iteration % len(names)
                        order = names[rotation:] + names[:rotation]
                        for name in order:
                            elapsed, endpoints, peak_memory = invoke(
                                name,
                                run_commands[name],
                                output_dir / f"{profile}-{size}-{name}.out",
                            )
                            if endpoints != expected:
                                raise RuntimeError(f"Endpoint parity failed during {name} measured run {iteration + 1}.")
                            samples[name].append((elapsed, peak_memory))

                    mib = dataset["bytes"] / (1024 * 1024)
                    summaries = {name: summarize(samples[name], mib) for name in names}
                    row = {
                        "profile": profile,
                        "requested_size_mib": size,
                        "actual_bytes": dataset["bytes"],
                        "file_count": dataset["files"],
                        "endpoint_count": len(expected),
                        "python": summaries["python"],
                        "rust_baseline": summaries["rust_baseline"],
                        "rust_optimized": summaries["rust_optimized"],
                        "baseline_over_optimized_speedup": summaries["rust_baseline"]["median_seconds"]
                        / summaries["rust_optimized"]["median_seconds"],
                        "python_over_optimized_speedup": summaries["python"]["median_seconds"]
                        / summaries["rust_optimized"]["median_seconds"],
                        "python_over_baseline_speedup": summaries["python"]["median_seconds"]
                        / summaries["rust_baseline"]["median_seconds"],
                    }
                    results["datasets"].append(row)
                    print(
                        f"{profile} {size} MiB: Python {summaries['python']['median_seconds']:.3f}s, "
                        f"baseline Rust {summaries['rust_baseline']['median_seconds']:.3f}s, "
                        f"optimized Rust {summaries['rust_optimized']['median_seconds']:.3f}s"
                    )

        args.results_dir.mkdir(parents=True, exist_ok=True)
        (args.results_dir / "benchmark-results.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
        report = markdown_report(results)
        (args.results_dir / "benchmark-results.md").write_text(report, encoding="utf-8")
        print(report)
        return 0
    except (RuntimeError, ValueError) as error:
        print(f"Benchmark not run: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
