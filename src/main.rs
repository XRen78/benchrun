use benchrun::export::{render_csv, render_json, render_markdown, render_pretty};
use benchrun::runner::{benchmark_command, RunConfig};
use std::env;
use std::fs;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::from(2);
    }

    let mut cfg = RunConfig::default();
    let mut commands: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut export_md: Option<String> = None;
    let mut export_json: Option<String> = None;
    let mut export_csv: Option<String> = None;
    let mut no_color = env::var_os("NO_COLOR").is_some();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("benchrun {}", VERSION);
                return ExitCode::SUCCESS;
            }
            "-w" | "--warmup" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    Some(v) => cfg.warmup = v,
                    None => {
                        eprintln!("Invalid integer for --warmup");
                        return ExitCode::from(2);
                    }
                }
            }
            "-r" | "--runs" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    Some(v) if v >= 1 => cfg.runs = v,
                    _ => {
                        eprintln!("Invalid positive integer for --runs");
                        return ExitCode::from(2);
                    }
                }
            }
            "-n" | "--name" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing value for --name");
                    return ExitCode::from(2);
                };
                names.push(v.clone());
            }
            "--shell" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing value for --shell");
                    return ExitCode::from(2);
                };
                cfg.shell = Some(v.clone());
            }
            "-i" | "--ignore-failure" => cfg.ignore_failure = true,
            "--export-markdown" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing path for --export-markdown");
                    return ExitCode::from(2);
                };
                export_md = Some(v.clone());
            }
            "--export-json" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing path for --export-json");
                    return ExitCode::from(2);
                };
                export_json = Some(v.clone());
            }
            "--export-csv" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("Missing path for --export-csv");
                    return ExitCode::from(2);
                };
                export_csv = Some(v.clone());
            }
            "--no-color" => no_color = true,
            "--" => {
                commands.extend(args[i + 1..].iter().cloned());
                break;
            }
            flag if flag.starts_with('-') => {
                eprintln!("Unknown option '{}'. Run 'benchrun --help'.", flag);
                return ExitCode::from(2);
            }
            cmd => commands.push(cmd.to_string()),
        }
        i += 1;
    }

    if commands.is_empty() {
        eprintln!("No commands provided. Run 'benchrun --help'.");
        return ExitCode::from(2);
    }

    let mut results = Vec::with_capacity(commands.len());
    for (idx, cmd) in commands.into_iter().enumerate() {
        let label = names.get(idx).cloned().unwrap_or_else(|| cmd.clone());
        match benchmark_command(label, cmd, &cfg) {
            Ok(summary) => results.push(summary),
            Err(e) => {
                eprintln!("Error: {}", e);
                return ExitCode::from(1);
            }
        }
    }

    print!("{}", render_pretty(&results, !no_color));

    if let Some(path) = export_md {
        let md = render_markdown(&results);
        if let Err(e) = fs::write(&path, md) {
            eprintln!("Failed to write Markdown export '{}': {}", path, e);
            return ExitCode::from(2);
        }
    }

    if let Some(path) = export_json {
        let js = render_json(&results);
        if let Err(e) = fs::write(&path, js) {
            eprintln!("Failed to write JSON export '{}': {}", path, e);
            return ExitCode::from(2);
        }
    }

    if let Some(path) = export_csv {
        let csv = render_csv(&results);
        if let Err(e) = fs::write(&path, csv) {
            eprintln!("Failed to write CSV export '{}': {}", path, e);
            return ExitCode::from(2);
        }
    }

    ExitCode::SUCCESS
}

fn print_help() {
    println!(
        r#"benchrun {} — Zero-dependency command-line benchmarking tool.

USAGE:
  benchrun [OPTIONS] <COMMAND>...

OPTIONS:
  -w, --warmup <N>              Warmup runs before measuring (default: 2)
  -r, --runs <N>                Number of measured runs (default: 10)
  -n, --name <LABEL>            Display name for each command (repeatable)
      --shell <SHELL>           Override shell executable (default: cmd on Windows, sh on Unix)
  -i, --ignore-failure          Continue even if a command exits non-zero
      --export-markdown <FILE>  Export comparison table as GitHub Markdown
      --export-json <FILE>      Export full timings and stats as JSON
      --no-color                Disable ANSI colors
  -h, --help                    Show this help message
  -V, --version                 Show version"#,
        VERSION
    );
}
