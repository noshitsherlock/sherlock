//! Observed classification and conservative service boundaries.
use crate::{Entry, Snapshot};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Runtime {
    Node,
    Bun,
    Deno,
    Python,
    Php,
    Ruby,
    Java,
    Dotnet,
    Go,
    Rust,
    Unknown,
}
impl Runtime {
    pub const ALL: [Self; 11] = [
        Self::Node,
        Self::Bun,
        Self::Deno,
        Self::Python,
        Self::Php,
        Self::Ruby,
        Self::Java,
        Self::Dotnet,
        Self::Go,
        Self::Rust,
        Self::Unknown,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Node => "node",
            Self::Bun => "bun",
            Self::Deno => "deno",
            Self::Python => "python",
            Self::Php => "php",
            Self::Ruby => "ruby",
            Self::Java => "java",
            Self::Dotnet => "dotnet",
            Self::Go => "go",
            Self::Rust => "rust",
            Self::Unknown => "unknown",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Node => "Node.js",
            Self::Php => "PHP",
            Self::Dotnet => ".NET",
            Self::Unknown => "Unknown / custom",
            _ => self.key(),
        }
    }
    pub fn parse(value: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|x| x.key() == value.to_lowercase())
            .ok_or_else(|| format!("Unknown runtime {value:?}"))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Purpose {
    Server,
    Agent,
    Database,
    Watcher,
    Unknown,
}
impl Purpose {
    pub const ALL: [Self; 5] = [
        Self::Server,
        Self::Agent,
        Self::Database,
        Self::Watcher,
        Self::Unknown,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Server => "server",
            Self::Agent => "agent",
            Self::Database => "database",
            Self::Watcher => "watcher",
            Self::Unknown => "unknown",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Server => "Listening servers",
            Self::Agent => "Agents",
            Self::Database => "Databases",
            Self::Watcher => "Watchers / builds",
            Self::Unknown => "Unknown",
        }
    }
    pub fn parse(value: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|x| x.key() == value.to_lowercase())
            .ok_or_else(|| format!("Unknown purpose {value:?}"))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Classification {
    pub runtime: Runtime,
    pub framework: Option<String>,
    pub purposes: Vec<Purpose>,
}
impl Classification {
    pub fn matches(&self, runtimes: &[Runtime], purposes: &[Purpose]) -> bool {
        (runtimes.is_empty() || runtimes.contains(&self.runtime))
            && (purposes.is_empty() || purposes.iter().any(|p| self.purposes.contains(p)))
    }
}
fn basename(s: &str) -> String {
    Path::new(s)
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
fn names(p: &Entry) -> Vec<String> {
    std::iter::once(p.name.to_lowercase())
        .chain(p.identity.command.iter().map(|s| basename(s)))
        .collect()
}
pub fn classify(p: &Entry) -> Classification {
    let n = basename(p.identity.executable.as_deref().unwrap_or(&p.name));
    let command_names = names(p);
    let runtime = match n.as_str() {
        "node" | "nodejs" | "npm" | "pnpm" | "yarn" => Runtime::Node,
        "bun" => Runtime::Bun,
        "deno" => Runtime::Deno,
        "php" | "php-fpm" => Runtime::Php,
        "ruby" => Runtime::Ruby,
        "java" => Runtime::Java,
        "dotnet" => Runtime::Dotnet,
        "go" => Runtime::Go,
        "cargo" | "rustc" => Runtime::Rust,
        n if n == "python"
            || n.strip_prefix("python").is_some_and(|v| {
                !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.')
            }) =>
        {
            Runtime::Python
        }
        _ => Runtime::Unknown,
    };
    let agent = command_names.iter().any(|n| {
        matches!(
            n.as_str(),
            "codex" | "codex.js" | "claude" | "claude.js" | "aider" | "opencode"
        ) || n == "@anthropic-ai/claude-code"
    });
    let database = matches!(
        n.as_str(),
        "postgres"
            | "postmaster"
            | "mysqld"
            | "mariadbd"
            | "redis-server"
            | "mongod"
            | "memcached"
            | "valkey-server"
    );
    let watcher = command_names.iter().any(|n| {
        matches!(
            n.as_str(),
            "tsc"
                | "tsc.js"
                | "webpack"
                | "webpack.js"
                | "rollup"
                | "esbuild"
                | "nodemon"
                | "watchexec"
                | "cargo-watch"
        )
    }) || p.identity.command.iter().any(|a| a == "--watch");
    let framework = command_names
        .iter()
        .find_map(|n| match n.as_str() {
            "vite" | "vite.js" => Some("Vite"),
            "next" | "next-server" => Some("Next.js"),
            "astro" => Some("Astro"),
            "uvicorn" => Some("Uvicorn"),
            "gunicorn" => Some("Gunicorn"),
            "flask" => Some("Flask"),
            "django-admin" | "manage.py" => Some("Django"),
            "http.server" => Some("Python HTTP"),
            _ => None,
        })
        .map(str::to_owned);
    let mut purposes = vec![];
    if !p.listeners.is_empty() {
        purposes.push(Purpose::Server);
    }
    if agent {
        purposes.push(Purpose::Agent);
    }
    if database {
        purposes.push(Purpose::Database);
    }
    if watcher {
        purposes.push(Purpose::Watcher);
    }
    if purposes.is_empty() {
        purposes.push(Purpose::Unknown);
    }
    Classification {
        runtime,
        framework,
        purposes,
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: Option<String>,
    pub pids: Vec<u32>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Service {
    pub id: String,
    pub root_pid: u32,
    pub project_id: String,
    pub pids: Vec<u32>,
    pub eligible: bool,
    pub exclusion: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub classifications: BTreeMap<u32, Classification>,
    pub projects: Vec<Project>,
    pub services: Vec<Service>,
}
fn project_path(cwd: Option<&str>) -> Option<String> {
    let path = PathBuf::from(cwd?);
    if !path.is_absolute() {
        return None;
    }
    let path = path.canonicalize().unwrap_or(path);
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if path.parent().is_none() || home.as_ref() == Some(&path) {
        return None;
    }
    let mut at = Some(path.as_path());
    for _ in 0..64 {
        let Some(dir) = at else { break };
        if dir.parent().is_none() || home.as_deref() == Some(dir) {
            break;
        }
        if dir.join(".git").exists() {
            return Some(dir.to_string_lossy().into_owned());
        }
        at = dir.parent();
    }
    Some(path.to_string_lossy().into_owned())
}
fn launcher(p: &Entry) -> bool {
    let n = names(p);
    n.iter().take(3).any(|n| {
        matches!(
            n.as_str(),
            "npm"
                | "npm-cli.js"
                | "pnpm"
                | "pnpm.cjs"
                | "yarn"
                | "yarn.js"
                | "bun"
                | "nodemon"
                | "uvicorn"
                | "gunicorn"
        )
    })
}
fn shell(p: &Entry) -> bool {
    matches!(p.name.as_str(), "sh" | "bash" | "zsh" | "fish" | "dash")
}
fn dangerous(p: &Entry, c: &Classification) -> bool {
    c.purposes.contains(&Purpose::Agent)
        || c.purposes.contains(&Purpose::Database)
        || matches!(
            p.name.to_lowercase().as_str(),
            "code" | "electron" | "cursor" | "zed" | "terminal" | "iterm2"
        )
}
impl Inventory {
    pub fn build(snapshot: &Snapshot) -> Self {
        let entries: BTreeMap<_, _> = snapshot.processes.iter().map(|p| (p.pid(), p)).collect();
        let classifications: BTreeMap<_, _> =
            entries.iter().map(|(&id, p)| (id, classify(p))).collect();
        let mut projects: BTreeMap<String, Project> = BTreeMap::new();
        let mut project_ids = BTreeMap::new();
        let mut cache = BTreeMap::new();
        for p in &snapshot.processes {
            let path = cache
                .entry(p.cwd.clone())
                .or_insert_with(|| project_path(p.cwd.as_deref()))
                .clone();
            let id = path.clone().unwrap_or_else(|| "unassigned".into());
            project_ids.insert(p.pid(), id.clone());
            projects
                .entry(id.clone())
                .or_insert_with(|| Project {
                    id: id.clone(),
                    name: path
                        .as_deref()
                        .and_then(|p| Path::new(p).file_name())
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "Unassigned".into()),
                    path,
                    pids: vec![],
                })
                .pids
                .push(p.pid());
        }
        let children = |pid: u32| {
            entries
                .values()
                .filter(move |p| p.parent == Some(pid))
                .map(|p| p.pid())
                .collect::<Vec<_>>()
        };
        let descendants = |root: u32| {
            let mut found = BTreeSet::new();
            let mut pending = vec![root];
            while let Some(id) = pending.pop() {
                if found.insert(id) {
                    pending.extend(children(id));
                }
            }
            found
        };
        let mut services = vec![];
        let mut assigned = HashSet::new();
        let listener_ids: Vec<_> = entries
            .values()
            .filter(|p| !p.listeners.is_empty())
            .map(|p| p.pid())
            .collect();
        for seed in listener_ids {
            if assigned.contains(&seed) {
                continue;
            }
            let mut root = seed;
            let mut ambiguous = false;
            let mut seen = HashSet::from([seed]);
            while let Some(parent) = entries[&root]
                .parent
                .and_then(|id| entries.get(&id).copied())
            {
                if !seen.insert(parent.pid())
                    || project_ids[&parent.pid()] != project_ids[&seed]
                    || dangerous(parent, &classifications[&parent.pid()])
                {
                    break;
                }
                let internal_shell = shell(parent)
                    && parent.identity.command.iter().any(|a| a == "-c")
                    && parent
                        .parent
                        .and_then(|id| entries.get(&id))
                        .is_some_and(|p| launcher(p));
                if !(launcher(parent) || internal_shell) {
                    break;
                }
                let branch = descendants(parent.pid());
                if branch
                    .iter()
                    .filter(|id| !entries[id].listeners.is_empty())
                    .count()
                    != 1
                    || branch.iter().any(|id| {
                        project_ids[id] != project_ids[&seed]
                            || dangerous(entries[id], &classifications[id])
                    })
                {
                    ambiguous = true;
                    break;
                }
                root = parent.pid();
            }
            let branch = descendants(root);
            let mut pids = vec![];
            let mut blocked = ambiguous;
            for id in branch {
                let p = entries[&id];
                if project_ids[&id] != project_ids[&seed]
                    || dangerous(p, &classifications[&id])
                    || (shell(p) && id != root && !p.identity.command.iter().any(|a| a == "-c"))
                {
                    blocked = true;
                    if id != root {
                        continue;
                    }
                }
                pids.push(id);
            }
            let eligible = !blocked
                && !shell(entries[&root])
                && !dangerous(entries[&root], &classifications[&root])
                && project_ids[&root] != "unassigned";
            assigned.extend(pids.iter().copied());
            services.push(Service{id:format!("{}:{}",root,entries[&root].identity.started),root_pid:root,project_id:project_ids[&root].clone(),pids,eligible,exclusion:(!eligible).then(||"Contains protected, cross-project, or ambiguous descendants; stop individual processes explicitly".into())});
        }
        for (&id, p) in &entries {
            if assigned.contains(&id) {
                continue;
            }
            let c = &classifications[&id];
            let eligible = c.purposes.contains(&Purpose::Watcher)
                && !dangerous(p, c)
                && project_ids[&id] != "unassigned"
                && children(id).is_empty();
            services.push(Service {
                id: format!("{id}:{}", p.identity.started),
                root_pid: id,
                project_id: project_ids[&id].clone(),
                pids: vec![id],
                eligible,
                exclusion: (!eligible).then(|| {
                    if dangerous(p, c) {
                        "Agent, database, or shared application excluded".into()
                    } else {
                        "No isolated server or watcher boundary established".into()
                    }
                }),
            });
        }
        services.sort_by_key(|s| s.root_pid);
        Self {
            classifications,
            projects: projects.into_values().collect(),
            services,
        }
    }
    pub fn classification(&self, pid: u32) -> Option<&Classification> {
        self.classifications.get(&pid)
    }
    pub fn service_for(&self, pid: u32) -> Option<&Service> {
        self.services.iter().find(|s| s.pids.contains(&pid))
    }
    pub fn depth(&self, snapshot: &Snapshot, pid: u32) -> usize {
        let Some(service) = self.service_for(pid) else {
            return 0;
        };
        let mut at = pid;
        let mut seen = HashSet::new();
        let mut depth = 0;
        while at != service.root_pid && seen.insert(at) {
            let Some(parent) = snapshot
                .processes
                .iter()
                .find(|p| p.pid() == at)
                .and_then(|p| p.parent)
            else {
                break;
            };
            if !service.pids.contains(&parent) {
                break;
            }
            depth += 1;
            at = parent;
        }
        depth
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    pub(crate) fn entry(pid: u32, name: &str, parent: Option<u32>, listening: bool) -> Entry {
        Entry {
            identity: crate::Identity {
                pid,
                started: 100,
                executable: Some(format!("/usr/bin/{name}")),
                command: vec![name.into()],
                uid: Some(501),
            },
            name: name.into(),
            cwd: Some("/tmp/wir-test-project".into()),
            parent,
            ancestors: vec![],
            agent: None,
            listeners: if listening {
                vec![crate::ports::Listener {
                    address: format!("127.0.0.1:{}", 10000 + pid),
                    port: (10000 + pid) as u16,
                }]
            } else {
                vec![]
            },
            development: true,
            memory_bytes: 0,
            age_seconds: 0,
        }
    }
    pub(crate) fn snapshot(processes: Vec<Entry>) -> Snapshot {
        Snapshot {
            processes,
            warnings: vec![],
            scanned_at: 100,
        }
    }
    #[test]
    fn runtime_and_purpose_are_independent_and_agent_origin_is_not_agent_purpose() {
        let mut p = entry(2, "node", None, true);
        p.agent = Some("Codex".into());
        let c = classify(&p);
        assert_eq!(c.runtime, Runtime::Node);
        assert_eq!(c.purposes, vec![Purpose::Server]);
        assert!(c.matches(&[Runtime::Node], &[Purpose::Server]));
        assert!(!c.matches(&[Runtime::Bun], &[]));
        let c = classify(&entry(3, "my-custom-server", None, true));
        assert_eq!(c.runtime, Runtime::Unknown);
        assert!(c.purposes.contains(&Purpose::Server));
        let c = classify(&entry(4, "redis-server", None, true));
        assert!(c.purposes.contains(&Purpose::Database));
    }
    #[test]
    fn isolated_launcher_includes_helpers_but_never_shared_agent() {
        let s = snapshot(vec![
            entry(10, "codex", None, false),
            entry(11, "npm", Some(10), false),
            entry(12, "node", Some(11), true),
            entry(13, "esbuild", Some(12), false),
            entry(14, "node", Some(10), true),
        ]);
        let inv = Inventory::build(&s);
        let service = inv.service_for(12).unwrap();
        assert_eq!(service.root_pid, 11);
        assert_eq!(service.pids, vec![11, 12, 13]);
        assert!(service.eligible);
        assert_eq!(inv.depth(&s, 13), 2);
        assert!(!inv.service_for(10).unwrap().eligible);
        assert_eq!(inv.service_for(14).unwrap().pids, vec![14]);
    }
    #[test]
    fn shared_launcher_and_cross_project_branches_are_excluded() {
        let s = snapshot(vec![
            entry(10, "npm", None, false),
            entry(11, "node", Some(10), true),
            entry(12, "node", Some(10), true),
        ]);
        let inv = Inventory::build(&s);
        assert!(!inv.service_for(11).unwrap().eligible);
        assert!(!inv.service_for(12).unwrap().eligible);
        let mut helper = entry(13, "esbuild", Some(11), false);
        helper.cwd = Some("/tmp/unrelated-project".into());
        let s = snapshot(vec![entry(11, "node", None, true), helper]);
        let inv = Inventory::build(&s);
        assert!(!inv.service_for(11).unwrap().eligible);
    }
    #[test]
    fn worktree_markers_stop_at_separate_git_files() {
        let base = std::env::temp_dir().join(format!("wir-worktrees-{}", std::process::id()));
        let a = base.join("a");
        let b = base.join("b");
        std::fs::create_dir_all(a.join("src")).unwrap();
        std::fs::create_dir_all(b.join("src")).unwrap();
        std::fs::write(a.join(".git"), "gitdir: /shared/repo/worktrees/a").unwrap();
        std::fs::write(b.join(".git"), "gitdir: /shared/repo/worktrees/b").unwrap();
        assert_ne!(
            project_path(a.join("src").to_str()),
            project_path(b.join("src").to_str())
        );
        assert_eq!(
            project_path(a.join("src").to_str()),
            Some(a.canonicalize().unwrap().to_string_lossy().into_owned())
        );
        std::fs::remove_dir_all(base).unwrap();
    }
    #[test]
    fn cycles_are_bounded_and_protected_listeners_appear_once() {
        let s = snapshot(vec![
            entry(10, "node", Some(11), true),
            entry(11, "npm", Some(10), false),
            entry(12, "redis-server", None, true),
        ]);
        let inv = Inventory::build(&s);
        assert!(inv.depth(&s, 10) < 3);
        assert_eq!(
            inv.services.iter().filter(|s| s.pids.contains(&12)).count(),
            1
        );
        assert!(!inv.service_for(12).unwrap().eligible);
    }
}
