//! Shared discovery and deliberate, single-process termination.
pub mod bulk;
pub mod inventory;
pub mod ports;

use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Identity {
    pub pid: u32,
    pub started: u64,
    pub executable: Option<String>,
    pub command: Vec<String>,
    pub uid: Option<u32>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ancestor {
    pub pid: u32,
    pub name: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub identity: Identity,
    pub name: String,
    pub cwd: Option<String>,
    pub parent: Option<u32>,
    pub ancestors: Vec<Ancestor>,
    pub agent: Option<String>,
    pub listeners: Vec<ports::Listener>,
    pub development: bool,
    pub memory_bytes: u64,
    pub age_seconds: u64,
}
impl Entry {
    pub fn pid(&self) -> u32 {
        self.identity.pid
    }
    pub fn folder(&self) -> &str {
        self.cwd.as_deref().unwrap_or("unknown")
    }
    pub fn command_display(&self) -> String {
        self.identity
            .command
            .iter()
            .map(|s| format!("{s:?}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn ports_display(&self) -> String {
        self.listeners
            .iter()
            .map(|p| p.address.clone())
            .collect::<Vec<_>>()
            .join(", ")
    }
    pub fn matches(&self, query: &str, project: Option<&Path>) -> bool {
        if let Some(project) = project
            && !self
                .cwd
                .as_deref()
                .is_some_and(|cwd| Path::new(cwd).starts_with(project))
        {
            return false;
        }
        let haystack = format!(
            "{} {} {} {} {} {}",
            self.pid(),
            self.name,
            self.folder(),
            self.command_display(),
            self.ports_display(),
            self.agent.as_deref().unwrap_or("")
        );
        haystack.to_lowercase().contains(&query.to_lowercase())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub processes: Vec<Entry>,
    pub warnings: Vec<String>,
    pub scanned_at: u64,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Development,
    Listeners,
    All,
}
impl Snapshot {
    pub fn filtered<'a>(
        &'a self,
        scope: Scope,
        query: &str,
        project: Option<&Path>,
    ) -> Vec<&'a Entry> {
        self.processes
            .iter()
            .filter(|p| match scope {
                Scope::Development => p.development || !p.listeners.is_empty(),
                Scope::Listeners => !p.listeners.is_empty(),
                Scope::All => true,
            })
            .filter(|p| p.matches(query, project))
            .collect()
    }
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn current_uid() -> u32 {
    // SAFETY: geteuid takes no pointers and has no preconditions on supported Unix hosts.
    unsafe { libc::geteuid() }
}
fn system() -> System {
    let mut s = System::new();
    s.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::everything()
            .without_environ()
            .with_cwd(UpdateKind::Always)
            .with_cmd(UpdateKind::Always)
            .with_exe(UpdateKind::Always),
    );
    s
}
fn identity(p: &sysinfo::Process) -> Identity {
    Identity {
        pid: p.pid().as_u32(),
        started: p.start_time(),
        executable: p.exe().map(|x| x.to_string_lossy().into_owned()),
        command: p
            .cmd()
            .iter()
            .map(|x| x.to_string_lossy().into_owned())
            .collect(),
        uid: p.user_id().map(|x| **x),
    }
}
fn runtime(name: &str) -> bool {
    let n = name.to_lowercase();
    [
        "node",
        "nodejs",
        "bun",
        "deno",
        "python",
        "python3",
        "ruby",
        "php",
        "java",
        "cargo",
        "rustc",
        "go",
        "dotnet",
        "uvicorn",
        "gunicorn",
        "npm",
        "npx",
        "pnpm",
        "yarn",
        "vite",
        "next",
        "redis-server",
        "postgres",
        "mysqld",
        "mongod",
        "docker",
        "uv",
        "codex",
        "claude",
        "aider",
        "opencode",
        "webpack",
        "esbuild",
    ]
    .iter()
    .any(|r| n == *r)
        || n.starts_with("python3.")
}
fn agent_name(name: &str) -> Option<&'static str> {
    match name.to_lowercase().as_str() {
        "codex" => Some("Codex"),
        "claude" => Some("Claude Code"),
        "aider" => Some("Aider"),
        "opencode" => Some("OpenCode"),
        _ => None,
    }
}
fn ancestors(s: &System, start: Option<Pid>) -> Vec<Ancestor> {
    let mut at = start;
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    while let Some(pid) = at {
        if !seen.insert(pid) || result.len() >= 64 {
            break;
        }
        let Some(p) = s.process(pid) else {
            break;
        };
        result.push(Ancestor {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().into_owned(),
        });
        at = p.parent();
    }
    result
}
pub fn scan() -> Snapshot {
    let s = system();
    let uid = current_uid();
    let own_pids: HashSet<u32> = s
        .processes()
        .values()
        .filter(|p| p.user_id().is_some_and(|id| **id == uid))
        .map(|p| p.pid().as_u32())
        .collect();
    let (mut listeners, warnings) = ports::discover(&own_pids);
    let mut processes = Vec::new();
    for p in s
        .processes()
        .values()
        .filter(|p| own_pids.contains(&p.pid().as_u32()))
    {
        let id = identity(p);
        let name = p.name().to_string_lossy().into_owned();
        let lineage = ancestors(&s, p.parent());
        let agent = agent_name(&name)
            .or_else(|| lineage.iter().find_map(|a| agent_name(&a.name)))
            .map(str::to_owned);
        let command_name = id
            .command
            .first()
            .and_then(|c| Path::new(c).file_name())
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_default();
        let development = runtime(&name) || runtime(&command_name);
        processes.push(Entry {
            identity: id,
            name,
            cwd: p.cwd().map(|x| x.to_string_lossy().into_owned()),
            parent: p.parent().map(|p| p.as_u32()),
            ancestors: lineage,
            agent,
            listeners: listeners.remove(&p.pid().as_u32()).unwrap_or_default(),
            development,
            memory_bytes: p.memory(),
            age_seconds: now().saturating_sub(p.start_time()),
        });
    }
    processes.sort_by(|a, b| a.folder().cmp(b.folder()).then(a.pid().cmp(&b.pid())));
    Snapshot {
        processes,
        warnings,
        scanned_at: now(),
    }
}

/// Validates against a freshly observed process, never just a PID from a previous list.
fn validate(
    expected: &Identity,
    fresh: &Identity,
    protected: &HashSet<u32>,
    uid: u32,
) -> Result<(), String> {
    if expected.pid <= 1 || protected.contains(&expected.pid) {
        return Err("Refusing to stop NoShitSherlock, its ancestors, or PID 0/1".into());
    }
    if fresh.uid != Some(uid) || fresh.uid == Some(0) {
        return Err("Refusing to stop a root-owned, unknown-owner, or other-user process".into());
    }
    if expected != fresh
        || fresh.started == 0
        || fresh.executable.is_none()
        || fresh.command.is_empty()
    {
        return Err(
            "Process identity changed or is incomplete. Refresh and select it again".into(),
        );
    }
    Ok(())
}
#[derive(Debug, Serialize)]
pub struct StopResult {
    pub pid: u32,
    pub signal: String,
    pub exited: bool,
    pub message: String,
}
pub fn stop(expected: &Identity, force: bool) -> Result<StopResult, String> {
    let s = system();
    let p = s
        .process(Pid::from_u32(expected.pid))
        .ok_or("Process already exited; no signal sent")?;
    let me = std::process::id();
    let mut protected: HashSet<u32> = ancestors(&s, Some(Pid::from_u32(me)))
        .iter()
        .map(|a| a.pid)
        .collect();
    protected.insert(me);
    validate(expected, &identity(p), &protected, current_uid())?;
    let sig = if force { Signal::Kill } else { Signal::Term };
    match p.kill_with(sig) {
        Some(true) => {}
        Some(false) => {
            return Err("OS refused the signal (process exited or permission denied)".into());
        }
        None => return Err("Signal unsupported on this platform".into()),
    }
    let mut check = System::new();
    let mut exited = false;
    for _ in 0..8 {
        std::thread::sleep(Duration::from_millis(100));
        check.refresh_processes(
            ProcessesToUpdate::Some(&[Pid::from_u32(expected.pid)]),
            true,
        );
        if check.process(Pid::from_u32(expected.pid)).is_none_or(|p| {
            p.start_time() != expected.started || p.status() == sysinfo::ProcessStatus::Zombie
        }) {
            exited = true;
            break;
        }
    }
    let signal = if force { "SIGKILL" } else { "SIGTERM" }.to_owned();
    Ok(StopResult {
        pid: expected.pid,
        signal: signal.clone(),
        exited,
        message: if exited {
            format!("PID {} exited after {signal}", expected.pid)
        } else {
            format!(
                "{signal} sent to PID {}; still running. Refresh before considering force stop. A supervisor may respawn it.",
                expected.pid
            )
        },
    })
}

pub fn summary_counts(snapshot: &Snapshot) -> BTreeMap<&'static str, usize> {
    BTreeMap::from([
        ("processes", snapshot.processes.len()),
        (
            "development",
            snapshot
                .processes
                .iter()
                .filter(|p| p.development || !p.listeners.is_empty())
                .count(),
        ),
        (
            "listeners",
            snapshot
                .processes
                .iter()
                .filter(|p| !p.listeners.is_empty())
                .count(),
        ),
    ])
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id() -> Identity {
        Identity {
            pid: 1234,
            started: 55,
            executable: Some("/bin/node".into()),
            command: vec!["node".into()],
            uid: Some(501),
        }
    }
    #[test]
    fn stale_or_unsafe_identity_is_rejected() {
        let a = id();
        let protected = HashSet::new();
        assert!(validate(&a, &a, &protected, 501).is_ok());
        for altered in [
            Identity {
                started: 56,
                ..a.clone()
            },
            Identity {
                command: vec!["other".into()],
                ..a.clone()
            },
            Identity {
                executable: None,
                ..a.clone()
            },
            Identity {
                uid: Some(502),
                ..a.clone()
            },
        ] {
            assert!(validate(&a, &altered, &protected, 501).is_err());
        }
        assert!(validate(&a, &a, &HashSet::from([1234]), 501).is_err());
        assert!(validate(&a, &a, &protected, 502).is_err());
        let root = Identity {
            uid: Some(0),
            ..a.clone()
        };
        assert!(validate(&root, &root, &protected, 0).is_err());
    }
    #[test]
    fn classification_is_narrow_and_version_aware() {
        assert!(runtime("python3.14"));
        assert!(runtime("node"));
        assert!(!runtime("node-not-a-runtime"));
        assert!(!runtime("Finder"));
    }
    #[test]
    fn project_filter_respects_path_boundaries() {
        let p = Entry {
            identity: id(),
            name: "node".into(),
            cwd: Some("/tmp/app-other".into()),
            parent: None,
            ancestors: vec![],
            agent: None,
            listeners: vec![],
            development: true,
            memory_bytes: 0,
            age_seconds: 0,
        };
        assert!(!p.matches("", Some(Path::new("/tmp/app"))));
        assert!(p.matches("NODE", None));
    }
}
