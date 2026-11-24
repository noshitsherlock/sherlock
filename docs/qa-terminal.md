# Independent QA: terminal presentation refinement

- Date: 2026-11-23.
- Reviewer: separate QA agent; no implementation edits.
- Scope: authorized terminal refinement in plan.md; original R4/R5/R7 behavior retained.
- Commit/PR/CI: unavailable in this local workspace. No CI result is inferred from local commands.
- First runtime batch: debug executable SHA-256 `5140e081add9e5ad1a5e69ced0a0b9fd5df591ae228a4439d56ec34a2eeac24f`.
- Final bounded confirmation: debug executable SHA-256 `6694f2e64ba5d0edd554e23f7e283627d6252a33c49ee89200a2144e7e1b6a85`.
- Environment: this macOS Apple silicon host, real Unix pseudo-terminals and ordinary subprocess pipes.

## Test plan recorded before execution

Run the revised executable through real pseudo-terminals at 40, 80 and 120 display columns. Use owned disposable Python server/worker fixtures in folders with spaces and CJK/Greek characters, plus a control-containing folder/argument to check terminal control sanitization. Measure visible display width after stripping the application's ANSI styling.

Check list, details, help, empty and error states; automatic and explicit color policies; NO_COLOR and TERM=dumb; ordinary human pipes and machine-readable JSON; prompt cancellation; watch redraw; and a final graceful stop of only the selected owned fixture, with the control surviving. JSON must remain parseable and unstyled even when color is forced. Unrelated existing user processes are never termination fixtures.

Bound the visual review to one combined width/state batch, one correction batch if necessary, and at most one confirmation. Findings use Emil's Before/After/Why format. Text captures do not establish the appearance of every terminal emulator, palette or font.

## Actual commands and evidence

```sh
python3 -m py_compile /tmp/whatisrunning-terminal-qa.py
python3 /tmp/whatisrunning-terminal-qa.py
python3 /tmp/whatisrunning-terminal-confirm.py
```

Raw initial checks/captures: `/tmp/whatisrunning-terminal-qa-results.json`; final targeted checks/captures: `/tmp/whatisrunning-terminal-confirm-results.json`. A separate targeted Python subprocess fixture rechecked only the initially incorrect pipe-path assertion. These artifacts stay local and may contain ancestry metadata. All QA-created fixtures were terminated/reaped and their temporary folders removed.

No cargo build or application implementation change was performed by this reviewer. Coordinator-owned Cargo checks and packaging evidence belong to the main test report.

## Acceptance coverage and observations

| Condition | Independent assertion | Result |
|---|---|---|
| Colorful readable terminal list | Real PTYs at 40/80/120 columns, colored auto output, selected fixture PID/folder context | Pass |
| Width-safe Unicode layout | CJK/Greek/space-containing folder; all list lines measured after ANSI stripping | Pass; maxima 39/79/119 display columns respectively |
| Help/details/empty/error states | Each rendered at all three widths, expected exit status and width measured | Pass |
| Header/data alignment | Actual PID and uptime right edges, ports left edge compared in 80/120-column captures | Pass; each heading matches its data column |
| NO_COLOR / TERM=dumb | List in real PTY under each setting | Pass; no ANSI styling |
| Explicit color policy | `--color never`; `--color always` overriding NO_COLOR; always on a pipe | Pass |
| Ordinary redirected human output | No ANSI, canonical folder text retained across wrapped lines | Pass after harness correction below |
| Machine output | Pipe and PTY JSON with `--color always`, original PID and canonical folder asserted | Pass; JSON parseable and unstyled |
| Terminal-control safety | Fixture folder/argument includes ESC/OSC/BEL/newline/carriage-return/tab sequences | Pass; no injected OSC/erase sequence or BEL in human output |
| Deliberate stopping | Incorrect confirmation in real PTY leaves target alive and identifies selected PID; explicit owned-fixture SIGTERM succeeds | Pass |
| Live output | Stable-size watch for multiple intervals | Pass; no whole-screen erase each tick |
| Dumb watch | Multiple intervals with TERM=dumb | Pass; no cursor/style ANSI |
| Control-process survival | Separate non-listening controls checked after all actions | Pass |

**58 of 58 independent assertions passed** after correcting one harness-only expectation. No functional product defect was found in this batch. Human text is wrapped presentation; JSON remains the exact structured interface.

## Harness correction, not a product defect

The initial run reported 57/58 because the human-pipe assertion expected a noncanonical `/var/...` temporary-folder alias as one contiguous substring. macOS exposes the canonical `/private/var/...` path, and the formatter can wrap it across lines. The isolated recheck normalized the path and allowed wrapping; it confirmed that all non-whitespace folder characters remain in order. The separate JSON assertion already checked the complete canonical folder exactly. This did not require a product change or rerunning the full batch.

## Bounded presentation review

| Before | After | Why |
|---|---|---|
| Plain, long rows with raw seconds and weak folder hierarchy | Styled process/folder hierarchy, compact elapsed time, distinct port/status information | Faster scanning while keeping semantics in text |
| Ordinary output can wrap past narrow terminals | Compact layout and width-aware wrapping at 40/80/120 columns | Keeps meaningful context visible |
| Full-screen clearing each watch tick | Cursor-up and line redraw in a single write; dumb/piped output stays linear | Avoids repeated full-screen flash |
| Ordinary words/flags could split mid-token even when they fit the next line | Whitespace-aware wrapping now keeps ordinary tokens whole and hard-wraps genuinely long tokens at grapheme boundaries | Final 40-column captures retain complete `snapshot` and `--all.` tokens; all tested widths still fit |

Finding T1: minor ordinary-word/flag wrapping issue reported, corrected by the engineer, and independently confirmed resolved. **22 of 22 targeted confirmation assertions passed** against the corrected binary: populated lists at 40/80/120 columns; PID/port and complete ordinary-word/inference tokens; 40-column empty/help states; canonical wrapped-folder retention; unstyled/exact JSON; and control survival. This was one combined initial review, one product correction batch, and one bounded confirmation; no further visual polish loop was run.

The initial header-spacing concern was disproved by measuring actual output columns: PID/uptime right edges and ports left edges match. The tool's compressed display of source had made spaces look different; no header fix was needed.

`NO_COLOR` suppresses SGR styling in automatic color mode. It does not disable cursor-motion/line-erase sequences needed by interactive `watch`. `TERM=dumb`, pipes and JSON avoid those interactive redraw controls. Forced `--color always` deliberately enables SGR styling for human output even with NO_COLOR, but never styles JSON. These are distinct contracts, all exercised at their stated levels.

## Narrow security review

| Item | Verdict | Evidence / limit |
|---|---|---|
| Input handling | Pass within scope | Color values parsed explicitly; filter-option values preserved; no new execution input path |
| Output handling | Pass within exercised cases | Dynamic values sanitized before styling; injected controls did not execute; JSON serialized separately |
| Authentication | Not applicable | Local utility introduces no authentication surface |
| Authorization | Existing core retained | Stop identity checks/signaling unchanged; this pass only exercised owned fixtures |
| Secrets | No new secrets introduced | Process command output can contain existing sensitive arguments by design; captures kept local |
| Dependencies | Declared, not advisory-audited | Rust styling/width crates reviewed through call sites; no supply-chain/advisory audit claimed |
| Data storage/transit | No new hosted/persistent inventory | Presentation uses local stdout/stderr; fixture evidence stays in local temporary files |
| Logging | No new persistent product log | Human/JSON output is the requested interface |
| Errors | Pass within tested states | Errors fit all widths, no panic observed, expected nonzero exit on cancellation/invalid command |
| Denial of service | Bounded to local display scope | Watch fits viewport; no adversarial process-count load test |
| Permissions/blast radius | Existing single-PID boundary retained | Only owned fixtures signaled; all controls survived |
| Reversibility | Local build only | No daemon, auto-start or privileged helper introduced |

## What this report does not establish

Linux runtime, every terminal emulator/font/color palette, screen-reader behavior, exact perception of flicker in a GUI terminal, emoji rendering agreement across Unicode versions, very large inventories, privileged-user permission cases, real PID-reuse races, or a new independent GUI review. Discovery/signaling and desktop interface remain outside this presentation change except for preserved integration behavior.
