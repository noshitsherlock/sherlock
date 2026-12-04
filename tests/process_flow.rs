use noshitsherlock::{
    Entry, Scope,
    inventory::{Project, Service},
    scan, stop,
};
use serde_json::Value;
use std::{
    fs,
    io::{self, BufRead, BufReader},
    net::TcpListener,
    os::unix::process::ExitStatusExt,
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        Mutex,
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

// Keep the other fixtures and their discovery commands out of the harness listener's tree.
static FIXTURES: Mutex<()> = Mutex::new(());

struct CapturedChild {
    child: Child,
    lines: Receiver<String>,
}
impl CapturedChild {
    fn spawn(command: &mut Command) -> Self {
        let (send, lines) = mpsc::channel();
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut captured = Self { child, lines };
        let stdout = captured.child.stdout.take().unwrap();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if line.map_or(true, |line| send.send(line).is_err()) {
                    break;
                }
            }
        });
        captured
    }

    fn next_line(&self, deadline: Instant) -> String {
        self.lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("child output before deadline")
    }

    fn wait_until(&mut self, deadline: Instant) -> io::Result<Option<ExitStatus>> {
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Ok(Some(status));
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(None);
            }
            std::thread::sleep(remaining.min(Duration::from_millis(10)));
        }
    }

    fn reap(&mut self) -> io::Result<ExitStatus> {
        let start = Instant::now();
        drop(self.child.stdin.take());
        if let Some(status) = self.wait_until(start + Duration::from_secs(1))? {
            return Ok(status);
        }

        let signal = self.child.kill();
        let status = self.wait_until(start + Duration::from_secs(2))?;
        // If the child exits during kill, only a confirmed reap resolves the race.
        match (signal, status) {
            (_, Some(status)) => Ok(status),
            (Err(error), None) => Err(error),
            (Ok(()), None) => Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "child did not exit after SIGKILL",
            )),
        }
    }
}

impl Drop for CapturedChild {
    fn drop(&mut self) {
        if let Err(error) = self.reap() {
            let pid = self.child.id();
            if std::thread::panicking() {
                use io::Write;
                let _ = writeln!(io::stderr().lock(), "failed to reap child {pid}: {error}");
            } else {
                panic!("failed to reap child {pid}: {error}");
            }
        }
    }
}

struct FixtureFolder(PathBuf);
impl FixtureFolder {
    fn new(label: &str) -> Self {
        let folder = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "sherlock test {label} {} {}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&folder).unwrap();
        Self(folder)
    }
}
impl Drop for FixtureFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const PYTHON_LISTENER: &str = r#"
import contextlib, socket, sys, time
with contextlib.ExitStack() as stack:
    ports = []
    for _ in range(int(sys.argv[1])):
        listener = stack.enter_context(socket.socket())
        listener.bind(('127.0.0.1', 0))
        listener.listen()
        ports.append(listener.getsockname()[1])
    print('READY', *ports, flush=True)
    if sys.argv[2] == 'stall':
        time.sleep(60)
    else:
        sys.stdin.read()
"#;
const PYTHON_WORKER: &str = "import sys; print('READY 0', flush=True); sys.stdin.read()";

fn start_helper(port: u16, folder: &Path) -> CapturedChild {
    let helper = CapturedChild::spawn(
        Command::new("python3")
            .args(["-u", "-c", PYTHON_WORKER, &port.to_string()])
            .current_dir(folder),
    );
    assert_eq!(
        helper.next_line(Instant::now() + Duration::from_secs(15)),
        "READY 0"
    );
    helper
}

struct Fixture {
    process: CapturedChild,
    folder: FixtureFolder,
    port: u16,
    extra_port: Option<u16>,
}
impl Fixture {
    fn listener(label: &str, count: u16, stalled: bool) -> Self {
        let mut command = Command::new("python3");
        command.args(["-u", "-c", PYTHON_LISTENER, &count.to_string()]);
        if stalled {
            command.arg("stall");
        } else {
            command.arg("normal");
        }
        Self::start(command, FixtureFolder::new(label))
    }

    fn worker() -> Self {
        let mut command = Command::new("python3");
        command.args(["-u", "-c", PYTHON_WORKER]);
        Self::start(command, FixtureFolder::new("worker"))
    }

    fn custom_listener() -> Self {
        let folder = FixtureFolder::new("custom-listener");
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args([
            "--ignored",
            "--exact",
            "custom_listener_fixture",
            "--nocapture",
        ]);
        Self::start(command, folder)
    }

    fn start(mut command: Command, folder: FixtureFolder) -> Self {
        let process = CapturedChild::spawn(command.current_dir(&folder.0));
        let deadline = Instant::now() + Duration::from_secs(15);
        let ready = loop {
            let line = process.next_line(deadline);
            if line.starts_with("READY ") {
                break line;
            }
        };
        let mut values = ready.split_whitespace().skip(1);
        Self {
            process,
            folder,
            port: values.next().unwrap().parse().unwrap(),
            extra_port: values.next().map(|port| port.parse().unwrap()),
        }
    }

    fn pid(&self) -> u32 {
        self.process.child.id()
    }

    fn is_running(&mut self) -> bool {
        self.process.child.try_wait().unwrap().is_none()
    }
}

#[test]
fn stalled_fixture_and_live_helper_are_reaped() {
    let _fixtures = FIXTURES.lock().unwrap_or_else(|error| error.into_inner());
    let mut stalled = Fixture::listener("stalled", 1, true);
    let mut helper = start_helper(stalled.port, &stalled.folder.0);
    assert!(stalled.is_running());
    assert!(helper.child.try_wait().unwrap().is_none());
    let pids = [stalled.pid(), helper.child.id()];

    let start = Instant::now();
    let stalled_exit = stalled.process.reap();
    let helper_exit = helper.reap();
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(stalled_exit.unwrap().signal(), Some(libc::SIGKILL));
    assert!(helper_exit.unwrap().success());
    for pid in pids {
        let result =
            unsafe { libc::waitpid(pid as libc::pid_t, std::ptr::null_mut(), libc::WNOHANG) };
        assert_eq!(result, -1, "child {pid} was not reaped by teardown");
        assert_eq!(
            io::Error::last_os_error().raw_os_error(),
            Some(libc::ECHILD)
        );
    }
}

#[test]
#[ignore = "subprocess fixture launched by the exact-port integration test"]
fn custom_listener_fixture() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    println!("\nREADY {}", listener.local_addr().unwrap().port());
    io::copy(&mut io::stdin().lock(), &mut io::sink()).unwrap();
    drop(listener);
}

#[test]
fn real_discovery_and_deliberate_stop_flow() {
    let _fixtures = FIXTURES.lock().unwrap_or_else(|error| error.into_inner());
    let mut target = Fixture::listener("target", 1, false);
    let mut control = Fixture::listener("control", 1, false);
    let mut worker = Fixture::worker();
    let s = scan();
    let t = s
        .processes
        .iter()
        .find(|p| p.pid() == target.pid())
        .expect("target discovered");
    assert_eq!(t.cwd.as_deref(), target.folder.0.to_str());
    assert!(
        t.listeners.iter().any(|l| l.port == target.port),
        "TCP listener discovered: {t:?}; {:?}",
        s.warnings
    );
    let c = s
        .processes
        .iter()
        .find(|p| p.pid() == control.pid())
        .unwrap();
    assert!(c.listeners.iter().any(|l| l.port == control.port));
    let w = s
        .processes
        .iter()
        .find(|p| p.pid() == worker.pid())
        .unwrap();
    assert!(w.development);
    assert!(w.listeners.is_empty());
    assert_eq!(s.filtered(Scope::All, "", Some(&target.folder.0)).len(), 1);
    let bin = env!("CARGO_BIN_EXE_sherlock");
    let out = Command::new(bin)
        .args(["list", "--json", "--project"])
        .arg(&target.folder.0)
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["processes"][0]["identity"]["pid"], target.pid());
    let stale = Command::new(bin)
        .args([
            "stop",
            &target.pid().to_string(),
            "--yes",
            "--expect-start",
            "1",
        ])
        .output()
        .unwrap();
    assert!(!stale.status.success());
    assert!(target.is_running());
    let prompt = Command::new(bin)
        .args(["stop", &target.pid().to_string()])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!prompt.status.success());
    assert!(target.is_running());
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
        if !target.is_running() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(!target.is_running());
    assert!(control.is_running());
    assert!(worker.is_running());
    assert!(stop(&t.identity, false).is_err());
    let forced = Command::new(bin)
        .args([
            "stop",
            &worker.pid().to_string(),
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
    assert!(control.is_running());
}

fn sherlock() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_sherlock"));
    // The observer must be outside the harness listener's project.
    command.current_dir("/").env("COLUMNS", "60");
    command
}

fn list_text(args: &[&str]) -> String {
    let output = sherlock().arg("list").args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn list_json(args: &[&str]) -> Value {
    serde_json::from_str(&list_text(args)).unwrap()
}

fn pids(records: &Value) -> Vec<u32> {
    records
        .as_array()
        .unwrap()
        .iter()
        .map(|record| {
            record["identity"]["pid"]
                .as_u64()
                .unwrap()
                .try_into()
                .unwrap()
        })
        .collect()
}

#[test]
fn exact_port_filters_list_and_watch() {
    let _fixtures = FIXTURES.lock().unwrap_or_else(|error| error.into_inner());
    let mut target = Fixture::listener("port-target", 2, false);
    let mut control = Fixture::custom_listener();
    let mut text_only_process = start_helper(target.port, &target.folder.0);
    let helper = text_only_process.child.id();
    let port = target.port.to_string();
    let target_pid = target.pid();
    let control_pid = control.pid();
    let project = target.folder.0.to_str().unwrap();
    let other_project = control.folder.0.to_str().unwrap();

    let baseline = list_json(&["--json", "--project", project]);
    let mut expected = vec![target_pid, helper];
    expected.sort_unstable();
    assert_eq!(pids(&baseline["processes"]), expected);
    let text_only = baseline["processes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["identity"]["pid"] == helper)
        .unwrap();
    assert!(
        text_only["identity"]["command"]
            .as_array()
            .unwrap()
            .contains(&Value::from(port.as_str()))
    );
    assert_eq!(text_only["listeners"], serde_json::json!([]));
    let baseline_text = list_text(&["--project", project]);
    assert!(baseline_text.contains("Development · 2 processes"));
    let first_row = baseline_text.find(&format!("PID {} ·", expected[0]));
    let second_row = baseline_text.find(&format!("PID {} ·", expected[1]));
    assert!(first_row.unwrap() < second_row.unwrap());

    let text = list_text(&["--port", &port]);
    assert!(text.contains("TCP listeners"));
    assert!(text.contains(&format!("PID {target_pid} ·")));
    assert!(!text.contains(&format!("PID {control_pid} ·")));
    assert!(!text.contains(&format!("PID {helper} ·")));

    let flat = list_json(&["--port", &port, "--json"]);
    assert_eq!(pids(&flat["processes"]), [target_pid]);
    assert!(flat["scanned_at"].is_number());
    assert!(flat["warnings"].is_array());
    assert_eq!(flat.as_object().unwrap().len(), 3);
    let listeners = flat["processes"][0]["listeners"].as_array().unwrap();
    assert_eq!(listeners.len(), 2);
    for port in [target.port, target.extra_port.unwrap()] {
        assert!(listeners.iter().any(|listener| listener["port"] == port));
    }
    let alternate = target.extra_port.unwrap().to_string();
    assert_eq!(
        pids(&list_json(&["--port", &alternate, "--json"])["processes"]),
        [target_pid]
    );
    for scope in ["--all", "--listeners"] {
        for args in [[scope, "--port", &port], ["--port", &port, scope]] {
            let mut options = args.to_vec();
            options.push("--json");
            assert_eq!(pids(&list_json(&options)["processes"]), [target_pid]);
        }
    }
    let custom = list_json(&[
        "--port",
        &control.port.to_string(),
        "--runtime",
        "unknown",
        "--json",
    ]);
    assert_eq!(pids(&custom["processes"]), [control_pid]);
    assert_eq!(custom["processes"][0]["development"], false);

    let combined = [
        "--port",
        &port,
        "--search",
        "port-target",
        "--project",
        project,
        "--runtime",
        "node,python",
        "--purpose",
        "server",
        "--kind",
        "watcher",
        "--json",
    ];
    assert_eq!(pids(&list_json(&combined)["processes"]), [target_pid]);
    for (index, replacement) in [
        (3, "__missing_sherlock_fixture__"),
        (5, other_project),
        (7, "node"),
        (9, "database"),
    ] {
        let mut mismatched = combined;
        mismatched[index] = replacement;
        assert!(pids(&list_json(&mismatched)["processes"]).is_empty());
    }
    let empty = list_text(&["--port", &port, "--project", other_project]);
    assert!(empty.contains("No matching processes."));
    assert!(
        pids(&list_json(&["--port", &port, "--project", other_project, "--json"])["processes"])
            .is_empty()
    );

    let watch = CapturedChild::spawn(sherlock().args([
        "watch",
        "--port",
        &port,
        "--interval",
        "1",
        "--json",
    ]));
    let deadline = Instant::now() + Duration::from_secs(15);
    for _ in 0..2 {
        let frame: Value = serde_json::from_str(&watch.next_line(deadline)).unwrap();
        assert_eq!(pids(&frame["processes"]), [target_pid]);
    }
    drop(watch);
    assert!(target.is_running());
    assert!(control.is_running());
    assert!(text_only_process.child.try_wait().unwrap().is_none());
}

#[test]
fn exact_port_tree_keeps_observed_child_as_context() {
    use io::Write;

    let _fixtures = FIXTURES.lock().unwrap_or_else(|error| error.into_inner());
    // The harness owns the sockets and is the helper's observed parent.
    let first = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let second = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = first.local_addr().unwrap().port();
    let alternate = second.local_addr().unwrap().port();
    let target_pid = std::process::id();
    let child = start_helper(port, &std::env::current_dir().unwrap());
    let helper = child.child.id();

    let port_arg = port.to_string();
    let flat = list_json(&["--port", &port_arg, "--json"]);
    assert_eq!(pids(&flat["processes"]), [target_pid]);
    let listeners = flat["processes"][0]["listeners"].as_array().unwrap();
    assert_eq!(listeners.len(), 2);
    assert!(
        listeners
            .iter()
            .any(|listener| listener["port"] == alternate)
    );

    let grouped = list_text(&["--port", &port_arg, "--group", "project"]);
    assert!(grouped.contains("1 matching processes · grouped by project"));
    assert!(!grouped.contains(&format!("{helper}  ")));
    let tree = list_text(&["--port", &port_arg, "--tree"]);
    let parent_row = tree.find(&format!("↳ {target_pid}  ")).unwrap();
    let helper_row = tree.find(&format!("↳ {helper}  ")).unwrap();
    assert!(parent_row < helper_row);
    assert!(
        tree[helper_row..]
            .lines()
            .take(2)
            .any(|line| line.contains("context"))
    );
    let grouped_json = list_json(&["--port", &port_arg, "--group", "project", "--json"]);
    assert!(grouped_json.get("tree_context").is_none());
    assert_eq!(pids(&grouped_json["processes"]), [target_pid]);
    assert!(grouped_json["projects"].is_array());
    assert!(grouped_json["services"].is_array());
    assert!(grouped_json["classifications"][target_pid.to_string()].is_object());
    let mut tree_json = list_json(&["--port", &port_arg, "--tree", "--json"]);
    assert!(tree_json["projects"].is_array());
    assert!(tree_json["services"].is_array());
    assert!(tree_json["classifications"][helper.to_string()].is_object());
    assert_eq!(pids(&tree_json["processes"]), [target_pid]);
    let target: Entry = serde_json::from_value(tree_json["processes"][0].take()).unwrap();
    let context: Vec<Entry> = serde_json::from_value(tree_json["tree_context"].take()).unwrap();
    let services: Vec<Service> = serde_json::from_value(tree_json["services"].take()).unwrap();
    let projects: Vec<Project> = serde_json::from_value(tree_json["projects"].take()).unwrap();
    let service = services
        .iter()
        .find(|service| service.pids.contains(&target_pid))
        .expect("listener service");
    let project = projects
        .iter()
        .find(|project| project.id == service.project_id)
        .expect("listener service project");
    let project_path = Path::new(project.path.as_deref().expect("assigned listener project"));

    let mut invalid_members = Vec::new();
    for (entry, primary) in
        std::iter::once((&target, true)).chain(context.iter().map(|entry| (entry, false)))
    {
        let pid = entry.pid();
        let ancestors: Vec<_> = entry
            .ancestors
            .iter()
            .map(|ancestor| ancestor.pid)
            .collect();
        let in_branch = pid == service.root_pid
            || (ancestors.first().copied() == entry.parent
                && ancestors.contains(&service.root_pid));
        let in_service = service.pids.contains(&pid);
        let in_project = project.pids.contains(&pid)
            && entry
                .cwd
                .as_deref()
                .and_then(|cwd| Path::new(cwd).canonicalize().ok())
                .is_some_and(|cwd| {
                    cwd.starts_with(project_path)
                        && cwd
                            .ancestors()
                            .take_while(|path| *path != project_path)
                            .all(|path| !path.join(".git").exists())
                });
        let matches_port = entry.listeners.iter().any(|listener| listener.port == port);
        // Bypass test output capture so the frozen host run records the observed relationships.
        writeln!(
            io::stderr().lock(),
            "tree listener {target_pid}, helper {helper}, service root {}, PID {pid}, parent {:?}, ancestors {ancestors:?}, in service {in_service}, in branch {in_branch}, in project {in_project}, matches port {matches_port}",
            service.root_pid,
            entry.parent,
        )
        .unwrap();
        if !(in_branch && in_service && in_project && matches_port == primary) {
            invalid_members.push(pid);
        }
    }
    assert!(
        invalid_members.is_empty(),
        "invalid tree members {invalid_members:?}"
    );
    assert!(
        service.root_pid == target_pid
            || context.iter().any(|entry| entry.pid() == service.root_pid),
        "service root {} missing from tree",
        service.root_pid,
    );
    let helper_entry = context
        .iter()
        .find(|entry| entry.pid() == helper)
        .expect("spawned helper in tree context");
    assert_eq!(helper_entry.parent, Some(target_pid));
    assert!(helper_entry.listeners.is_empty());
}
