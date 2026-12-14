use std::path::Path;
use std::process::Command;
use std::time::Instant;

pub struct RunResult {
    pub success: bool,
    pub duration_ms: u128,
    pub output: String,
}

pub fn run_file(path: &Path) -> RunResult {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let path_str = path.to_string_lossy();
    let start = Instant::now();

    let cmd_output = match ext {
        "rs" => {
            if Path::new("Cargo.toml").exists() {
                Command::new("cargo").arg("run").output()
            } else {
                let bin = "/tmp/nodecode_rs_bin";
                Command::new("sh")
                    .arg("-c")
                    .arg(format!("rustc '{}' -o {} && {}", path_str, bin, bin))
                    .output()
            }
        }
        "cpp" | "cc" | "cxx" => {
            let bin = "/tmp/nodecode_cpp_bin";
            Command::new("sh")
                .arg("-c")
                .arg(format!("g++ -std=c++20 -O2 '{}' -o {} && {}", path_str, bin, bin))
                .output()
        }
        "c" => {
            let bin = "/tmp/nodecode_c_bin";
            Command::new("sh")
                .arg("-c")
                .arg(format!("gcc -O2 '{}' -o {} && {}", path_str, bin, bin))
                .output()
        }
        "py" => Command::new("python3").arg(path).output(),
        "sh" => Command::new("bash").arg(path).output(),
        _ => {
            return RunResult {
                success: false,
                duration_ms: 0,
                output: format!("No runner configured for '.{}' files", ext),
            };
        }
    };

    let duration_ms = start.elapsed().as_millis();
    match cmd_output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let mut combined = String::new();
            if !stdout.is_empty() {
                combined.push_str(&stdout);
            }
            if !stderr.is_empty() {
                if !combined.is_empty() {
                    combined.push('\n');
                }
                combined.push_str(&stderr);
            }
            if combined.trim().is_empty() {
                combined = "(Program exited with no output)".into();
            }
            RunResult {
                success: out.status.success(),
                duration_ms,
                output: combined,
            }
        }
        Err(e) => RunResult {
            success: false,
            duration_ms,
            output: format!("Failed to execute runner: {e}"),
        },
    }
}
