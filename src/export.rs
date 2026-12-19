use crate::stats::{format_duration, BenchSummary};

pub fn render_pretty(results: &[BenchSummary], color: bool) -> String {
    let mut out = String::new();
    for (idx, r) in results.iter().enumerate() {
        if color {
            out.push_str(&format!(
                "\x1b[1;36mBenchmark {}:\x1b[0m {}\n",
                idx + 1,
                r.name
            ));
            out.push_str(&format!(
                "  Time (\x1b[32mmean\x1b[0m +/- sigma):  \x1b[1;32m{}\x1b[0m +/- {}\n",
                format_duration(r.mean_ms),
                format_duration(r.stddev_ms)
            ));
            out.push_str(&format!(
                "  Range (min ... max):     {} ... {}   ({} runs)\n",
                format_duration(r.min_ms),
                format_duration(r.max_ms),
                r.runs
            ));
            out.push_str(&format!(
                "  Percentiles (p50 / p95): {} / {}\n\n",
                format_duration(r.median_ms),
                format_duration(r.p95_ms)
            ));
        } else {
            out.push_str(&format!("Benchmark {}: {}\n", idx + 1, r.name));
            out.push_str(&format!(
                "  Time (mean +/- sigma):   {} +/- {}\n",
                format_duration(r.mean_ms),
                format_duration(r.stddev_ms)
            ));
            out.push_str(&format!(
                "  Range (min ... max):     {} ... {}   ({} runs)\n",
                format_duration(r.min_ms),
                format_duration(r.max_ms),
                r.runs
            ));
            out.push_str(&format!(
                "  Percentiles (p50 / p95): {} / {}\n\n",
                format_duration(r.median_ms),
                format_duration(r.p95_ms)
            ));
        }
    }

    if results.len() > 1 {
        let mut ranked: Vec<&BenchSummary> = results.iter().collect();
        ranked.sort_by(|a, b| {
            a.mean_ms
                .partial_cmp(&b.mean_ms)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let fastest = ranked[0];
        out.push_str("Summary:\n");
        for other in &ranked[1..] {
            let ratio = if fastest.mean_ms > 0.0 {
                other.mean_ms / fastest.mean_ms
            } else {
                1.0
            };
            if color {
                out.push_str(&format!(
                    "  \x1b[1;32m'{}'\x1b[0m ran \x1b[1;33m{:.2}x\x1b[0m faster than '{}'\n",
                    fastest.name, ratio, other.name
                ));
            } else {
                out.push_str(&format!(
                    "  '{}' ran {:.2}x faster than '{}'\n",
                    fastest.name, ratio, other.name
                ));
            }
        }
    }
    out
}

pub fn render_markdown(results: &[BenchSummary]) -> String {
    let fastest_mean = results
        .iter()
        .map(|r| r.mean_ms)
        .fold(f64::INFINITY, f64::min);

    let mut out = String::new();
    out.push_str("| Command | Mean [ms] | Min [ms] | Median [ms] | p95 [ms] | Max [ms] | Relative |\n");
    out.push_str("|:---|---:|---:|---:|---:|---:|---:|\n");

    for r in results {
        let rel = if fastest_mean > 0.0 && fastest_mean.is_finite() {
            r.mean_ms / fastest_mean
        } else {
            1.0
        };
        out.push_str(&format!(
            "| `{}` | {:.2} ± {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2}x |\n",
            r.name.replace('|', "\\|"),
            r.mean_ms,
            r.stddev_ms,
            r.min_ms,
            r.median_ms,
            r.p95_ms,
            r.max_ms,
            rel
        ));
    }
    out
}

pub fn render_json(results: &[BenchSummary]) -> String {
    let mut out = String::from("{\n  \"results\": [\n");
    for (i, r) in results.iter().enumerate() {
        if i > 0 {
            out.push_str(",\n");
        }
        let times: Vec<String> = r.times_ms.iter().map(|t| format!("{:.4}", t)).collect();
        out.push_str(&format!(
            "    {{\n      \"name\": \"{}\",\n      \"command\": \"{}\",\n      \"runs\": {},\n      \"failures\": {},\n      \"mean_ms\": {:.4},\n      \"stddev_ms\": {:.4},\n      \"min_ms\": {:.4},\n      \"median_ms\": {:.4},\n      \"p95_ms\": {:.4},\n      \"max_ms\": {:.4},\n      \"times_ms\": [{}]\n    }}",
            escape_json(&r.name),
            escape_json(&r.command),
            r.runs,
            r.failures,
            r.mean_ms,
            r.stddev_ms,
            r.min_ms,
            r.median_ms,
            r.p95_ms,
            r.max_ms,
            times.join(", ")
        ));
    }
    out.push_str("\n  ]\n}\n");
    out
}

pub fn render_csv(results: &[BenchSummary]) -> String {
    let mut out = String::from("name,command,runs,failures,mean_ms,stddev_ms,min_ms,median_ms,p95_ms,max_ms\n");
    for r in results {
        out.push_str(&format!(
            "\"{}\",\"{}\",{},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4}\n",
            r.name.replace('"', "\"\""),
            r.command.replace('"', "\"\""),
            r.runs,
            r.failures,
            r.mean_ms,
            r.stddev_ms,
            r.min_ms,
            r.median_ms,
            r.p95_ms,
            r.max_ms
        ));
    }
    out
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}
