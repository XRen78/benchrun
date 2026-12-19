# benchrun

**Zero-dependency Rust CLI benchmarking tool** with warmup runs, statistical summaries (`mean`, `stddev`, `min`, `p50`, `p95`, `max`), side-by-side relative speedup comparison, and Markdown/JSON export.

## Features

- **Zero external dependencies** — pure Rust `std`, single tiny static binary, cross-platform (Windows, Linux, macOS).
- **Warmup + multi-run statistics** — eliminates cold-start noise with `--warmup` and reports mean, standard deviation, min/max, median (`p50`), and `p95`.
- **Side-by-side comparison** — benchmark multiple commands in one invocation and see exact speedup multipliers.
- **PR-ready exports** — `--export-markdown` outputs a ready-to-paste GitHub Markdown table; `--export-json` outputs full raw samples.

## Quickstart

```bash
cargo build --release
```

### Examples

```bash
# Compare two commands with 3 warmups and 20 runs
benchrun --warmup 3 --runs 20 --name "ripgrep" --name "grep" "rg TODO src/" "grep -rn TODO src/"

# Export a Markdown table for a pull request or README
benchrun --runs 15 --export-markdown results.md "node script-a.js" "node script-b.js"

# Export full JSON timings
benchrun --runs 10 --export-json bench.json "cargo test --quiet"
```

### Example Markdown Output

| Command | Mean [ms] | Min [ms] | Median [ms] | p95 [ms] | Max [ms] | Relative |
|:---|---:|---:|---:|---:|---:|---:|
| `ripgrep` | 12.40 ± 0.85 | 11.20 | 12.30 | 13.80 | 14.10 | 1.00x |
| `grep` | 84.10 ± 3.12 | 79.50 | 83.90 | 89.20 | 91.00 | 6.78x |

## Running Tests

```bash
cargo test
```

## License

MIT — see [LICENSE](./LICENSE).
