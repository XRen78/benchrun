#[derive(Debug, Clone)]
pub struct BenchSummary {
    pub name: String,
    pub command: String,
    pub runs: usize,
    pub failures: usize,
    pub times_ms: Vec<f64>,
    pub min_ms: f64,
    pub max_ms: f64,
    pub mean_ms: f64,
    pub stddev_ms: f64,
    pub median_ms: f64,
    pub p95_ms: f64,
}

impl BenchSummary {
    pub fn from_samples(name: String, command: String, samples_ms: Vec<f64>, failures: usize) -> Self {
        let mut sorted = samples_ms.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let runs = sorted.len();

        let (min_ms, max_ms, mean_ms, stddev_ms, median_ms, p95_ms) = if runs == 0 {
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        } else {
            let min = sorted[0];
            let max = sorted[runs - 1];
            let mean = sorted.iter().sum::<f64>() / runs as f64;
            let variance = if runs > 1 {
                sorted.iter().map(|t| (t - mean).powi(2)).sum::<f64>() / (runs - 1) as f64
            } else {
                0.0
            };
            let stddev = variance.sqrt();
            let median = percentile(&sorted, 50.0);
            let p95 = percentile(&sorted, 95.0);
            (min, max, mean, stddev, median, p95)
        };

        Self {
            name,
            command,
            runs,
            failures,
            times_ms: samples_ms,
            min_ms,
            max_ms,
            mean_ms,
            stddev_ms,
            median_ms,
            p95_ms,
        }
    }
}

pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let rank = (p / 100.0) * (sorted.len() - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    let frac = rank - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

pub fn format_duration(ms: f64) -> String {
    if ms < 1.0 {
        format!("{:.1} us", ms * 1000.0)
    } else if ms < 1000.0 {
        format!("{:.2} ms", ms)
    } else {
        format!("{:.3} s", ms / 1000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_summary_statistics() {
        let s = BenchSummary::from_samples(
            "test".into(),
            "echo hi".into(),
            vec![10.0, 20.0, 30.0, 40.0, 50.0],
            0,
        );
        assert!((s.mean_ms - 30.0).abs() < 1e-6);
        assert!((s.median_ms - 30.0).abs() < 1e-6);
        assert!((s.min_ms - 10.0).abs() < 1e-6);
        assert!((s.max_ms - 50.0).abs() < 1e-6);
        assert!(s.stddev_ms > 15.0 && s.stddev_ms < 16.0);
    }
}
