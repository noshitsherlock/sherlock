# Independent QA report: WhatIsRunning local MVP

- Date: 2026-11-23.
- Reviewer: separate QA agent; implementation was not edited by this reviewer.
- Commit / pull request: unavailable; this workspace is not a Git repository. No CI result is claimed.
- Reviewed artifact: local debug executable built by the coordinator, with macOS ARM64 runtime checks. The coordinator confirmed core behavior stayed unchanged after these tests. Final GUI refinements were checked independently in a combined dark desktop / compact light screenshot round.

## The plan behind the report

Review discovery/signaling/CLI/GUI against R1–R8, then exercise real disposable processes. Fixtures run in temporary folders, including a folder containing a space and a Greek character. Only QA-created fixtures and the QA-created GUI instance were terminated. No existing user process was stopped. Paperclip was not started.

Commands executed:

```sh
/opt/homebrew/bin/python3 /tmp/whatisrunning-independent-qa.py
/opt/homebrew/bin/python3 /tmp/whatisrunning-gui-qa.py
/usr/bin/swift /tmp/whatisrunning-accessibility-status.swift
```

The independent fixture script drives `target/debug/whatisrunning list/show/stop/watch` via subprocesses. Its 24 assertions and observations were saved to `/tmp/whatisrunning-independent-qa-results.json`; the script and raw evidence remain local temporary artifacts. A separate `/bin/sleep` fixture supplied assertion 25 for an unrecognized non-listening job. All fixtures were cleaned up. These temporary scripts are test evidence, not shipped application dependencies.

## CI on the reviewed artifact

Not applicable to this local workspace: no repository, remote workflow, commit or PR. The coordinator owns Cargo test/format/lint/build evidence. This report does not infer CI status from local checks.

## Acceptance condition coverage

| Requirement | Independent test / observation | Asserts it? | Result |
|---|---|---|---|
| R1: free local CLI and GUI | Commands execute without account/license/backend; GUI remains alive and has an on-screen native window | Yes for local launch | Pass on macOS; no licensing/network audit of all dependencies |
| R2: servers with correct PID/port/cwd | Python HTTP servers bound to IPv4 and IPv6 loopback in distinct folders; JSON PID/port/cwd checked | Yes | Pass |
| R3: non-listening jobs and escape hatch | Python sleeper appears in development mode without listeners; `/bin/sleep` appears under `--all` and is excluded from heuristic mode | Yes | Pass |
| R4: search and inspect | Search by unique fixture folder; show command/start/ancestry; exact project filter. GUI screenshot confirms search/filter/list/details controls | CLI yes; GUI rendering only | CLI pass; GUI search input/click behavior unverified |
| R5: deliberate stop | Non-TTY refusal; real pseudo-terminal prompt, wrong answer cancels, correct PID stops. SIGTERM and explicit SIGKILL fixtures tested; control survives | CLI yes; GUI confirmation source reviewed only | CLI pass; GUI click-through stopping unverified |
| R6: guarded identity / ownership | Stale expected start, absent PID and ancestor PID rejected at runtime. Fresh full identity and owner/self/root checks reviewed in shared core | Runtime subset plus source review | Tested subset passes; no privileged other-user/root or real PID-reuse experiment |
| R7: refresh and responsiveness | Watch observes a fixture starting/exiting. GUI screenshot shows populated list; source uses worker threads and repaint messages | Watch yes; GUI refresh behavior source reviewed | CLI pass; no interactive GUI refresh assertion |
| R8: portability and limits stated | Mac lsof exercised; Linux procfs backend inspected | Mac yes; Linux no | macOS verified; Linux runtime unverified |

Coverage is intentionally described per interface rather than assigning an overall percentage that would hide untested GUI interaction.

## Runtime observations

All 24 assertions in the main fixture script passed:

- JSON list succeeds; both HTTP server PIDs, folders and ports match. One server is IPv6; folder handling includes Unicode and spaces.
- A non-listening Python process is present. `show` exposes command, start and surviving ancestry. Project filtering excludes the sibling folder.
- Missing terminal confirmation refuses a stop. An incorrect expected start refuses a stop. An absent PID returns an error. A disposable process asking its CLI child to stop that ancestor is refused.
- SIGTERM ends the selected server, while the control server stays alive.
- A fixture ignoring SIGTERM remains alive after graceful stop; response reports `exited: false`. Explicit `--force` sends SIGKILL and the fixture exits.
- A real PTY shows the exact-PID confirmation prompt. Wrong confirmation leaves the target alive; correct confirmation stops it.
- JSON watch includes a new job and removes it after exit. The control survives every test.

Additional assertion 25 passed: a same-user `/bin/sleep` process is reachable with `--all` even though the default classifier excludes it.

Initial QA harness corrections were not product defects: macOS exposes the canonical `/private/...` temporary path, so the expected fixture folder was resolved before comparison. An attempted renamed copy of an Apple system executable was killed by the OS; the intended unrecognized-job check was instead performed against an ordinary `/bin/sleep` fixture. Both failed fixture attempts were cleaned up.

## Native GUI smoke evidence

A QA-owned `whatisrunning gui` process stayed alive after launch. Read-only CoreGraphics enumeration found its on-screen, layer-zero window titled `WhatIsRunning` with bounds 1120×772. A targeted screenshot of that window succeeded and was visually inspected: process rows, view filters, search field, refresh/live controls, selected-process details and status text rendered.

The screenshot remains `/tmp/whatisrunning-gui-qa.png` and contains real local process metadata; it is not copied into shared product documents. The QA-owned GUI process was then closed.

`AXIsProcessTrusted()` returned `false`. Native GUI click/input automation was therefore not performed, and no new permission was requested. The visible stop confirmation was inspected in source, including the coordinator's switch to `egui::Modal`; GUI search/stop interactions are not claimed as runtime passes. The reviewer also launched the release bundle launcher, observed its visible 1120×772 window and captured `/tmp/whatisrunning-release-gui-qa.png`. This initially exposed D1: only the first line of each process row rendered after whole-label truncation. After correction and the premium UI pass, one combined round covered the release dark desktop window (1120×740 content, 1120×772 including chrome) and debug compact light window (820×520 content, 820×552 including chrome). D1 is resolved: all three row lines are present in both. Toolbar, search, details and top-positioned Stop/Force controls render without overlap at both sizes. Minor title alignment finding D2 was reported in the single correction batch. A final confirmation round found that the added text alignment setting did not change the title widget's centered position; this remains a non-blocking polish limitation. The home-folder fallback did improve, showing process names rather than treating the home folder name as a project. Every QA-owned GUI process was closed.

## Defects found

No material implementation defect was found in the tested core/CLI behavior. Final bundle GUI smoke found D1 below; this is an affected-area regression, not a reopened broad audit.

| id | Observation | Severity | Status |
|---|---|---|---|
| D1 | Whole-label truncation hid project folder/listener lines in list rows | Medium | Resolved; three-line row content visually confirmed in release dark and compact light screenshots |
| D2 | Row project titles are centered inside allocated width while folder/process lines are left aligned | Minor polish | Still observable after the one correction/confirmation round; documented as non-blocking, not falsely marked resolved |
| L1 | The default runtime-name heuristic does not identify every custom Go/Rust executable or arbitrary development job | Limitation | Documented; TCP listeners / all-process modes provide access |
| L2 | GUI input/stop interactions lack an automated native interaction test in this session | Verification gap | Explicitly carried to handoff |
| L3 | Linux code was reviewed but not executed on Linux | Verification gap | Explicitly carried to handoff |


## Premium UI verification

The user additionally requested a premium visual treatment with Emil and Impeccable. This review uses their readable hierarchy, predictable controls, immediate repeated navigation and bounded verification criteria; it is not a separate full Impeccable critique workflow.

Combined round command:

```sh
/opt/homebrew/bin/python3 /tmp/whatisrunning-polished-qa.py
/opt/homebrew/bin/python3 /tmp/whatisrunning-release-gui-qa.py
```

Debug-only viewport/theme variables were used for the compact case: `WIR_UI_TEST_SIZE=820x520`, `WIR_UI_TEST_THEME=light`. Default release appearance was captured from the real native window. Native screenshots are `/tmp/whatisrunning-release-gui-qa.png` (release dark desktop) and `/tmp/whatisrunning-polished-compact-light.png` (debug compact light). Both show populated three-line rows and accessible-in-view stop/force actions. The header, search, view counts, list and inspector do not overlap. Long command content wraps inside a scrollable inspector. Native input automation remains unavailable, as documented above.

| Before | After / requested correction | Why |
|---|---|---|
| Whole multiline label truncated to a single row line | Three independently truncated labels; visually confirmed | Restores folder and port information at a glance |
| Project title centered above left-aligned folder/process text | `.halign(Align::Min)` was added, but the final native screenshot still shows the allocated title widget centered | A text alignment setting alone did not resolve the widget placement; retain D2 as a minor known limitation |
| Home-folder processes displayed the home-folder name as project title | Process name is used for this fallback; visually confirmed in final release | Avoids implying that all home-folder jobs belong to a named project |

### Final confirmation and bounded verification

After one correction batch, the same desktop-dark and compact-light native captures were repeated once. No additional visual rounds were started. Both views retained complete three-line rows, clear controls and non-overlapping layout. The home-folder title fallback is confirmed corrected. D2 remains observable and was reported accurately instead of being marked resolved from source changes alone. Every QA-owned app process was closed, and no existing user process was terminated.

Independently read final release executable SHA-256 (`dist/WhatIsRunning.app/Contents/MacOS/whatisrunning`):

```text
a15ed59fd0d2f2c0dedfdc4f117a5f9be000602155a6c25266b25d8cfb07d47e
```

This hash identifies the native release artifact used for the final confirmation; it is not a Git commit or a claim of runtime Linux coverage. Native GUI click/keyboard automation remains unverified because Accessibility trust was unavailable. Linux cross-target static checks were reported by the engineer separately; this reviewer did not execute a Linux runtime.

## Security review

| # | Item | Verdict | Note |
|---|---|---|---|
| S1 | Input handling | Pass within reviewed scope | PID/options parsed; PID identity refreshed and compared before signaling |
| S2 | Output handling | Pass within reviewed scope | Human terminal output strips control characters; JSON is serialized; lsof receives fixed arguments without a shell |
| S3 | Authentication | Not applicable | Local same-user utility introduces no account, API server or remote authentication path |
| S4 | Authorization | Pass within reviewed scope | Core checks owner, root, self/ancestors and full expected identity; ancestor guard exercised with a disposable process |
| S5 | Secrets | Pass within reviewed scope | No credentials were introduced in code or fixtures; displayed existing process arguments can themselves contain sensitive data, as expected for an inspector |
| S6 | Dependencies | Pass for declaration | sysinfo, serde, serde_json, libc and eframe are explicitly declared with Cargo.lock; no independent advisory/supply-chain audit performed |
| S7 | Data storage/transit | Pass within reviewed scope | No persistent inventory or hosted backend in reviewed implementation; JSON/clipboard/screenshot can contain selected process metadata |
| S8 | Logging | Pass within reviewed scope | No added persistent process log; diagnostic output remains local. User-requested `show`/JSON reveals command arguments |
| S9 | Error handling | Pass within tested scope | Missing/stale/unsafe targets refuse signals; unknown metadata is not silently treated as complete identity |
| S10 | Denial of service | Pass for small local scope | Mac lsof has a timeout and pipes are read concurrently; no automatic retry escalation; large process counts were not load-tested |
| S11 | Permissions/blast radius | Pass within reviewed scope | Same-user single-PID signaling, no root helper, no process-tree kill, no automatic force escalation |
| S12 | Reversibility | Pass within reviewed scope | No system service/auto-start/config installation by app; stopping a process can lose in-memory state and is explicitly confirmed |

## What this report does not establish

Linux runtime behavior; Windows support; all agent/session attribution cases; process-tree/supervisor cleanup; historical ownership after parent exit; atomic immunity to every PID-reuse race; permission-restricted metadata completeness; accessibility parity; sustained performance under very large inventories; GUI click-through stopping; signed/notarized distribution; dependency security advisories; or readiness for a public release. Inspect-then-signal retains a small Unix race even with identity revalidation.
