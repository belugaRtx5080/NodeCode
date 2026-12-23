use std::process::{Command, Stdio};

fn spawn_detached(program: &str, args: &[String]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

pub fn open_path(path: &str) -> bool {
    if let Ok(editor) = std::env::var("EDITOR") {
        let parts: Vec<&str> = editor.split_whitespace().collect();
        if let Some((program, extra)) = parts.split_first() {
            let mut args: Vec<String> = extra.iter().map(|s| s.to_string()).collect();
            args.push(path.to_string());
            if spawn_detached(program, &args) {
                return true;
            }
        }
    }
    let args = vec![path.to_string()];
    if spawn_detached("zed", &args) {
        return true;
    }
    spawn_detached("xdg-open", &args)
}
