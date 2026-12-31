// Windows-only smoke fixture using the actual resolver, no installed Codex.
#[path = "../rust-teste/shell/src/codex_path.rs"]
mod codex_path;

use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn via_cmd(exe: &str, args: &str, input: &[u8]) -> Output {
    // Match WacOS's existing cmd.exe /d /c wrapper for paths with spaces.
    let command = if exe.contains(' ') {
        format!("\"\"{exe}\" {args}\"")
    } else {
        format!("{exe} {args}")
    };
    let cmd = PathBuf::from(std::env::var_os("SystemRoot").expect("SystemRoot"))
        .join("System32").join("cmd.exe");
    let mut child = Command::new(cmd)
        .raw_arg(format!("/d /c {command}"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().expect("launch synthetic CLI through cmd");
    child.stdin.take().expect("stdin pipe").write_all(input).expect("fixture input");
    child.wait_with_output().expect("fixture exit")
}

fn main() {
    let path = PathBuf::from(std::env::args_os().nth(1).expect("fixture directory"));
    let expected = path.join("codex.exe");
    assert!(path.is_absolute() && path.to_string_lossy().contains(' '));
    let exe = codex_path::resolve(vec![path.clone()], None, Path::is_file)
        .expect("fixture executable must resolve");
    assert_eq!(Path::new(&exe), expected.as_path());
    assert!(codex_path::resolve(vec![path.join("missing")], None, Path::is_file).is_none());
    println!("PASS actual path resolution and missing-file refusal");

    let args = "--search exec --sandbox read-only --color never -";
    let out = via_cmd(&exe, args, b"fixture-question");
    assert!(out.status.success(), "fixture launch failed: {:?}", out);
    let output = String::from_utf8_lossy(&out.stdout);
    assert!(output.lines().any(|l| l == "FAKE_ARGS=--search|exec|--sandbox|read-only|--color|never|-"), "{output}");
    assert!(output.lines().any(|l| l == "FAKE_STDIN=fixture-question"), "{output}");
    println!("PASS quoted path, arguments and stdin through cmd.exe");

    let out = via_cmd(&exe, "--fixture-fail", b"");
    assert_eq!(out.status.code(), Some(17), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    println!("PASS nonzero exit propagation without a false reply");
}
