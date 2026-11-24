use noshitsherlock::{Scope, scan, stop};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
struct Fixture {
    child: Child,
    folder: PathBuf,
    port: u16,
}
impl Fixture {
    fn new(label: &str, listener: bool) -> Self {
        let folder = std::env::temp_dir().join(format!(
            "sherlock test {label} {} {}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&folder).unwrap();
        let source = if listener {
            "import socket,time; s=socket.socket(); s.bind(('127.0.0.1',0)); s.listen(); print(s.getsockname()[1],flush=True); time.sleep(180)"
        } else {
            "import time; print(0,flush=True); time.sleep(180)"
        };
        let mut child = Command::new("python3")
            .args(["-u", "-c", source])
            .current_dir(&folder)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        Self {
            child,
            folder: folder.canonicalize().unwrap(),
            port: line.trim().parse().unwrap(),
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.folder);
    }
}
#[test]
fn real_discovery_and_deliberate_stop_flow() {
    let mut target = Fixture::new("target", true);
    let mut control = Fixture::new("control", true);
    let mut worker = Fixture::new("worker", false);
    let s = scan();
    let t = s
        .processes
        .iter()
        .find(|p| p.pid() == target.child.id())
        .expect("target discovered");
    assert_eq!(t.cwd.as_deref(), target.folder.to_str());
    assert!(
        t.listeners.iter().any(|l| l.port == target.port),
        "TCP listener discovered: {t:?}; {:?}",
        s.warnings
    );
    let c = s
        .processes
        .iter()
        .find(|p| p.pid() == control.child.id())
        .unwrap();
    assert!(c.listeners.iter().any(|l| l.port == control.port));
    let w = s
        .processes
        .iter()
        .find(|p| p.pid() == worker.child.id())
        .unwrap();
    assert!(w.development);
    assert!(w.listeners.is_empty());
    assert_eq!(s.filtered(Scope::All, "", Some(&target.folder)).len(), 1);
    let bin = env!("CARGO_BIN_EXE_sherlock");
    let out = Command::new(bin)
        .args(["list", "--json", "--project"])
        .arg(&target.folder)
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["processes"][0]["identity"]["pid"], target.child.id());
    let stale = Command::new(bin)
        .args([
            "stop",
            &target.child.id().to_string(),
            "--yes",
            "--expect-start",
            "1",
        ])
        .output()
        .unwrap();
    assert!(!stale.status.success());
    assert!(target.child.try_wait().unwrap().is_none());
    let prompt = Command::new(bin)
        .args(["stop", &target.child.id().to_string()])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!prompt.status.success());
    assert!(target.child.try_wait().unwrap().is_none());
    let mut stale_id = t.identity.clone();
    stale_id.started += 1;
    assert!(stop(&stale_id, false).is_err());
    let me = s
        .processes
        .iter()
        .find(|p| p.pid() == std::process::id())
        .unwrap();
    assert!(stop(&me.identity, false).is_err());
    let result = stop(&t.identity, false).unwrap();
    assert!(result.exited, "{result:?}");
    for _ in 0..20 {
        if target.child.try_wait().unwrap().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(target.child.try_wait().unwrap().is_some());
    assert!(control.child.try_wait().unwrap().is_none());
    assert!(worker.child.try_wait().unwrap().is_none());
    assert!(stop(&t.identity, false).is_err());
    let forced = Command::new(bin)
        .args([
            "stop",
            &worker.child.id().to_string(),
            "--force",
            "--yes",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        forced.status.success(),
        "{}",
        String::from_utf8_lossy(&forced.stderr)
    );
    let result: serde_json::Value = serde_json::from_slice(&forced.stdout).unwrap();
    assert_eq!(result["signal"], "SIGKILL");
    assert!(control.child.try_wait().unwrap().is_none());
}
