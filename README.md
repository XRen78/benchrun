# benchrun

[![Release](https://img.shields.io/github/v/release/XRen78/benchrun?style=flat-square&color=58a6ff)](https://github.com/XRen78/benchrun/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-zero--deps-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

**Zero-dependency Rust CLI benchmarking tool** with warmup runs, statistical summaries (`mean`, `stddev`, `min`, `p50`, `p95`, `max`), side-by-side relative speedup comparison, and Markdown/JSON export.

```text
$ benchrun --warmup 3 --runs 20 --name "ripgrep" --name "grep" "rg TODO src/" "grep -rn TODO src/"
Benchmark 1: ripgrep
  Time (mean +/- sigma):   12.40 ms +/- 0.85 ms
  Range (min ... max):     11.20 ms ... 14.10 ms   (20 runs)
  Percentiles (p50 / p95): 12.30 ms / 13.80 ms

Benchmark 2: grep
  Time (mean +/- sigma):   84.10 ms +/- 3.12 ms
  Range (min ... max):     79.50 ms ... 91.00 ms   (20 runs)
  Percentiles (p50 / p95): 83.90 ms / 89.20 ms

Summary:
  'ripgrep' ran 6.78x faster than 'grep'
```

## Installation

Download a prebuilt binary from [Releases](https://github.com/XRen78/benchrun/releases), or build from source:

```bash
cargo install --git https://github.com/XRen78/benchrun
```

## Examples

```bash
# Compare two commands with 3 warmups and 20 runs
benchrun --warmup 3 --runs 20 --name "fast" --name "slow" "cmd-a" "cmd-b"

# Export a Markdown table for a pull request or README
benchrun --runs 15 --export-markdown results.md "node script-a.js" "node script-b.js"

# Export full JSON timings
benchrun --runs 10 --export-json bench.json "cargo test --quiet"
```

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md).

## License

MIT — see [LICENSE](./LICENSE).
