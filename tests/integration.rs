use std::fs;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_benchrun")
}

#[test]
fn benchmarks_two_commands_and_exports_markdown_and_json() {
    let dir = std::env::temp_dir().join(format!("benchrun_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let md_path = dir.join("bench.md");
    let json_path = dir.join("bench.json");

    let out = Command::new(bin())
        .args([
            "--warmup",
            "1",
            "--runs",
            "3",
            "--name",
            "fast-echo",
            "--name",
            "second-echo",
            "--export-markdown",
            md_path.to_str().unwrap(),
            "--export-json",
            json_path.to_str().unwrap(),
            "--no-color",
            "echo hello",
            "echo world",
        ])
        .output()
        .unwrap();

    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Benchmark 1: fast-echo"));
    assert!(stdout.contains("Benchmark 2: second-echo"));
    assert!(stdout.contains("faster than"));

    let md = fs::read_to_string(&md_path).unwrap();
    assert!(md.contains("| Command | Mean [ms] |"));
    assert!(md.contains("`fast-echo`"));

    let js = fs::read_to_string(&json_path).unwrap();
    assert!(js.contains("\"results\""));
    assert!(js.contains("\"mean_ms\""));

    let _ = fs::remove_dir_all(&dir);
}
