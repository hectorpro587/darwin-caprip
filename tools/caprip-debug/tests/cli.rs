use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_caprip-debug"))
}

#[test]
fn help_lists_every_command() {
    let output = bin().arg("--help").output().expect("run --help");
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    for command in [
        "doctor", "device", "status", "boot", "run", "log", "boot-log", "panic", "ctl", "phone",
        "shot", "shell", "qemu", "build", "dump", "firmware", "collect", "tracker", "opencore",
        "xl", "op10", "oneios",
    ] {
        assert!(text.contains(command), "help is missing `{command}`");
    }
}

#[test]
fn refuses_a_flash_passthrough() {
    let output = bin()
        .args(["opencore", "flash", "boot"])
        .output()
        .expect("run opencore flash");
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("refusing"), "stderr: {text}");
}

#[test]
fn version_is_printed() {
    let output = bin().arg("--version").output().expect("run --version");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("caprip-debug"));
}
