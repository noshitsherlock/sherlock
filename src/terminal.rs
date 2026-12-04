//! Human terminal presentation. Machine JSON never passes through this module.
use noshitsherlock::bulk::{Outcome, StopPlan};
use noshitsherlock::inventory::Inventory;
use noshitsherlock::{Entry, Scope, Snapshot, StopResult};
use owo_colors::Style;
use std::{
    collections::BTreeSet,
    io::{self, IsTerminal},
    path::Path,
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorMode {
    #[default]
    Auto,
    Always,
    Never,
}
impl ColorMode {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "auto" => Ok(Self::Auto),
            "always" => Ok(Self::Always),
            "never" => Ok(Self::Never),
            _ => Err("--color must be auto, always, or never".into()),
        }
    }
    fn enabled(self, tty: bool, no_color: bool, dumb: bool) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::Auto => tty && !no_color && !dumb,
        }
    }
}
pub fn listing_command(first: &str) -> Option<&str> {
    match first {
        "list" | "watch" => Some(first),
        flag if flag.starts_with('-') => Some("list"),
        _ => None,
    }
}

pub fn takes_value(arg: &str, listing: Option<&str>) -> bool {
    match arg {
        "--interval" => listing != Some("list"),
        "--expect-start" => listing.is_none(),
        "--search" | "--project" | "--port" | "--group" | "--runtime" | "--kind" | "--purpose" => {
            true
        }
        _ => false,
    }
}

/// Consume only presentation flags, preserving values such as `--search --color=never`.
pub fn color_options(args: &mut Vec<String>) -> Result<ColorMode, String> {
    let mut mode = ColorMode::Auto;
    let mut keep: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--color" {
            i += 1;
            mode = ColorMode::parse(args.get(i).ok_or("Missing value for --color")?)?;
        } else if let Some(value) = args[i].strip_prefix("--color=") {
            mode = ColorMode::parse(value)?;
        } else {
            let listing = listing_command(keep.first().unwrap_or(&args[i]));
            let takes_operand = takes_value(&args[i], listing);
            keep.push(args[i].clone());
            if takes_operand && i + 1 < args.len() {
                i += 1;
                keep.push(args[i].clone());
            }
        }
        i += 1;
    }
    *args = keep;
    Ok(mode)
}
#[derive(Clone, Copy)]
pub struct Terminal {
    pub width: usize,
    pub height: usize,
    pub interactive: bool,
    color: bool,
}
pub struct Frame {
    pub text: String,
    pub lines: usize,
}
impl Terminal {
    pub fn stdout(mode: ColorMode) -> Self {
        Self::stream(mode, false)
    }
    pub fn stderr(mode: ColorMode) -> Self {
        Self::stream(mode, true)
    }
    fn stream(mode: ColorMode, stderr: bool) -> Self {
        let tty = if stderr {
            io::stderr().is_terminal()
        } else {
            io::stdout().is_terminal()
        };
        let size = if stderr {
            terminal_size::terminal_size_of(io::stderr())
        } else {
            terminal_size::terminal_size_of(io::stdout())
        };
        let fallback = std::env::var("COLUMNS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .unwrap_or(80);
        let (width, height) = size
            .map(|(terminal_size::Width(w), terminal_size::Height(h))| {
                (usize::from(w), usize::from(h))
            })
            .unwrap_or((fallback, 24));
        let dumb = std::env::var("TERM").is_ok_and(|s| s == "dumb");
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty());
        Self {
            width: width.saturating_sub(1).clamp(8, 160),
            height: height.max(1),
            interactive: tty && !dumb,
            color: mode.enabled(tty, no_color, dumb),
        }
    }
    fn paint(&self, text: &str, style: Style) -> String {
        if self.color {
            style.style(text).to_string()
        } else {
            text.to_owned()
        }
    }
    fn push(&self, lines: &mut Vec<String>, text: &str, indent: usize, style: Style) {
        let indent = indent.min(self.width.saturating_sub(2));
        for line in wrap(&safe(text), self.width - indent) {
            lines.push(format!(
                "{}{}",
                " ".repeat(indent),
                self.paint(&line, style)
            ));
        }
    }
    fn rule(&self, lines: &mut Vec<String>) {
        self.push(
            lines,
            &"─".repeat(self.width.saturating_sub(4)),
            2,
            Style::new().dimmed(),
        );
    }
    fn title(&self, lines: &mut Vec<String>, title: &str) {
        self.push(lines, title, 2, Style::new().blue().bold());
    }
    fn finish(&self, lines: Vec<String>) -> Frame {
        Frame {
            lines: lines.len(),
            text: format!("{}\n", lines.join("\n")),
        }
    }
    pub fn list(
        &self,
        entries: &[&Entry],
        scope: Scope,
        query: &str,
        watch: Option<u64>,
        warnings: &[String],
    ) -> Frame {
        let mut lines = Vec::new();
        self.title(&mut lines, "NoShitSherlock");
        let scope = match scope {
            Scope::Development => "Development",
            Scope::Listeners => "TCP listeners",
            Scope::All => "All my processes",
        };
        self.push(
            &mut lines,
            &format!(
                "{scope} · {} {} · local snapshot",
                entries.len(),
                if entries.len() == 1 {
                    "process"
                } else {
                    "processes"
                }
            ),
            2,
            Style::new(),
        );
        if !query.is_empty() {
            self.push(&mut lines, &format!("Filter: {query}"), 2, Style::new());
        }
        lines.push(String::new());
        let wide = self.width >= 71;
        let pid_width = entries
            .iter()
            .map(|e| e.pid().to_string().len())
            .max()
            .unwrap_or(3)
            .max(3);
        let ports_width = (self.width / 4).clamp(12, 30);
        let age_width = 8;
        let name_width = self
            .width
            .saturating_sub(2 + pid_width + age_width + ports_width + 6);
        if wide && !entries.is_empty() {
            self.push(
                &mut lines,
                &format!(
                    "{}  {}  {}  {}",
                    pad("PROCESS / FOLDER", name_width, false),
                    pad("PID", pid_width, true),
                    pad("UPTIME", age_width, true),
                    pad("PORTS", ports_width, false)
                ),
                2,
                Style::new().dimmed(),
            );
            self.rule(&mut lines);
        }
        let mut footer = Vec::new();
        if let Some(interval) = watch {
            self.push(
                &mut footer,
                &format!(
                    "{} of {} shown · {interval}s refresh · Ctrl-C to leave",
                    entries.len(),
                    entries.len()
                ),
                2,
                Style::new().dimmed(),
            );
        }
        self.push(
            &mut footer,
            "Inspect: sherlock show PID",
            2,
            Style::new().dimmed(),
        );
        self.push(
            &mut footer,
            "Stop:    sherlock stop PID",
            2,
            Style::new().dimmed(),
        );
        let mut warning_lines = Vec::new();
        for warning in warnings {
            self.push(
                &mut warning_lines,
                &format!("Warning: {warning}"),
                2,
                Style::new().yellow(),
            );
        }
        let budget = if watch.is_some() && self.interactive {
            self.height
                .saturating_sub(2 + lines.len() + footer.len() + warning_lines.len())
        } else {
            usize::MAX
        };
        let mut used = 0;
        let mut shown = 0;
        for entry in entries {
            let mut row = Vec::new();
            let ports = ports(entry);
            let title = project_name(entry);
            if wide {
                row.push(format!(
                    "  {}  {}  {}  {}",
                    self.paint(&pad(&title, name_width, false), Style::new().bold()),
                    pad(&entry.pid().to_string(), pid_width, true),
                    pad(&age(entry.age_seconds), age_width, true),
                    self.paint(
                        &pad(&ports, ports_width, false),
                        if entry.listeners.is_empty() {
                            Style::new()
                        } else {
                            Style::new().green()
                        }
                    )
                ));
                let source = entry
                    .agent
                    .as_ref()
                    .map(|s| format!(" · {s} (inferred)"))
                    .unwrap_or_default();
                self.push(
                    &mut row,
                    &format!("{} · {}{source}", entry.name, display_folder(entry)),
                    4,
                    Style::new(),
                );
            } else {
                self.push(&mut row, &title, 2, Style::new().bold());
                self.push(
                    &mut row,
                    &format!(
                        "{} · PID {} · {}",
                        entry.name,
                        entry.pid(),
                        age(entry.age_seconds)
                    ),
                    2,
                    Style::new(),
                );
                self.push(
                    &mut row,
                    &format!("Ports: {ports}"),
                    2,
                    if entry.listeners.is_empty() {
                        Style::new()
                    } else {
                        Style::new().green()
                    },
                );
                self.push(&mut row, &display_folder(entry), 2, Style::new());
                if let Some(agent) = &entry.agent {
                    self.push(
                        &mut row,
                        &format!("Agent: {agent} (inferred)"),
                        2,
                        Style::new(),
                    );
                }
            }
            row.push(String::new());
            if used + row.len() > budget {
                break;
            }
            used += row.len();
            shown += 1;
            lines.extend(row);
        }
        if entries.is_empty() {
            self.push(&mut lines, "No matching processes.", 2, Style::new().bold());
            self.push(
                &mut lines,
                "Try another search, --listeners, or --all.",
                2,
                Style::new(),
            );
            lines.push(String::new());
        }
        if shown == 0 && !entries.is_empty() {
            self.push(&mut lines,"No records fit this viewport. Enlarge the terminal or use list/show for full details.",2,Style::new());
        }
        lines.extend(warning_lines);
        if let Some(interval) = watch {
            footer.clear();
            self.push(
                &mut footer,
                &format!(
                    "{shown} of {} shown · {interval}s refresh · Ctrl-C to leave",
                    entries.len()
                ),
                2,
                Style::new().dimmed(),
            );
            self.push(
                &mut footer,
                "Inspect: sherlock show PID",
                2,
                Style::new().dimmed(),
            );
            self.push(
                &mut footer,
                "Stop:    sherlock stop PID",
                2,
                Style::new().dimmed(),
            );
        }
        lines.extend(footer);
        if watch.is_some() && self.interactive {
            lines.truncate(self.height.saturating_sub(1).max(1));
        }
        self.finish(lines)
    }
    pub fn show(&self, entry: &Entry) -> String {
        let mut lines = Vec::new();
        self.title(&mut lines, &project_name(entry));
        self.push(
            &mut lines,
            &format!("{} · PID {}", entry.name, entry.pid()),
            2,
            Style::new(),
        );
        lines.push(String::new());
        self.rule(&mut lines);
        for (label, value) in [
            ("Folder", entry.folder().to_owned()),
            (
                "TCP",
                if entry.listeners.is_empty() {
                    "No TCP listener observed".into()
                } else {
                    entry.ports_display()
                },
            ),
            ("Uptime", age(entry.age_seconds)),
            (
                "Started",
                format!("{} (Unix seconds)", entry.identity.started),
            ),
            (
                "Memory",
                format!("{:.1} MiB", entry.memory_bytes as f64 / 1048576.0),
            ),
            (
                "Agent",
                entry
                    .agent
                    .as_ref()
                    .map(|s| format!("{s} (inferred)"))
                    .unwrap_or_else(|| "Unknown / no recognized agent in ancestry".into()),
            ),
        ] {
            self.field(&mut lines, label, &value);
        }
        lines.push(String::new());
        self.section(&mut lines, "Command", &entry.command_display());
        self.section(
            &mut lines,
            "Executable",
            entry.identity.executable.as_deref().unwrap_or("Unknown"),
        );
        self.push(&mut lines, "Parent chain", 2, Style::new().bold());
        if entry.ancestors.is_empty() {
            self.push(
                &mut lines,
                "Unknown / no surviving parent metadata",
                4,
                Style::new(),
            );
        }
        for ancestor in &entry.ancestors {
            self.push(
                &mut lines,
                &format!("{} (PID {})", ancestor.name, ancestor.pid),
                4,
                Style::new(),
            );
        }
        self.finish(lines).text
    }
    fn field(&self, lines: &mut Vec<String>, label: &str, value: &str) {
        if self.width >= 45 {
            let value_lines = wrap(&safe(value), self.width.saturating_sub(15));
            for (i, value) in value_lines.iter().enumerate() {
                lines.push(format!(
                    "  {}  {value}",
                    self.paint(
                        &pad(if i == 0 { label } else { "" }, 11, false),
                        Style::new().bold()
                    )
                ));
            }
        } else {
            self.push(lines, label, 2, Style::new().bold());
            self.push(lines, value, 4, Style::new());
        }
    }
    fn section(&self, lines: &mut Vec<String>, label: &str, value: &str) {
        self.push(lines, label, 2, Style::new().bold());
        self.push(lines, value, 4, Style::new());
        lines.push(String::new());
    }
    pub fn prompt(&self, entry: &Entry, force: bool) -> String {
        let mut lines = Vec::new();
        self.push(
            &mut lines,
            if force {
                "Force stop this process?"
            } else {
                "Stop this process?"
            },
            2,
            Style::new().red().bold(),
        );
        self.push(
            &mut lines,
            &format!("{} · PID {}", entry.name, entry.pid()),
            2,
            Style::new().bold(),
        );
        lines.push(String::new());
        self.field(&mut lines, "Folder", entry.folder());
        self.section(&mut lines, "Command", &entry.command_display());
        self.push(
            &mut lines,
            if force {
                "SIGKILL ends the process immediately; unsaved work may be lost."
            } else {
                "SIGTERM asks the process to exit. Force stop is never automatic."
            },
            2,
            Style::new(),
        );
        self.push(
            &mut lines,
            "This targets one process; children/supervisors may remain.",
            2,
            Style::new(),
        );
        lines.push(String::new());
        self.push(
            &mut lines,
            &format!(
                "Type PID {} to confirm, or press Enter to cancel:",
                entry.pid()
            ),
            2,
            Style::new().bold(),
        );
        format!("{}\n  > ", lines.join("\n"))
    }
    pub fn result(&self, result: &StopResult) -> String {
        let mut lines = Vec::new();
        self.push(
            &mut lines,
            if result.exited {
                "Process stopped"
            } else {
                "Signal sent; process still running"
            },
            2,
            if result.exited {
                Style::new().green().bold()
            } else {
                Style::new().yellow().bold()
            },
        );
        self.push(&mut lines, &result.message, 2, Style::new());
        self.finish(lines).text
    }
    pub fn error(&self, message: &str) -> String {
        let mut lines = Vec::new();
        self.push(&mut lines, "sherlock: error", 2, Style::new().red().bold());
        self.push(&mut lines, message, 2, Style::new());
        self.finish(lines).text
    }
    pub fn warning(&self, message: &str) -> String {
        let mut lines = Vec::new();
        self.push(
            &mut lines,
            &format!("Warning: {message}"),
            2,
            Style::new().yellow(),
        );
        self.finish(lines).text
    }
    pub fn grouped(
        &self,
        snapshot: &Snapshot,
        inventory: &Inventory,
        entries: &[&Entry],
        tree: bool,
        watch: Option<u64>,
    ) -> Frame {
        let mut lines = Vec::new();
        self.title(&mut lines, "NoShitSherlock");
        self.push(
            &mut lines,
            &format!("{} matching processes · grouped by project", entries.len()),
            2,
            Style::new().dimmed(),
        );
        let visible: BTreeSet<_> = entries.iter().map(|e| e.pid()).collect();
        let mut rendered = BTreeSet::new();
        for project in &inventory.projects {
            if !project.pids.iter().any(|pid| visible.contains(pid)) {
                continue;
            }
            lines.push(String::new());
            self.push(&mut lines, &project.name, 2, Style::new().blue().bold());
            if let Some(path) = &project.path {
                self.push(&mut lines, path, 2, Style::new().dimmed());
            }
            for service in inventory.services.iter().filter(|s| {
                s.project_id == project.id && s.pids.iter().any(|pid| visible.contains(pid))
            }) {
                let root = snapshot
                    .processes
                    .iter()
                    .find(|p| p.pid() == service.root_pid);
                let label = root.map(|p| p.name.as_str()).unwrap_or("service");
                self.push(
                    &mut lines,
                    &format!(
                        "{} · root {} · {} processes",
                        label,
                        service.root_pid,
                        service.pids.len()
                    ),
                    4,
                    Style::new().bold(),
                );
                if let Some(reason) = &service.exclusion {
                    self.push(
                        &mut lines,
                        &format!("Bulk stop excluded: {reason}"),
                        4,
                        Style::new().yellow(),
                    );
                }
                let mut members: Vec<_> = snapshot
                    .processes
                    .iter()
                    .filter(|p| {
                        service.pids.contains(&p.pid()) && (tree || visible.contains(&p.pid()))
                    })
                    .collect();
                members.sort_by_key(|p| {
                    let mut path = vec![p.pid()];
                    let mut parent = p.parent;
                    while let Some(pid) =
                        parent.filter(|pid| service.pids.contains(pid) && !path.contains(pid))
                    {
                        path.push(pid);
                        parent = snapshot
                            .processes
                            .iter()
                            .find(|p| p.pid() == pid)
                            .and_then(|p| p.parent);
                    }
                    path.reverse();
                    path
                });
                let base = members
                    .iter()
                    .map(|p| inventory.depth(snapshot, p.pid()))
                    .min()
                    .unwrap_or(0);
                for entry in members {
                    rendered.insert(entry.pid());
                    let depth = if tree {
                        inventory
                            .depth(snapshot, entry.pid())
                            .saturating_sub(base)
                            .min(12)
                    } else {
                        0
                    };
                    let class = inventory.classification(entry.pid());
                    let runtime = class.map(|c| c.runtime.label()).unwrap_or("Unknown");
                    let kinds = class
                        .map(|c| {
                            c.purposes
                                .iter()
                                .map(|p| p.label())
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default();
                    let context = if visible.contains(&entry.pid()) {
                        ""
                    } else {
                        " · context"
                    };
                    let branch = if tree { "↳ " } else { "" };
                    self.push(
                        &mut lines,
                        &format!(
                            "{branch}{}  {} · {runtime} · {kinds}{context}",
                            entry.pid(),
                            entry.name
                        ),
                        6 + depth * 2,
                        Style::new(),
                    );
                    let ports = entry.ports_display();
                    if !entry.listeners.is_empty() {
                        self.push(
                            &mut lines,
                            &format!("TCP {ports}"),
                            8 + depth * 2,
                            Style::new().green(),
                        );
                    }
                }
            }
            for entry in entries
                .iter()
                .filter(|p| project.pids.contains(&p.pid()) && !rendered.contains(&p.pid()))
            {
                self.push(
                    &mut lines,
                    &format!("{}  {} · unattached", entry.pid(), entry.name),
                    4,
                    Style::new(),
                );
            }
        }
        if entries.is_empty() {
            self.push(
                &mut lines,
                "No processes match these filters.",
                2,
                Style::new().dimmed(),
            );
        }
        for warning in &snapshot.warnings {
            self.push(
                &mut lines,
                &format!("Warning: {warning}"),
                2,
                Style::new().yellow(),
            );
        }
        if let Some(interval) = watch {
            let mut footer = Vec::new();
            self.push(
                &mut footer,
                &format!("{interval}s refresh · Ctrl-C to leave"),
                2,
                Style::new().dimmed(),
            );
            let budget = self.height.saturating_sub(footer.len() + 1);
            let hidden = lines.len().saturating_sub(budget);
            lines.truncate(budget);
            if hidden > 0 {
                self.push(
                    &mut footer,
                    &format!("{hidden} lines hidden"),
                    2,
                    Style::new().dimmed(),
                );
            }
            lines.extend(footer);
            lines.truncate(self.height);
        } else {
            lines.push(String::new());
            self.push(
                &mut lines,
                "Review: sherlock stop-service ROOT_PID --dry-run",
                2,
                Style::new().dimmed(),
            );
        }
        self.finish(lines)
    }
    pub fn bulk_preview(&self, plan: &StopPlan, force: bool) -> String {
        let mut lines = Vec::new();
        self.title(
            &mut lines,
            if force {
                "Review force stop · SIGKILL"
            } else {
                "Review stop · SIGTERM"
            },
        );
        self.push(
            &mut lines,
            &format!(
                "{} exact processes across {} services",
                plan.targets.len(),
                plan.service_ids.len()
            ),
            2,
            Style::new().bold(),
        );
        self.push(
            &mut lines,
            &format!("Services: {}", plan.service_ids.join(", ")),
            2,
            Style::new().dimmed(),
        );
        for entry in &plan.targets {
            lines.push(String::new());
            self.push(
                &mut lines,
                &format!(
                    "{}  {} · started {}",
                    entry.pid(),
                    entry.name,
                    entry.identity.started
                ),
                2,
                Style::new().bold(),
            );
            self.push(&mut lines, entry.folder(), 4, Style::new().dimmed());
            if !entry.listeners.is_empty() {
                self.push(
                    &mut lines,
                    &format!("TCP {}", entry.ports_display()),
                    4,
                    Style::new().green(),
                );
            }
            self.push(&mut lines, &entry.command_display(), 4, Style::new());
        }
        for reason in &plan.exclusions {
            self.push(
                &mut lines,
                &format!("Excluded: {reason}"),
                2,
                Style::new().yellow(),
            );
        }
        lines.push(String::new());
        self.push(
            &mut lines,
            "Membership and identities are rechecked before signaling. No automatic escalation.",
            2,
            Style::new().dimmed(),
        );
        self.finish(lines).text
    }
    pub fn bulk_result(&self, outcomes: &[Outcome]) -> String {
        let mut lines = Vec::new();
        self.title(&mut lines, "Stop results");
        for outcome in outcomes {
            self.push(
                &mut lines,
                &format!("{} · {} · {}", outcome.pid, outcome.status, outcome.message),
                2,
                Style::new(),
            );
        }
        self.finish(lines).text
    }
    pub fn help(&self) -> String {
        let mut lines = Vec::new();
        self.title(&mut lines, "NoShitSherlock");
        self.push(
            &mut lines,
            "See development processes, ports, and project folders.",
            2,
            Style::new(),
        );
        lines.push(String::new());
        for (label, items) in [
            (
                "Commands",
                vec![
                    "[list]     List likely development jobs (the default)",
                    "watch      Refresh a live process view",
                    "show PID   Inspect full process details",
                    "stop PID   Ask a selected process to exit",
                    "stop-service PID [...]  Review and stop selected services",
                    "stop-project PATH       Review and stop project servers",
                    "gui        Open the desktop window",
                ],
            ),
            (
                "List / watch filters",
                vec![
                    "--group project  Group projects and services",
                    "--tree           Include service process hierarchy",
                    "--runtime NAME   node,bun,deno,python,php,ruby,java,dotnet,go,rust,unknown",
                    "--kind NAME      server,agent,database,watcher,unknown",
                    "--listeners      All your TCP listeners",
                    "--port PORT      Exact TCP listener port (1..=65535), implies --listeners",
                    "--all            All your processes",
                    "--search TEXT    Search names, folders, ports or agents",
                    "--project PATH   Match a folder and its descendants",
                    "--json           Structured, unstyled JSON",
                    "--interval N     Watch refresh, 1..3600 seconds (default 3)",
                ],
            ),
            (
                "Stop options",
                vec![
                    "--dry-run              Preview bulk targets without signaling",
                    "--force                Send SIGKILL explicitly",
                    "--yes                  Skip the typed-PID confirmation",
                    "--expect-start EPOCH   Reject a changed start time",
                    "--json                 Structured stop result",
                ],
            ),
            (
                "Presentation",
                vec![
                    "--color auto|always|never   Default: auto",
                    "--help / -h                Show this help",
                    "--version                  Show the version",
                ],
            ),
        ] {
            self.push(&mut lines, label, 2, Style::new().bold());
            for item in items {
                self.push(&mut lines, item, 4, Style::new());
            }
            lines.push(String::new());
        }
        self.push(&mut lines, "Examples", 2, Style::new().bold());
        for example in [
            "sherlock --listeners",
            "sherlock list --port 3000 --json",
            "sherlock watch --port 3000",
            "sherlock watch --search family-calendar",
            "sherlock show 12345",
            "sherlock list --json",
        ] {
            self.push(&mut lines, example, 4, Style::new());
        }
        lines.push(String::new());
        self.push(&mut lines,"Local macOS/Linux utility. Agent source is inferred from surviving ancestry. Single stop affects one PID; bulk stop uses reviewed service membership. Never auto-escalates. Auto color honors NO_COLOR and TERM=dumb; pipes are plain by default. JSON is never styled.",2,Style::new());
        self.finish(lines).text
    }
}
pub fn safe(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') {
                ' '
            } else {
                c
            }
        })
        .collect()
}
fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let clusters: Vec<&str> = text.graphemes(true).collect();
    let mut result = Vec::new();
    let (mut start, mut at, mut columns) = (0, 0, 0);
    let mut word_break = None;
    while at < clusters.len() {
        let cluster_width = clusters[at].width();
        if columns + cluster_width > width {
            if at == start {
                // A terminal narrower than a single grapheme cannot display it intact.
                result.push("?".into());
                start += 1;
            } else {
                let end = word_break.filter(|end| *end > start).unwrap_or(at);
                result.push(clusters[start..end].concat());
                start = end;
            }
            at = start;
            columns = 0;
            word_break = None;
        } else {
            columns += cluster_width;
            at += 1;
            if clusters[at - 1].chars().all(char::is_whitespace) {
                word_break = Some(at);
            }
        }
    }
    if start < clusters.len() || result.is_empty() {
        result.push(clusters[start..].concat());
    }
    result
}

fn clip(text: &str, width: usize) -> String {
    let text = safe(text);
    if text.width() <= width {
        return text;
    }
    if width == 0 {
        return String::new();
    }
    let mut out = String::new();
    for g in text.graphemes(true) {
        if out.width() + g.width() + 1 > width {
            break;
        }
        out.push_str(g);
    }
    out.push('…');
    out
}
fn pad(text: &str, width: usize, right: bool) -> String {
    let text = clip(text, width);
    let padding = " ".repeat(width.saturating_sub(text.width()));
    if right {
        format!("{padding}{text}")
    } else {
        format!("{text}{padding}")
    }
}
fn ports(entry: &Entry) -> String {
    let ports: BTreeSet<_> = entry.listeners.iter().map(|p| p.port).collect();
    if ports.is_empty() {
        "-".into()
    } else {
        ports
            .into_iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}
fn project_name(entry: &Entry) -> String {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    safe(
        &entry
            .cwd
            .as_deref()
            .filter(|folder| home.as_deref() != Some(Path::new(folder)))
            .and_then(|s| Path::new(s).file_name())
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| entry.name.clone()),
    )
}
fn display_folder(entry: &Entry) -> String {
    if let (Some(folder), Some(home)) = (&entry.cwd, std::env::var_os("HOME"))
        && let Ok(relative) = Path::new(folder).strip_prefix(Path::new(&home))
    {
        return if relative.as_os_str().is_empty() {
            "~".into()
        } else {
            format!("~/{}", relative.display())
        };
    }
    entry.folder().to_owned()
}
fn age(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else if seconds < 86400 {
        format!("{}h {}m", seconds / 3600, (seconds % 3600) / 60)
    } else {
        format!("{}d {}h", seconds / 86400, (seconds % 86400) / 3600)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn facet_values_are_not_consumed_as_presentation_options() {
        for flag in ["--runtime", "--kind", "--purpose", "--group"] {
            let mut args = vec![
                "list".into(),
                flag.into(),
                "--color=never".into(),
                "--color".into(),
                "always".into(),
            ];
            assert_eq!(color_options(&mut args).unwrap(), ColorMode::Always);
            assert_eq!(args, vec!["list", flag, "--color=never"]);
        }
    }
    #[test]
    fn tree_shows_filtered_helpers_as_context_and_preserves_parent_order() {
        let entry = |pid, parent, name: &str, port: Option<u16>| Entry {
            identity: noshitsherlock::Identity {
                pid,
                started: 100,
                executable: Some("/usr/bin/node".into()),
                command: vec!["node".into(), name.into()],
                uid: Some(501),
            },
            name: name.into(),
            cwd: Some("/tmp/wir-render-fixture".into()),
            parent,
            ancestors: vec![],
            agent: None,
            listeners: port
                .map(|port| {
                    vec![noshitsherlock::ports::Listener {
                        address: "127.0.0.1".into(),
                        port,
                    }]
                })
                .unwrap_or_default(),
            development: true,
            memory_bytes: 0,
            age_seconds: 0,
        };
        let snapshot = Snapshot {
            processes: vec![
                entry(10, None, "server", Some(4100)),
                entry(11, Some(10), "helper", None),
            ],
            warnings: vec![],
            scanned_at: 0,
        };
        let inventory = Inventory::build(&snapshot);
        let terminal = Terminal {
            width: 100,
            height: 24,
            interactive: false,
            color: false,
        };
        let visible = vec![&snapshot.processes[0]];
        let tree = terminal
            .grouped(&snapshot, &inventory, &visible, true, None)
            .text;
        assert!(tree.contains("helper"));
        assert!(tree.contains("context"));
        assert!(tree.find("server").unwrap() < tree.find("helper").unwrap());
        assert!(
            !terminal
                .grouped(&snapshot, &inventory, &visible, false, None)
                .text
                .contains("helper")
        );
    }
    #[test]
    fn grouped_empty_state_fits_a_narrow_terminal() {
        let terminal = Terminal {
            width: 32,
            height: 12,
            interactive: true,
            color: false,
        };
        let snapshot = Snapshot {
            processes: vec![],
            warnings: vec![],
            scanned_at: 0,
        };
        let inventory = Inventory::build(&snapshot);
        let frame = terminal.grouped(&snapshot, &inventory, &[], true, Some(3));
        assert!(frame.text.lines().all(|line| line.width() <= 32));
        assert!(frame.text.contains("No processes match"));
        assert!(!frame.text.contains('\x1b'));
        assert!(frame.lines <= 12);
    }
    #[test]
    fn grapheme_width_and_control_safety() {
        let text = "界面 e\u{301} 👩‍💻 café";
        let lines = wrap(text, 8);
        assert!(lines.iter().all(|s| s.width() <= 8));
        assert_eq!(lines.concat(), text);
        assert!(lines.iter().any(|s| s.contains("👩‍💻")));
        assert!(!safe("bad\x1b[31m\r\nname").contains('\x1b'));
        assert!(!safe("a\u{202e}b").contains('\u{202e}'));
        assert!(clip("界面👩‍💻café", 6).width() <= 6);
        assert_eq!(pad("界", 4, true), "  界");
    }
    #[test]
    fn wrapping_preserves_tokens_and_whitespace() {
        let text = "No matching processes. Try --all.  Sources (inferred) 👩‍💻";
        let lines = wrap(text, 26);
        assert_eq!(lines.concat(), text);
        assert!(lines.iter().all(|line| line.width() <= 26));
        assert!(lines.iter().any(|line| line.contains("--all.")));
        assert!(lines.iter().any(|line| line.contains("(inferred)")));
        let long = "界面界面界面界面界面界面";
        assert_eq!(wrap(long, 9).concat(), long);
        assert!(wrap(long, 9).iter().all(|line| line.width() <= 9));
    }
    #[test]
    fn color_policy_is_explicit() {
        assert!(ColorMode::Auto.enabled(true, false, false));
        assert!(!ColorMode::Auto.enabled(false, false, false));
        assert!(!ColorMode::Auto.enabled(true, true, false));
        assert!(!ColorMode::Auto.enabled(true, false, true));
        assert!(ColorMode::Always.enabled(false, true, true));
        assert!(!ColorMode::Never.enabled(true, false, false));
    }
    #[test]
    fn color_flag_does_not_consume_filter_values() {
        let mut args = vec![
            "list".into(),
            "--search".into(),
            "--color=never".into(),
            "--color".into(),
            "always".into(),
        ];
        assert_eq!(color_options(&mut args).unwrap(), ColorMode::Always);
        assert_eq!(args, ["list", "--search", "--color=never"]);
    }
}
