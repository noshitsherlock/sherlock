#[cfg(feature = "gui")]
mod gui;
mod terminal;
use noshitsherlock::bulk::{self, StopPlan};
use noshitsherlock::inventory::{Inventory, Purpose, Runtime};
use noshitsherlock::{Scope, scan, stop};
use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    time::Duration,
};
use terminal::{ColorMode, Terminal};

fn main() {
    let mut args = std::env::args().skip(1).collect();
    let mode = match terminal::color_options(&mut args) {
        Ok(mode) => mode,
        Err(error) => {
            let _ = write_stderr(&Terminal::stderr(ColorMode::Auto).error(&error));
            std::process::exit(1);
        }
    };
    if let Err(error) = run(args, mode) {
        let _ = write_stderr(&Terminal::stderr(mode).error(&error));
        std::process::exit(1);
    }
}
fn write_stdout(text: &str) -> Result<bool, String> {
    write_stream(&mut io::stdout().lock(), text)
}
fn write_stderr(text: &str) -> Result<bool, String> {
    write_stream(&mut io::stderr().lock(), text)
}
fn write_stream(stream: &mut impl Write, text: &str) -> Result<bool, String> {
    match stream
        .write_all(text.as_bytes())
        .and_then(|()| stream.flush())
    {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}
fn value(args: &[String], i: &mut usize) -> Result<String, String> {
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| format!("Missing value for {}", args[*i - 1]))
}
fn help_and_port(args: &[String]) -> Result<(bool, Option<u16>), String> {
    let command = terminal::listing_command(args.first().map_or("list", String::as_str));
    let is_help = |arg: &String| matches!(arg.as_str(), "--help" | "-h");
    let mut help = false;
    let mut port = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if command.is_some() && arg == "--port" {
            if port.is_some() {
                return Err("--port can only be specified once".into());
            }
            let raw = args.next().ok_or("Missing value for --port")?;
            port = Some(
                raw.parse::<u16>()
                    .ok()
                    .filter(|&number| number != 0 && raw.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or("--port must be a decimal TCP port in 1..=65535")?,
            );
        } else {
            help |= is_help(arg);
            if command.is_some() && terminal::takes_value(arg, command) {
                help |= args.next().is_some_and(is_help);
            }
        }
    }
    Ok((help, port))
}
fn run(mut args: Vec<String>, mode: ColorMode) -> Result<(), String> {
    let (help, port) = help_and_port(&args)?;
    if help {
        write_stdout(&Terminal::stdout(mode).help())?;
        return Ok(());
    }
    if args == ["--version"] {
        write_stdout(&format!("sherlock {}\n", env!("CARGO_PKG_VERSION")))?;
        return Ok(());
    }
    let command = if args.first().is_some_and(|s| !s.starts_with('-')) {
        args.remove(0)
    } else {
        "list".into()
    };
    if command == "gui" {
        if !args.is_empty() {
            return Err("gui takes no arguments".into());
        }
        #[cfg(feature = "gui")]
        return gui::run().map_err(|e| e.to_string());
        #[cfg(not(feature = "gui"))]
        return Err(
            "This CLI-only build excludes GUI; rebuild without --no-default-features".into(),
        );
    }
    if command == "stop-service" || command == "stop-project" {
        return bulk_action(&command, &args, mode);
    }
    if command == "show" || command == "stop" {
        return action(&command, &args, mode);
    }
    if command != "list" && command != "watch" {
        return Err(format!("Unknown command {command:?}; use --help"));
    }
    let mut scope = Scope::Development;
    let mut query = String::new();
    let mut project = None;
    let mut json = false;
    let mut interval = 3u64;
    let mut grouped = false;
    let mut tree = false;
    let mut runtimes = Vec::new();
    let mut purposes = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--group" => {
                if value(&args, &mut i)? != "project" {
                    return Err("--group supports project".into());
                }
                grouped = true;
            }
            "--tree" => {
                tree = true;
                grouped = true;
            }
            "--runtime" => {
                for key in value(&args, &mut i)?.split(',') {
                    runtimes.push(Runtime::parse(key)?);
                }
            }
            "--kind" | "--purpose" => {
                for key in value(&args, &mut i)?.split(',') {
                    purposes.push(Purpose::parse(key)?);
                }
            }
            "--all" => scope = Scope::All,
            "--listeners" => scope = Scope::Listeners,
            "--port" => i += 1, // Already parsed before handling help.
            "--json" => json = true,
            "--search" => query = value(&args, &mut i)?,
            "--project" => {
                let folder = PathBuf::from(value(&args, &mut i)?)
                    .canonicalize()
                    .map_err(|e| format!("Project folder: {e}"))?;
                if !folder.is_dir() {
                    return Err("Project must be a directory".into());
                }
                project = Some(folder);
            }
            "--interval" if command == "watch" => {
                interval = value(&args, &mut i)?
                    .parse()
                    .map_err(|_| "Interval must be an integer in 1..=3600")?;
                if !(1..=3600).contains(&interval) {
                    return Err("Interval must be in 1..=3600 seconds".into());
                }
            }
            other => return Err(format!("Unknown option {other:?}; use --help")),
        }
        i += 1;
    }
    if port.is_some() && scope == Scope::Development {
        scope = Scope::Listeners;
    }
    let mut previous_lines = 0;
    let mut previous_size = None;
    loop {
        let snapshot = scan();
        let inventory = Inventory::build(&snapshot);
        let entries: Vec<_> = snapshot
            .filtered(scope, &query, project.as_deref())
            .into_iter()
            .filter(|entry| port.is_none_or(|port| entry.listeners.iter().any(|l| l.port == port)))
            .filter(|entry| {
                inventory.classification(entry.pid()).is_some_and(|c| {
                    (runtimes.is_empty() || runtimes.contains(&c.runtime))
                        && (purposes.is_empty() || purposes.iter().any(|p| c.purposes.contains(p)))
                })
            })
            .collect();
        if json {
            let mut data = serde_json::json!({"scanned_at":snapshot.scanned_at,"processes":entries,"warnings":snapshot.warnings});
            if grouped {
                let visible: std::collections::BTreeSet<_> =
                    entries.iter().map(|e| e.pid()).collect();
                data["projects"] = serde_json::to_value(
                    inventory
                        .projects
                        .iter()
                        .filter(|p| p.pids.iter().any(|pid| visible.contains(pid)))
                        .collect::<Vec<_>>(),
                )
                .map_err(|e| e.to_string())?;
                data["services"] = serde_json::to_value(
                    inventory
                        .services
                        .iter()
                        .filter(|s| s.pids.iter().any(|pid| visible.contains(pid)))
                        .collect::<Vec<_>>(),
                )
                .map_err(|e| e.to_string())?;
                let context: std::collections::BTreeSet<_> = inventory
                    .services
                    .iter()
                    .filter(|s| s.pids.iter().any(|pid| visible.contains(pid)))
                    .flat_map(|s| s.pids.iter().copied())
                    .collect();
                data["classifications"] = serde_json::to_value(
                    inventory
                        .classifications
                        .iter()
                        .filter(|(pid, _)| visible.contains(pid) || (tree && context.contains(pid)))
                        .collect::<std::collections::BTreeMap<_, _>>(),
                )
                .map_err(|e| e.to_string())?;
                if tree {
                    data["tree_context"] = serde_json::to_value(
                        snapshot
                            .processes
                            .iter()
                            .filter(|p| context.contains(&p.pid()) && !visible.contains(&p.pid()))
                            .collect::<Vec<_>>(),
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            let text = serde_json::to_string(&data).map_err(|e| e.to_string())?;
            if !write_stdout(&format!("{text}\n"))? {
                return Ok(());
            }
        } else {
            let output = Terminal::stdout(mode);
            let live = command == "watch" && output.interactive;
            let frame = if grouped {
                output.grouped(
                    &snapshot,
                    &inventory,
                    &entries,
                    tree,
                    if live { Some(interval) } else { None },
                )
            } else {
                output.list(
                    &entries,
                    scope,
                    &query,
                    if command == "watch" {
                        Some(interval)
                    } else {
                        None
                    },
                    if live { &snapshot.warnings } else { &[] },
                )
            };
            let text = if live {
                let mut text = String::new();
                if previous_lines > 0 {
                    if previous_size == Some((output.width, output.height)) {
                        text.push_str(&format!("\x1b[{previous_lines}A\r"));
                    } else {
                        text.push_str("\x1b[2J\x1b[H");
                    } // Clear only after a resize, never on every tick.
                }
                for line in frame.text.lines() {
                    text.push_str("\x1b[2K\r");
                    text.push_str(line);
                    text.push('\n');
                }
                text.push_str("\x1b[0J");
                previous_lines = frame.lines;
                previous_size = Some((output.width, output.height));
                text
            } else {
                frame.text
            };
            if !write_stdout(&text)? {
                return Ok(());
            }
            if !live {
                for warning in &snapshot.warnings {
                    write_stderr(&Terminal::stderr(mode).warning(warning))?;
                }
            }
        }
        if command != "watch" {
            return Ok(());
        }
        std::thread::sleep(Duration::from_secs(interval));
    }
}
fn action(command: &str, args: &[String], mode: ColorMode) -> Result<(), String> {
    let pid = args
        .first()
        .ok_or("A PID is required")?
        .parse::<u32>()
        .map_err(|_| "PID must be a positive integer")?;
    if pid <= 1 {
        return Err("PID must be greater than 1".into());
    }
    let mut json = false;
    let mut yes = false;
    let mut force = false;
    let mut expected = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--yes" if command == "stop" => yes = true,
            "--force" if command == "stop" => force = true,
            "--expect-start" if command == "stop" => {
                expected = Some(
                    value(args, &mut i)?
                        .parse::<u64>()
                        .map_err(|_| "Expected start must be an epoch timestamp")?,
                )
            }
            other => return Err(format!("Unknown option {other:?} for {command}")),
        }
        i += 1;
    }
    let snapshot = scan();
    let entry = snapshot.processes.iter().find(|p| p.pid() == pid).ok_or(
        "PID not found among your processes; it may have exited or belong to another user",
    )?;
    if command == "show" {
        let text = if json {
            format!(
                "{}\n",
                serde_json::to_string_pretty(entry).map_err(|e| e.to_string())?
            )
        } else {
            Terminal::stdout(mode).show(entry)
        };
        write_stdout(&text)?;
        return Ok(());
    }
    if expected.is_some_and(|start| entry.identity.started != start) {
        return Err("Start time differs from the selected snapshot; no signal sent".into());
    }
    if !yes {
        if !io::stdin().is_terminal() {
            return Err(
                "Confirmation requires a terminal; use --yes only for a deliberately selected PID"
                    .into(),
            );
        }
        if !write_stderr(&Terminal::stderr(mode).prompt(entry, force))? {
            return Err("Could not display process confirmation; no signal sent".into());
        }
        let mut answer = String::new();
        io::stdin()
            .read_line(&mut answer)
            .map_err(|e| e.to_string())?;
        if answer.trim() != pid.to_string() {
            return Err("Cancelled; no signal sent".into());
        }
    }
    let result = stop(&entry.identity, force)?;
    let text = if json {
        format!(
            "{}\n",
            serde_json::to_string(&result).map_err(|e| e.to_string())?
        )
    } else {
        Terminal::stdout(mode).result(&result)
    };
    write_stdout(&text)?;
    Ok(())
}

fn bulk_action(command: &str, args: &[String], mode: ColorMode) -> Result<(), String> {
    let mut selected = Vec::new();
    let (mut dry_run, mut yes, mut force, mut json) = (false, false, false, false);
    for arg in args {
        match arg.as_str() {
            "--dry-run" => dry_run = true,
            "--yes" => yes = true,
            "--force" => force = true,
            "--json" => json = true,
            other if other.starts_with('-') => return Err(format!("Unknown option {other:?}")),
            _ => selected.push(arg.clone()),
        }
    }
    if selected.is_empty() {
        return Err("Select service root PID(s), or one project path".into());
    }
    let snapshot = scan();
    let inventory = Inventory::build(&snapshot);
    let plan = if command == "stop-project" {
        if selected.len() != 1 {
            return Err("stop-project takes one project path".into());
        }
        let path = PathBuf::from(&selected[0])
            .canonicalize()
            .map_err(|e| format!("Project folder: {e}"))?;
        StopPlan::project(&snapshot, &inventory, &path.to_string_lossy())?
    } else {
        let mut ids = Vec::new();
        for value in &selected {
            let pid = value
                .parse::<u32>()
                .map_err(|_| "Service root must be a PID")?;
            let service = inventory
                .services
                .iter()
                .find(|s| s.root_pid == pid)
                .ok_or_else(|| {
                    format!("No service rooted at PID {pid}; use list --group project --tree")
                })?;
            ids.push(service.id.clone());
        }
        StopPlan::services(&snapshot, &inventory, &ids)?
    };
    if dry_run {
        let text = if json {
            format!(
                "{}\n",
                serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())?
            )
        } else {
            Terminal::stdout(mode).bulk_preview(&plan, force)
        };
        write_stdout(&text)?;
        return Ok(());
    }
    // Keep JSON stdout machine-readable; the exact reviewed targets go to stderr.
    if !write_stderr(&Terminal::stderr(mode).bulk_preview(&plan, force))? {
        return Err("Could not display stop review; no signal sent".into());
    }
    if plan.targets.is_empty() {
        return Err("No eligible targets; no signal sent".into());
    }
    if !yes {
        if !io::stdin().is_terminal() {
            return Err("Bulk stop needs terminal confirmation; inspect --dry-run before deliberately using --yes".into());
        }
        write_stderr(&format!("Type STOP {} to confirm: ", plan.targets.len()))?;
        let mut answer = String::new();
        io::stdin()
            .read_line(&mut answer)
            .map_err(|e| e.to_string())?;
        if answer.trim() != format!("STOP {}", plan.targets.len()) {
            return Err("Cancelled; no signal sent".into());
        }
    }
    let outcomes = bulk::execute(&plan, force)?;
    let text = if json {
        format!(
            "{}\n",
            serde_json::to_string(&outcomes).map_err(|e| e.to_string())?
        )
    } else {
        Terminal::stdout(mode).bulk_result(&outcomes)
    };
    write_stdout(&text)?;
    if outcomes.iter().any(|o| {
        !matches!(
            o.status.as_str(),
            "exited" | "already-exited" | "already_exited"
        )
    }) {
        return Err("Some reviewed processes did not exit; inspect the per-process results".into());
    }
    Ok(())
}
