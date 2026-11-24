//! Exact reviewed plans; folder grouping never grants permission to signal.
use crate::{
    inventory::{Inventory, Purpose},
    *,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StopPlan {
    pub targets: Vec<Entry>,
    pub service_ids: Vec<String>,
    pub exclusions: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub pid: u32,
    pub status: String,
    pub message: String,
}
impl StopPlan {
    pub fn services(
        snapshot: &Snapshot,
        inventory: &Inventory,
        ids: &[String],
    ) -> Result<Self, String> {
        if ids.is_empty() {
            return Err("Select at least one eligible service".into());
        }
        let mut targets = BTreeMap::new();
        let mut service_ids = BTreeSet::new();
        let mut exclusions = vec![];
        for id in ids {
            let service = inventory
                .services
                .iter()
                .find(|s| &s.id == id)
                .ok_or_else(|| format!("Service {id} is no longer present"))?;
            if !service.eligible {
                exclusions.push(format!(
                    "PID {}: {}",
                    service.root_pid,
                    service
                        .exclusion
                        .as_deref()
                        .unwrap_or("Unsafe service boundary")
                ));
                continue;
            }
            service_ids.insert(id.clone());
            for pid in &service.pids {
                let entry = snapshot
                    .processes
                    .iter()
                    .find(|p| p.pid() == *pid)
                    .ok_or("Incomplete service snapshot")?;
                targets.insert(*pid, entry.clone());
            }
        }
        if targets.is_empty() {
            return Err(format!(
                "No eligible processes selected. {}",
                exclusions.join("; ")
            ));
        }
        let mut targets: Vec<_> = targets.into_values().collect();
        targets.sort_by_key(|p| {
            let root = inventory
                .services
                .iter()
                .any(|s| service_ids.contains(&s.id) && s.root_pid == p.pid());
            (
                !root,
                std::cmp::Reverse(inventory.depth(snapshot, p.pid())),
                p.pid(),
            )
        });
        Ok(Self {
            targets,
            service_ids: service_ids.into_iter().collect(),
            exclusions,
        })
    }
    pub fn project(snapshot: &Snapshot, inventory: &Inventory, id: &str) -> Result<Self, String> {
        let project = inventory
            .projects
            .iter()
            .find(|p| p.id == id || p.path.as_deref() == Some(id))
            .ok_or("Project not found; use its exact listed path")?;
        let mut exclusions = vec![];
        let ids = inventory
            .services
            .iter()
            .filter(|s| s.project_id == project.id)
            .filter_map(|s| {
                let server = s.pids.iter().any(|id| {
                    inventory
                        .classification(*id)
                        .is_some_and(|c| c.purposes.contains(&Purpose::Server))
                });
                if s.eligible && server {
                    Some(s.id.clone())
                } else {
                    exclusions.push(format!(
                        "PID {}: {}",
                        s.root_pid,
                        s.exclusion
                            .as_deref()
                            .unwrap_or("Project bulk stop selects listening servers only")
                    ));
                    None
                }
            })
            .collect::<Vec<_>>();
        let mut plan = Self::services(snapshot, inventory, &ids)?;
        plan.exclusions.extend(exclusions);
        Ok(plan)
    }
}
fn preflight(plan: &StopPlan, snapshot: &Snapshot) -> Result<(), String> {
    if plan.targets.is_empty() || plan.service_ids.is_empty() {
        return Err("Empty stop plan; no signal sent".into());
    }
    let inventory = Inventory::build(snapshot);
    let fresh = StopPlan::services(snapshot, &inventory, &plan.service_ids)
        .map_err(|e| format!("Stop plan changed: {e}; no signal sent"))?;
    let expected: BTreeSet<_> = plan.targets.iter().map(|p| p.pid()).collect();
    let actual: BTreeSet<_> = fresh.targets.iter().map(|p| p.pid()).collect();
    if expected != actual || fresh.service_ids != plan.service_ids || !fresh.exclusions.is_empty() {
        return Err("Service membership changed. Review a new plan; no signal sent".into());
    }
    for target in &plan.targets {
        let observed = snapshot
            .processes
            .iter()
            .find(|p| p.pid() == target.pid())
            .ok_or("Reviewed process exited; no signal sent")?;
        if target.identity != observed.identity
            || target.cwd != observed.cwd
            || target.parent != observed.parent
        {
            return Err(format!(
                "PID {} changed identity, parent, or folder. Review again; no signal sent",
                target.pid()
            ));
        }
        let old_ports: BTreeSet<_> = target
            .listeners
            .iter()
            .map(|p| (&p.address, p.port))
            .collect();
        let new_ports: BTreeSet<_> = observed
            .listeners
            .iter()
            .map(|p| (&p.address, p.port))
            .collect();
        if old_ports != new_ports {
            return Err(format!(
                "PID {} changed listeners. Review again; no signal sent",
                target.pid()
            ));
        }
    }
    Ok(())
}
/// Preflight all identities before any signal, then revalidate each target immediately before signaling.
/// Unix inspection/signaling is not atomic; partial outcomes are reported without automatic escalation.
pub fn execute(plan: &StopPlan, force: bool) -> Result<Vec<Outcome>, String> {
    let snapshot = scan();
    preflight(plan, &snapshot)?;
    let s = system();
    let me = std::process::id();
    let mut protected: HashSet<u32> = ancestors(&s, Some(Pid::from_u32(me)))
        .iter()
        .map(|a| a.pid)
        .collect();
    protected.insert(me);
    for target in &plan.targets {
        let observed = s
            .process(Pid::from_u32(target.pid()))
            .ok_or("Reviewed process exited during preflight; no signal sent")?;
        validate(
            &target.identity,
            &identity(observed),
            &protected,
            current_uid(),
        )
        .map_err(|e| format!("PID {}: {e}; no signal sent", target.pid()))?;
    }
    let mut outcomes = vec![];
    for target in &plan.targets {
        let fresh = system();
        if fresh
            .process(Pid::from_u32(target.pid()))
            .is_none_or(|p| p.status() == sysinfo::ProcessStatus::Zombie)
        {
            outcomes.push(Outcome {
                pid: target.pid(),
                status: "exited".into(),
                message: "Exited after an earlier reviewed target stopped".into(),
            });
            continue;
        }
        outcomes.push(match stop(&target.identity, force) {
            Ok(result) => Outcome {
                pid: target.pid(),
                status: if result.exited {
                    "exited"
                } else {
                    "still-running"
                }
                .into(),
                message: result.message,
            },
            Err(message) => Outcome {
                pid: target.pid(),
                status: "refused".into(),
                message,
            },
        });
    }
    Ok(outcomes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::tests::{entry, snapshot};
    #[test]
    fn preview_exact_members_and_project_defaults_to_servers() {
        let mut watcher = entry(13, "node", None, false);
        watcher.identity.command.push("--watch".into());
        let s = snapshot(vec![
            entry(10, "npm", None, false),
            entry(11, "node", Some(10), true),
            entry(12, "redis-server", None, true),
            watcher,
        ]);
        let inv = Inventory::build(&s);
        let p = StopPlan::project(&s, &inv, "/tmp/wir-test-project").unwrap();
        assert_eq!(
            p.targets.iter().map(Entry::pid).collect::<Vec<_>>(),
            vec![10, 11]
        );
        assert_eq!(p.exclusions.len(), 2);
        assert!(preflight(&p, &s).is_ok());
    }
    #[test]
    fn identity_membership_parent_folder_and_listener_changes_reject_entire_plan() {
        let s = snapshot(vec![
            entry(10, "npm", None, false),
            entry(11, "node", Some(10), true),
        ]);
        let inv = Inventory::build(&s);
        let plan = StopPlan::project(&s, &inv, "/tmp/wir-test-project").unwrap();
        for mutation in 0..6 {
            let mut changed = s.clone();
            match mutation {
                0 => changed.processes[1].identity.started += 1,
                1 => changed.processes[1].cwd = Some("/tmp/other".into()),
                2 => changed.processes[1].parent = None,
                3 => changed
                    .processes
                    .push(entry(12, "esbuild", Some(11), false)),
                4 => changed.processes[1].listeners.clear(),
                _ => changed.processes.retain(|p| p.pid() != 11),
            }
            assert!(preflight(&plan, &changed).is_err(), "mutation {mutation}");
        }
    }
    #[test]
    fn tampered_plan_cannot_add_unreviewed_targets() {
        let s = snapshot(vec![
            entry(10, "node", None, true),
            entry(11, "node", None, true),
        ]);
        let inv = Inventory::build(&s);
        let mut plan =
            StopPlan::services(&s, &inv, &[inv.service_for(10).unwrap().id.clone()]).unwrap();
        plan.targets.push(s.processes[1].clone());
        assert!(preflight(&plan, &s).is_err());
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader},
        process::{Child, Command, Stdio},
        time::Duration,
    };
    struct Fixture {
        child: Child,
        helper: u32,
        helper_identity: Identity,
        folder: std::path::PathBuf,
    }
    impl Fixture {
        fn start(tag: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("wir-bulk-{tag}-{}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let code = "import socket,subprocess,sys,time\ns=socket.socket();s.bind(('127.0.0.1',0));s.listen()\np=subprocess.Popen([sys.executable,'-c','import time; time.sleep(120)'])\nprint(p.pid,flush=True)\ntime.sleep(120)";
            let mut child = Command::new("python3")
                .args(["-u", "-c", code])
                .current_dir(&folder)
                .stdout(Stdio::piped())
                .spawn()
                .expect("python3 disposable fixture");
            let mut line = String::new();
            BufReader::new(child.stdout.take().unwrap())
                .read_line(&mut line)
                .unwrap();
            let helper = line.trim().parse().unwrap();
            let helper_identity = identity(
                system()
                    .process(Pid::from_u32(helper))
                    .expect("fixture helper identity"),
            );
            Self {
                child,
                helper,
                helper_identity,
                folder,
            }
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
            let _ = stop(&self.helper_identity, true);
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }
    #[test]
    fn reviewed_live_service_stops_exact_tree_and_leaves_other_service_running() {
        let mut selected = Fixture::start("selected");
        let mut unrelated = Fixture::start("unrelated");
        let mut observed = None;
        for _ in 0..20 {
            let s = scan();
            if s.processes
                .iter()
                .any(|p| p.pid() == selected.child.id() && !p.listeners.is_empty())
                && s.processes.iter().any(|p| p.pid() == selected.helper)
            {
                observed = Some(s);
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let s = observed.expect("fixture listener discovered");
        let inv = Inventory::build(&s);
        let service = inv.service_for(selected.child.id()).unwrap();
        assert!(service.eligible);
        assert!(service.pids.contains(&selected.helper));
        let plan = StopPlan::services(&s, &inv, std::slice::from_ref(&service.id)).unwrap();
        assert_eq!(plan.targets.len(), 2);
        let outcomes = execute(&plan, false).unwrap();
        assert!(
            outcomes.iter().all(|o| o.status == "exited"),
            "{outcomes:?}"
        );
        selected.child.wait().unwrap();
        assert!(unrelated.child.try_wait().unwrap().is_none());
        assert!(system().process(Pid::from_u32(unrelated.helper)).is_some());
    }
}
