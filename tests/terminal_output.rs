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
    assert!(help.contains("--port PORT"));
    let error = bin().args(["bad\x1b[31mcommand"]).output().unwrap();
    assert!(!error.status.success());
    assert!(!error.stderr.contains(&0x1b));
    let invalid = bin().args(["--color", "invalid"]).output().unwrap();
    assert!(!invalid.status.success());
}

#[test]
fn list_and_watch_reject_invalid_port_arguments() {
    for command in ["list", "watch"] {
        for args in [
            &[][..],
            &["invalid"],
            &["0"],
            &["65536"],
            &["+3000"],
            &["3000", "--port", "3001"],
            &["--color", "never", "3000"],
            &["--color=never", "3000"],
            &["--help"],
        ] {
            let result = bin().args([command, "--port"]).args(args).output().unwrap();
            assert!(!result.status.success(), "{command} --port {args:?}");
            assert!(String::from_utf8_lossy(&result.stderr).contains("--port"));
        }
        for help in ["--help", "-h"] {
            for invalid in [
                &["--port"][..],
                &["--port", "invalid"],
                &["--port", "0"],
                &["--port", "65536"],
                &["--port", "3000", "--port", "3001"],
            ] {
                for options in [[&[help][..], invalid], [invalid, &[help][..]]] {
                    let result = bin().arg(command).args(options.concat()).output().unwrap();
                    assert!(!result.status.success(), "{command} {options:?}");
                    assert!(String::from_utf8_lossy(&result.stderr).contains("--port"));
                }
            }
            for options in [
                [help, "--port", "3000"],
                ["--port", "3000", help],
                ["--search", "--port", help],
            ] {
                let result = bin().arg(command).args(options).output().unwrap();
                assert!(result.status.success(), "{command} {options:?}");
                assert!(String::from_utf8_lossy(&result.stdout).contains("--port PORT"));
            }
        }
    }
    for (command, unsupported) in [
        ("list", "--expect-start"),
        ("watch", "--expect-start"),
        ("list", "--interval"),
    ] {
        for tail in [
            &["--port", "--help"][..],
            &["--port", "--color=never", "3000", "--help"],
            &["--port", "3000", "--port", "3001", "-h"],
        ] {
            let result = bin()
                .args(["--color=never", command, unsupported])
                .args(tail)
                .output()
                .unwrap();
            assert!(!result.status.success(), "{command} {unsupported} {tail:?}");
            assert!(String::from_utf8_lossy(&result.stderr).contains("--port"));
        }
    }
}

#[test]
fn port_range_endpoints_use_normal_empty_state() {
    let missing = "__sherlock_missing_界_👩‍💻__";
    for port in ["1", "65535"] {
        let args = ["list", "--port", port, "--search", missing];
        let text = bin().args(args).output().unwrap();
        assert!(text.status.success(), "{:?}", text.stderr);
        assert!(String::from_utf8_lossy(&text.stdout).contains("No matching processes."));
        let json = bin().args(args).arg("--json").output().unwrap();
        assert!(json.status.success(), "{:?}", json.stderr);
        let data: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
        assert_eq!(data["processes"], serde_json::json!([]));
    }
}
