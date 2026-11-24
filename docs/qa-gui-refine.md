# Test report: WhatIsRunning GUI refinement

- Date: 2026-11-24
- Reviewer: independent QA agent
- Commit / pull request: unavailable; this is a local product workspace, not a hosted PR/CI review. First candidate gui.rs SHA256: `b7a16c094f2be9ce10036ffc64898d6ea2d3e93c57f05fb8f1e4b39ee84f243b`; first reviewed debug binary: `438c93a3189bbf2d55a4c6869ce70ad3e68dd3ebb5e8ab46d9ea38feec3738ad`. Final corrected gui.rs SHA256: `0249208f027cc973a7f53a845cf4ad83140e6563793df59eebad869785ff5395`. The final release/bundle identity and native confirmation are coordinator evidence.

## The plan behind this report

Review the grouped GUI hierarchy/service rows, filters, selection/review controls and related keyboard/accessibility behavior. Preserve process discovery and signaling implementation. Read TEAM.md, DESIGN.md and the existing GUI event tests before implementation handoff.

After the coordinator provides a ready build: run the existing and new GUI event tests independently; inspect summary/member selection, context-helper retention, compact scopes, named accessibility controls, popup/overlay keyboard isolation, exact review and cancellation. No user process is to be signaled by this GUI pass. Root coordinates one bounded native candidate/correction/confirmation capture cycle.

## CI on the head commit

No CI or hosted check is available or claimed. Verification uses actual local commands on macOS arm64. Framework input tests do not establish OS Accessibility automation.

## Acceptance condition coverage

| AC | Requirement | Test / inspection | Asserts it? | Result |
| --- | --- | --- | --- | --- |
| GUI-1 | Existing flat navigation, search, copy and single-stop cancellation remain intact | Existing egui Context/RawInput tests | Yes | Pass |
| GUI-2 | Refined summary/member selection preserves exact inspected PID, including filtered helpers | `service_summary_disclosure_helper_and_checkbox_have_separate_actions`, `grouped_filtered_helper_remains_inspectable` | Yes | Pass |
| GUI-3 | Compact scope/filter controls remain available and named | Source inspection; independent viewing of coordinator compact-light capture | Yes for scope/filter presence and accessible labels | Pass for reviewed capture/source |
| GUI-4 | Exact bulk review and Cancel/Escape send no signals | `grouped_project_selection_review_cancel_and_filters` and existing single-stop modal test | Yes | Pass |
| GUI-5 | Popup/results overlay keyboard input does not navigate underlying processes | `filter_popups_and_results_keep_arrows_out_of_process_navigation`; source popup/results guards | Yes | Pass |

All five listed GUI acceptance conditions have direct test or source-inspection evidence. The first candidate passed 8 GUI tests; the final corrected source passed 9 GUI tests independently. Actual independent command:

```sh
/Users/tommyalbinsson/.cargo/bin/cargo test --locked --bin whatisrunning gui::tests::
```

Ran from `products/what-is-running/`. Initial candidate: exit 0, 8 tests passed. Final correction: exit 0, 9 tests passed, 0 failed. The suite simulates egui Context/RawInput with synthetic snapshots; no process signal was dispatched. Four earlier flat navigation/search/modal/clipboard tests plus five grouped/service/popup/results/live-focus tests passed.

The added `service_focus_identity_survives_live_insertions` captures an actual summary response ID, focuses it, inserts an earlier service, and asserts the same service retains its ID/focus and Enter still selects its PID. Source also uses global identity scopes for project actions and child rows, based respectively on project ID and process PID/start time. Project action stability is source-reviewed; no separate project-reordering event test is claimed.

The Development summary count now uses the exact predicate used by its process filter: development classification OR an observed listening socket. This fixes the custom-listener count discrepancy without changing signal/discovery behavior. It is independently source-reviewed; no new independent core runtime check was added for this presentation-only correction.

Independently viewed the coordinator’s single candidate batch files `/tmp/whatisrunning-refine-compact-light.png` and `/tmp/whatisrunning-refine-desktop-dark.png`. Compact scope/runtime/purpose controls are present, metadata has clear hierarchy, row selection is visually separated from stop selection, and no blocking overflow was observed in those two captures. These are inspections of coordinator-created native captures, not independent native input automation or a second screenshot batch.

## Uncovered conditions

Native OS-input accessibility automation, Linux runtime/GUI, screen-reader operation and real process stopping through the GUI are outside this independent pass. Coordinator native captures establish their own rendering evidence and exact artifact identity. Previous core/CLI process-safety verification remains in qa-v0.2.md.

## Defects found

| ID | Observation | Severity | Status |
| --- | --- | --- | --- |
| GUI-R1 | Existing global process-arrow consumption preceded runtime/purpose/scope ComboBoxes and could intercept open-popup navigation | Usability source concern | Fixed with Popup::is_any_open guard; new event regression passes |
| GUI-R2 | Existing bulk-results overlay was omitted from shortcut/navigation guards, allowing underlying selection changes | Usability source concern | Fixed with results-overlay guards; new event regression passes |
| GUI-R3 | Summary/check widgets inside collapse headers used positional IDs, so focus could migrate between live reordered services/projects | Usability source concern | Global project/service/member identity scopes confirmed; service live-insertion ID/focus regression passes |
| GUI-R4 | Development sidebar count omits custom listener processes that the actual Development scope includes | Confirmed source/count mismatch; candidate shows 54 in navigation versus 60 services | summary_counts corrected to include custom listener processes; independently confirmed in source |

## Interface review

| Before | After | Why |
| --- | --- | --- |
| Nested single-line process descriptions mixed names, PIDs and ports at the same level | Project folder headers and selectable two-line service summaries with distinct TCP badges | Faster scanning while exact process metadata stays available |
| Project selection instruction and long paths dominated the work surface | Quiet workspace counts, compact project paths with full-path hover and separate Select servers action | More space for processes and clearer action hierarchy |
| Summary selection, disclosure and bulk selection shared a dense header area | Separate summary, disclosure and named checkbox hit targets | Each control has a distinct, event-tested action |
| Popup/results arrow input could reach process navigation | Explicit popup/results guards | Keep keyboard input inside the active control or modal |

No blocking finding remains in this reviewed scope. The final native confirmation remains the coordinator’s bounded capture evidence; independent execution here establishes framework behavior and source consistency.

## What this report does not establish

No new process-safety, root/other-user, remote/container, distribution, signing/notarization, performance/load or deployment claim. No existing user processes are selected or stopped. Process observations and screenshot content can contain local folders/commands; any retained capture is local product evidence, not public publication.


## Coordinator correction and packaging note

After independent QA, removed whitespace from two blank source lines so `cargo fmt --check` passes. No tokens/behavior changed. The final source hash is `342beca3ae99fe677da65e2c5f5042ab8eab5fe56c2a59a649f949e5ad933cd4`; the independent nine-test source hash above remains the actual tested identity. Full application suite passed 32 tests (14 core, 16 binary including nine GUI, two integrations), and all-target Clippy passed.

Native final confirmation initially failed before the first capture: macOS terminated the overwritten bundled executable with EXC_CRASH / SIGKILL, CODESIGNING namespace, Taskgated Invalid Signature. `codesign --verify --verbose=2` still reported a valid on-disk executable. The bundle script now stages the executable in a fresh temporary inode and atomically moves it into place, avoiding cached signature pages from a previously launched executable. This packaging correction preserves executable bytes and does not add distribution signing/notarization. Final native confirmation results are coordinator evidence below.


## Final native confirmation and focused regression

The staged-inode bundle launched successfully after the packaging correction. Seven native cases passed: desktop dark (bundled release), desktop light, compact dark/light, compact empty, desktop selection and compact stop review. Fixture services stayed alive and all QA-owned windows/processes were closed. Evidence and exact hashes: [confirmation](gui-refine-confirmation.json); first candidate evidence: [candidate](gui-refine-candidate.json). The initial failed confirmation attempt ended before a visible capture; it was functional launch debugging, not an extra aesthetic iteration.

The final rendered review exposed a startup selection issue with an existing search: choosing an unrelated eligible service could leave the inspector empty. The coordinator corrected initial selection to respect search and added `initial_service_selection_respects_existing_search`, which passes. Also corrected singular process wording in stop review. These changes do not alter row geometry or stopping semantics. The seven captures retain their actual pre-final-functional-correction hashes; final release launch-only smoke is recorded separately in `gui-refine-final-smoke.json`.

Final coordinator verification: `cargo test --locked` passed 33 tests (14 library, 17 binary including ten GUI, two integration); `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` passed. Independent nine-GUI-test evidence above remains separate from the coordinator’s final ten-GUI-test run. No Linux runtime, screen-reader execution or OS-level input automation claim is added.
