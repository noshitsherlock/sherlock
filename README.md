# NoShitSherlock

App: **NoShitSherlock**. CLI: **`sherlock`**. Project folder: `products/noshitsherlock/`. Formerly WhatIsRunning; historical QA records retain their original artifact names.

A free, local Rust CLI and desktop app for seeing what development processes are running, where they came from, which TCP ports they hold, and stopping selected services or individual processes.

## Run the built version

From this directory:

```sh
./target/release/sherlock          # likely development processes
./target/release/sherlock gui     # desktop window
open dist/NoShitSherlock.app            # macOS app bundle
```

The CLI binary and app bundle are local build outputs, not globally installed. No account, license, background service or local HTTP server. The app operates on your own processes.

## Terminal

```sh
./target/release/sherlock list --listeners
./target/release/sherlock list --port 3000
./target/release/sherlock list --port 3000 --json
./target/release/sherlock watch --port 3000
./target/release/sherlock list --all --search family-calendar
./target/release/sherlock list --project /path/to/project --json
./target/release/sherlock watch --interval 3
./target/release/sherlock show 12345
./target/release/sherlock stop 12345
./target/release/sherlock stop 12345 --force
```

Replace the example PID with the process you intend to stop. `stop` displays its folder/command and asks you to type its PID. `--force` sends SIGKILL; ordinary stop sends SIGTERM and never escalates automatically.

Scripts can use `stop PID --yes --expect-start EPOCH --json`, taking `EPOCH` from the selected record's `identity.started`. The tool still refreshes and compares identity before signaling. List JSON contains `scanned_at`, `processes`, and `warnings`; watch emits one JSON document per refresh with `--json`. Exit status is 0 for completed commands and 1 for errors/refusal/cancellation. A successful signal may leave the process running: inspect `exited` and `message` in the stop result.

`--project` filters that directory and its descendants using path boundaries. Project grouping separately detects the nearest `.git` marker (file or directory), keeping worktrees separate; otherwise it uses the exact working folder. Home/root and missing folders remain unassigned.

`list` and `watch` accept one `--port PORT` value from 1 through 65535. It matches processes with an observed TCP listener on that exact port, including custom executables. It implies `--listeners` unless you set an explicit scope. `--all` still requires the exact listener. Search, project, runtime and purpose filters also have to match. `--tree` can show related helpers as context, and JSON keeps those helpers outside the primary `processes` array.

## Projects, hierarchy and reviewed stopping (0.2)

The desktop opens in Projects. Expand a project and a service to inspect its launcher and helpers; Processes keeps the flat inspector. Runtime and purpose filters work together: Node.js + Listening servers, for example. Unknown/custom remains a filter option. A TCP socket proves listening, not HTTP health. Agent ancestry remains visible without classifying every agent-started server as an agent.

Select service checkboxes, or a project’s visible servers, then choose **Review stop**. Review lists every PID, folder, command and port before confirmation; Cancel sends nothing. Agents, databases and ambiguous shared launchers cannot be bulk-selected. Isolated watchers can be selected explicitly. Project selection chooses only currently visible eligible servers; CLI stop-project selects all eligible servers in that detected project.

```sh
./target/release/sherlock list --group project --tree
./target/release/sherlock list --group project --tree --runtime node,bun --kind server
./target/release/sherlock list --listeners --runtime unknown
./target/release/sherlock stop-service 12345 12346 --dry-run
./target/release/sherlock stop-project /path/to/worktree --dry-run
./target/release/sherlock stop-service 12345 12346
```

Use real root PIDs from grouped output. Interactive bulk stopping prints the plan and requires its confirmation phrase. `--yes` executes the newly displayed plan without a prompt; `--dry-run` never signals. `--force` is explicit SIGKILL. Runtime values: node, bun, deno, python, php, ruby, java, dotnet, go, rust, unknown. Purpose values (`--kind` or `--purpose`): server, agent, database, watcher, unknown. Repeated/comma-separated values are OR within a filter; runtime and purpose combine with AND. `--tree` includes related helpers as context even when they do not match the facet filters.

Before any bulk signal, the tool rescans all reviewed service memberships, identities, parents, folders and listening sockets. A changed plan is refused and needs a fresh review. It then rechecks each identity immediately before signaling. Launchers stop first, followed by reviewed descendants; results report each PID separately, including refusals and processes still running. Unix inspection and signaling remain separate operations, so stopping is neither atomic nor reversible. New descendants after preflight cannot be atomically fenced.

Default list JSON stays compatible. Grouped JSON adds projects, services, classifications and tree context. Bulk JSON contains the exact plan/outcomes; review text stays on stderr during JSON execution. See [v0.2 QA](docs/qa-v0.2.md) for current verification.

## Terminal presentation

Human output uses `owo-colors` (the Rust counterpart to JavaScript's Chalk), with aligned process/PID/uptime/port columns and a folder line underneath. Narrow terminals switch to stacked records. Unicode display widths and grapheme boundaries preserve CJK text, accents and emoji. Full `show` details wrap; list column truncation is marked with an ellipsis. Essential process/folder text keeps your terminal's normal foreground.

```sh
./target/release/sherlock list --color auto
./target/release/sherlock --listeners --color always
./target/release/sherlock show 12345 --color never
NO_COLOR=1 ./target/release/sherlock
./target/release/sherlock --json > processes.json
```

`--color auto` is the default: color on a terminal, plain text in pipes/files, with nonempty `NO_COLOR` and `TERM=dumb` respected. Explicit `always`/`never` overrides automatic color detection. JSON is never styled, including when color is forced. `COLUMNS` supplies a fallback width when terminal dimensions are unavailable. Columns abbreviate listener ports; `show PID` includes full listening addresses and complete process metadata.

Interactive `watch` fits the visible terminal height and reports how many records are shown. Use search or static `list`/`show` for the full inventory. It rewrites its own lines in a single output update, keeps the cursor visible and leaves scrollback available. A full redraw happens only after resizing. `NO_COLOR` disables color but permits interactive cursor movement; `TERM=dumb`, pipes and JSON receive sequential snapshots without cursor controls. Ctrl-C exits normally. Help, details, confirmation, success/warning/error and empty states use the same visual hierarchy. Stop still requires the exact typed PID unless `--yes` is supplied.

## Desktop

A slim toolbar keeps search, Live and refresh close at hand. On wider windows, use the sidebar to switch between Development, Listening and All processes; compact windows keep the same views inline. Listening processes appear first, followed by useful working folders. Search names, folders, ports, PIDs, commands and inferred agents.

The GUI opens in **Projects** and remembers your view, runtime and purpose locally between launches. **Reset filters** restores Development, all runtimes and all purposes for this session and future launches. It keeps your search and port. **Reset search and filters** also clears the search. Search, port, process and service selections, and stop confirmations are temporary. The CLI ignores these preferences.

Enter a whole number from 1 through 65535 in **Port** to find processes with an observed TCP listener on that exact port. The socket owner must also satisfy the current view, text search (including folders), runtime and purpose filters. In **Projects**, expand the matching service to see which child owns the listener and inspect its launcher and helpers. **Processes** lists the matching owners. The filter stays active during refresh. Use **Clear port** to remove it while keeping the other filters.

Rows distinguish project/folder, process/PID, uptime and observed ports. Select a row for a persistent inspector: Stop and Force stop stay visible above scrolling details, while full addresses, agent source and complete command remain available. Long commands start as a clearly abbreviated preview; Show full command reveals the rest. Copy requests always use the complete value and acknowledge with a check mark. Executable, parent chain and start time sit under Executable and ancestry.

Cmd/Ctrl-F focuses search. Escape clears focused search. Up/Down select process rows and keep keyboard selection visible; Cmd/Ctrl-R refreshes. Live refresh is every three seconds and can be paused. Scanning/stopping run on workers. Stop and Force stop open separate modal confirmations; Cancel, Escape or a backdrop click dismisses them, and underlying rows are blocked. Single-process Stop targets one PID. Service stops use only the exact reviewed identities and never escalate automatically.

The supported window sizes are 1120×740 and a compact minimum 820×520 in both light/dark appearances. The style follows the system at launch. Native screenshots and egui pointer/keyboard event tests are recorded in the QA documents; these event tests do not imply that OS-level Accessibility automation was available.

## Build

Install a current stable Rust toolchain from https://rustup.rs. On this machine the toolchain was installed to `~/.cargo/bin` without modifying shell startup files. If necessary, for this terminal session:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --locked --release
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

macOS needs Apple's command-line developer tools and `/usr/sbin/lsof`. To produce a double-clickable local app:

```sh
./scripts/bundle-macos.sh
open dist/NoShitSherlock.app
```

The `.app` is for local use; it is not signed/notarized for distribution. The bundle contains its own CLI binary at `dist/NoShitSherlock.app/Contents/MacOS/sherlock`. No installation into Applications or PATH is performed.

Linux uses procfs for TCP sockets and sysinfo for process metadata. Desktop builds require a working X11/Wayland environment and development packages for the graphics stack; see [eframe's Linux requirements](https://github.com/emilk/egui/tree/0.33.3/crates/eframe). A CLI-only build avoids GUI dependencies:

```sh
cargo build --locked --release --no-default-features
./target/release/sherlock list --listeners
```

Integration tests require `python3`; the application itself does not. No Windows support in this version.

## Coverage and limits

- Development mode recognizes a finite list of runtime/tool executable names. It includes many workers/watchers/agent jobs without ports. Custom binaries with observed TCP listeners also appear in Development, classified as unknown/custom unless runtime evidence exists.
- Agent source is inferred from recognized names in the current parent chain. It does not establish historical ownership once parents exit, or map jobs to specific conversations.
- TCP listeners include IPv4/IPv6. UDP, remote hosts and container-internal processes are outside this version. Docker proxy listeners may appear without container/project metadata.
- Permissions can hide command/folder/socket data. Missing values remain unknown. No sudo or privileged helper is used. Do not run the tool as root; root-owned targets are refused.
- Single-process stop affects one PID. Service stops include only established launcher/helper descendants. Shared supervisors, cross-project branches, agents and databases are excluded from bulk stopping; use their own shutdown controls. Service-manager integration remains deferred.
- Identity is rechecked using PID, start time, executable, command and owner. Unix inspection and signaling are separate operations, so this reduces rather than eliminates PID reuse races.
- Commands and folders may contain sensitive data; JSON/copy output includes the available full values. There is no telemetry or app-level logging of snapshots.
- Verified on this macOS Apple silicon machine. Linux backend is implemented and address parsing is tested; Linux runtime and other Mac versions have not been exercised.

See [requirements](docs/requirements.md), [architecture decision](docs/adr-001.md), and [independent QA](docs/qa-report.md) for scope and evidence. In particular, native window rendering was checked, while OS-level automated mouse/keyboard testing was unavailable without Accessibility permission.

## Interface design

The desktop follows the system appearance at launch, with a local platform font, restrained slate/blue palette, folder-first process rows, visible stop controls and an original process/socket app icon. The visual pass used the requested Emil Kowalski and Impeccable skills; [DESIGN.md](DESIGN.md) records the decisions. Desktop and compact light/dark captures are documented in the QA report. Native GUI input automation remains a stated verification gap.

The second GUI pass resolves the earlier centered-title issue. Native light/dark desktop/compact captures and event-driven GUI tests are documented in [qa-gui-lift.md](docs/qa-gui-lift.md).


The 0.2.1 GUI refinement adds aligned service summaries, compact project paths, content-sized port badges, a separate selection review bar and quieter inspector actions. Stable widget identities preserve keyboard focus during live updates; filter popups and result dialogs keep their navigation keys. See [GUI refinement QA](docs/qa-gui-refine.md).

### GUI filter regression harness

Run from the checkout with locked dependencies available offline. Each run needs a fresh, absolute report directory.

```sh
mkdir -p target
export SHERLOCK_VERIFICATION_REPORT_DIR="$(mktemp -d "$PWD/target/filter.XXXXXX")"
cargo test --locked --offline --bin sherlock gui::tests::native_filter_verification -- --ignored --exact --nocapture --test-threads=1
```

The ignored test drives egui widgets at 1440 × 960 and 900 × 760 with a controlled inventory. It drops and reconstructs the App and egui Context in one process using isolated preferences. The directory receives `native-filter-verification.json` with input traces, primary matches and painted labels with geometry. Physical window rendering and the separate baseline comparison require independent verification.
