# Test report: WhatIsRunning local MVP

- Date: 2026-11-23.
- Commit / PR: unavailable; workspace is not a Git repository.
- Platform: macOS arm64, Darwin 27.0.0.
- Toolchain: rustc/cargo 1.100.0.
- Source scope: requirements.md and plan.md. Independent review is in qa-report.md.

## The plan behind the report

Exercise real disposable servers and workers, validate metadata and project filtering, reject stale/self/ancestor targets, stop one fixture with a separate control kept alive, and check both native window sizes. Do not terminate unrelated existing processes. Cross-check the Linux CLI code without claiming a Linux runtime test.

## CI on head commit

No CI workflow, commit or PR exists here. The following are actual local results:

| Command | Observed result |
|---|---|
| `cargo test --locked` | Five unit tests and one real-process integration test passed; zero failures |
| `cargo fmt --check` | Passed |
| `cargo clippy --locked --all-targets -- -D warnings` | Passed |
| `cargo clippy --locked --no-default-features --target x86_64-unknown-linux-gnu -- -D warnings` | Passed; Linux CLI source/dependencies type-checked, no Linux executable linked or run |
| `PATH="$HOME/.cargo/bin:$PATH" ./scripts/bundle-macos.sh` | Release executable, local .app and icon built successfully |
| `plutil -lint dist/WhatIsRunning.app/Contents/Info.plist` | OK |
| Independent Python/PTY/native window fixtures | See qa-report.md for exact assertions and observed interface coverage |
| Impeccable detector on `src/gui.rs` | Returned `[]`; Rust-native coverage is limited and this is not proof of visual quality |

## Acceptance condition coverage

| AC | Requirement | Test | Asserts it? | Result |
|---|---|---|---|---|
| AC-1 | R1: local CLI/GUI | CLI execution and owned native window smoke | Yes for launch/render | Pass on this Mac |
| AC-2 | R2: PID/ports/folders | `real_discovery_and_deliberate_stop_flow`; independent IPv4/IPv6 fixtures | Yes | Pass |
| AC-3 | R3: non-listening jobs | Worker fixture, independent unrecognized sleep fixture with all-process mode | Yes | Pass |
| AC-4 | R4: inspect/search | CLI JSON/project/search tests; GUI controls rendered/source reviewed | CLI yes; GUI interaction partial | CLI pass; native GUI input automation not performed |
| AC-5 | R5: deliberate stop | Integration stop/control fixture, independent real PTY and SIGTERM-ignoring job | CLI yes; GUI source/rendering partial | CLI pass; native GUI click-through stop unverified |
| AC-6 | R6: identity guards | Unit validation and integration stale/self tests; independent ancestor check | Yes for tested cases | Pass in tested subset; no privileged-user experiment or real PID-reuse race |
| AC-7 | R7: refresh | Independent watch fixture; GUI worker/repaint source and populated-window smoke | Watch yes; GUI interaction partial | Watch pass; GUI interactive refresh not asserted |
| AC-8 | R8: portability | macOS runtime, Linux CLI cross-target Clippy, Linux address parser unit test | Yes at stated levels | macOS exercised; Linux compile checked only |

## Uncovered conditions

Native GUI click/input automation was unavailable because macOS Accessibility permission is absent. No permission was changed. A rendered native window is not an end-to-end GUI interaction pass. Linux runtime, graphics drivers, other Mac versions and system-permission variants were not exercised.

## Defects found

Clippy found nested-if/chunk-iteration issues and new-compiler float inference warnings; corrected before handoff. The first multiline row-truncation refinement hid folder/port lines; independent QA caught it and individual line labels restored them. The premium pass found centered row titles. Adding text alignment did not reposition the allocated widget; this remains a minor cosmetic limitation (D2), explicitly recorded after the bounded confirmation round. No functional/clipping blocker was found. Final visual evidence remains in qa-report.md.

## What this report does not establish

Public release readiness, signing/notarization, dependency advisory audit, persistent agent ownership, container internals, service-manager shutdown, arbitrary process classification, complete accessibility support or atomic immunity to Unix PID races. This is a locally built personal utility.

## Terminal refinement verification, 2026-11-23

Authorized scope: Chalk-like terminal styling and the requested Emil/Impeccable principles, per plan.md. Added owo-colors, Unicode width/segmentation and terminal_size; the latter's official docs.rs documentation was used after Context7 resolution returned unrelated results. Context7 supplied owo-colors and Unicode library documentation.

- `cargo test --locked`: 9 unit tests and 2 integration tests passed (11 total).
- `cargo fmt --check`: passed after formatting the mechanical Clippy fix.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo clippy --locked --no-default-features --target x86_64-unknown-linux-gnu -- -D warnings`: passed. Linux remains compile-checked only.
- `PATH="$HOME/.cargo/bin:$PATH" ./scripts/bundle-macos.sh`: passed; both bundled and standalone release executables match SHA-256 `cd214af045fba52f726178e5a845a5e018747607864fd7b722ee52f5741bd2aa`.
- Independent terminal QA: 58 initial checks plus 22 targeted confirmation checks passed. See qa-terminal.md. The original single failed assertion was a harness-only canonical-path/wrapping assumption, corrected and rechecked; a real token-wrapping polish issue was separately fixed and confirmed.

The pass covered human list/show/help/errors/empty states, actual typed-PID prompt cancellation and fixture stop, watch, streams, color modes and Unicode at 40/80/120 columns. It did not change GUI source or core discovery/signaling. No CI or new native-GUI interaction result is inferred from these checks. The terminal work used a bounded real-PTY inspection and confirmation; a web design detector was not used as evidence for ANSI/native-terminal behavior.

## GUI lift verification, 2026-11-23

Authorized scope: the user requested a more appealing GUI using Emil and Impeccable. The slate/blue identity, core process logic and terminal implementation were preserved. GUI changes include a slim toolbar, responsive navigation, accessible explicitly painted rows, listener/source badges, inspector hierarchy, long-command disclosure and copy feedback.

- `cargo test --locked`: 13 unit tests plus 2 integration tests passed (15 total).
- Four GUI tests drive real egui Context/RawInput pointer and key events. They assert the shared title/folder alignment edge; pointer and arrow selection; focused-row identity followed by Enter; Cmd/Ctrl-F, search, empty state, Escape recovery and clear control; separate stop/force modals with backdrop/Cancel/Escape and blocked underlying rows; full folder and long Unicode command clipboard requests despite preview abbreviation.
- GUI cancellation fixtures are synthetic, clearly scoped to the test. No real process was signaled by these UI tests. Actual signal behavior remains covered by the real-process core/CLI integration tests.
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked`, and the local macOS bundle script passed.
- Final standalone and bundled release executable SHA-256: `e30851fbc41b118f71d7fec0a00a142a641362a3dc4e3ef38a9c546eb4fb42af`.
- Independent native verification, correction findings and final confirmation are recorded in qa-gui-lift.md. Old GUI/terminal QA documents retain their historical artifact hashes.

During development, the event tests exposed an Escape-search focus issue, which was fixed. A proposed modal-backdrop test initially clicked inside the modal; the fixture coordinate was corrected. The stronger keyboard-focus check required list navigation to own arrow input before TextEdit consumes it; focus now follows the selected row, including Arrow→Enter. The initial source-based stale Enter concern was not misreported as a proven pre-existing defect.

The visual cycle is bounded: one initial candidate batch at desktop/compact sizes in both themes, one consolidated correction for compact density/focus coherence, then one final confirmation. Native OS mouse/keyboard automation remains unavailable without Accessibility trust. Linux GUI/runtime and other macOS versions were not newly tested; no CI, public release or deployment is claimed.


## 0.2 delivery verification — 2026-11-24

Actual local commands: `cargo test --locked` (29 passed: 14 library, 13 binary, 2 integration), `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo clippy --locked --no-default-features --target x86_64-unknown-linux-gnu -- -D warnings` passed. Toolchain used `/Users/tommyalbinsson/.cargo/bin/cargo`. Bundle built with `scripts/bundle-macos.sh`; CLI and plist report 0.2.0 and binaries match.

Independent disposable-process QA passed 22 assertions on both debug and release; see [report](qa-v0.2.md) for exact artifacts and commands. Entire-plan stale membership/identity cases left all targets alive, exact service stopping released selected fixture services and preserved unrelated work. Six framework GUI tests include grouped review/cancel, filtering and context-helper selection. Native screenshot checks and final GUI-only rebuild caveat are documented in [GUI report](qa-gui-v0.2.md). No CI or Linux runtime evidence is claimed.


## GUI 0.2.1 refinement — 2026-11-24

Final local `cargo test --locked`: 33 passed (14 core,17 binary including10GUI,2 integration). `cargo fmt --check` and all-target Clippy with `-D warnings` passed. Independent QA separately passed nine GUI event tests on the reviewed correction source. Added service summary/disclosure/checkbox separation, popup/results input isolation, stable focus during live insertion and query-aware startup regression.

Bounded native candidate/correction/confirmation across desktop/compact, light/dark, empty, selection and review; seven confirmation cases passed. macOS initially rejected the directly overwritten executable (CODESIGNING invalid cached signature); staging to a new inode fixed actual launch. All fixture processes survived read-only GUI captures. See [GUI refinement QA](qa-gui-refine.md) for hashes, final functional-correction timing and actual limitations.


## Rename verification — NoShitSherlock 0.2.2

Moved product to `products/noshitsherlock/`; Cargo package/library renamed to noshitsherlock with explicit sherlock binary target. Actual local `cargo test --offline` passed 33 tests, including renamed integration-test binary references and disposable-process checks. `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` passed. Release bundle built with the renamed paths using `scripts/bundle-macos.sh`. Final binary identity and independent CLI/bundle/native observations are in [rename QA](qa-rename.md). Historical evidence above is preserved under its original names.
