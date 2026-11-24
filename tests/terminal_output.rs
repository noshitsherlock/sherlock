use std::process::Command;
use unicode_width::UnicodeWidthStr;
fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sherlock"))
}
#[test]
fn redirected_and_json_outputs_preserve_their_contract() {
    let plain = bin()
        .args(["--help"])
        .env_remove("NO_COLOR")
        .env("TERM", "xterm-256color")
        .output()
        .unwrap();
    assert!(plain.status.success());
    assert!(!plain.stdout.contains(&0x1b));
    let forced = bin()
        .args(["--help", "--color", "always"])
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert!(forced.status.success());
    assert!(forced.stdout.contains(&0x1b));
    let never = bin().args(["--help", "--color=never"]).output().unwrap();
    assert!(!never.stdout.contains(&0x1b));
    let json = bin()
        .args([
            "list", "--all", "--search", "sherlock", "--json", "--color", "always",
        ])
        .output()
        .unwrap();
    assert!(json.status.success());
    assert!(!json.stdout.contains(&0x1b));
    let data: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert!(data["processes"].is_array());
    assert!(data["warnings"].is_array());
    assert!(data["scanned_at"].is_number());
    let empty = bin()
        .args(["list", "--search", "__sherlock_missing_界_👩‍💻__"])
        .env("COLUMNS", "40")
        .output()
        .unwrap();
    assert!(empty.status.success());
    let text = String::from_utf8(empty.stdout).unwrap();
    assert!(text.contains("No matching processes"));
    assert!(text.lines().all(|s| s.width() <= 39));
    let help = bin()
        .args(["--help"])
        .env("COLUMNS", "40")
        .output()
        .unwrap();
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.lines().all(|s| s.width() <= 39));
    let error = bin().args(["bad\x1b[31mcommand"]).output().unwrap();
    assert!(!error.status.success());
    assert!(!error.stderr.contains(&0x1b));
    let invalid = bin().args(["--color", "invalid"]).output().unwrap();
    assert!(!invalid.status.success());
}
