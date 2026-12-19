use crate::stats::BenchSummary;
use std::process::{Command, Stdio};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct RunConfig {
    pub warmup: usize,
    pub runs: usize,
    pub ignore_failure: bool,
    pub shell: Option<String>,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            warmup: 2,
            runs: 10,
            ignore_failure: false,
            shell: None,
        }
    }
}

pub fn execute_once(command_str: &str, shell: Option<&str>) -> Result<(f64, bool), String> {
    let mut cmd = build_shell_command(command_str, shell);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let start = Instant::now();
    let status = cmd
        .status()
        .map_err(|e| format!("Failed to spawn '{}': {}", command_str, e))?;
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    Ok((elapsed_ms, status.success()))
}

fn build_shell_command(command_str: &str, custom_shell: Option<&str>) -> Command {
    if let Some(sh) = custom_shell {
        let mut c = Command::new(sh);
        if sh.eq_ignore_ascii_case("cmd") || sh.eq_ignore_ascii_case("cmd.exe") {
            c.arg("/C").arg(command_str);
        } else {
            c.arg("-c").arg(command_str);
        }
        return c;
    }

    if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(command_str);
        c
    } else {
        let mut c = Command::new("sh");
        c.arg("-c").arg(command_str);
        c
    }
}

pub fn benchmark_command(
    name: String,
    command: String,
    cfg: &RunConfig,
) -> Result<BenchSummary, String> {
    for _ in 0..cfg.warmup {
        let (_, ok) = execute_once(&command, cfg.shell.as_deref())?;
        if !ok && !cfg.ignore_failure {
            return Err(format!(
                "Command '{}' failed during warmup (use --ignore-failure to continue)",
                command
            ));
        }
    }

    let mut samples = Vec::with_capacity(cfg.runs);
    let mut failures = 0usize;

    for _ in 0..cfg.runs {
        let (ms, ok) = execute_once(&command, cfg.shell.as_deref())?;
        if !ok {
            failures += 1;
            if !cfg.ignore_failure {
                return Err(format!(
                    "Command '{}' exited with non-zero status (use --ignore-failure to continue)",
                    command
                ));
            }
        }
        samples.push(ms);
    }

    Ok(BenchSummary::from_samples(name, command, samples, failures))
}
