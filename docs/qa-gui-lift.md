# Independent QA: GUI lift

Date: 2026-11-23. Reviewer: separate QA agent, with no implementation edits. This is a local-workspace review; no Git commit, PR or CI result exists. The baseline, one batched candidate inspection, one correction batch and one final confirmation are complete. No further visual rounds were performed.

## Scope and plan

The user requested a more appealing GUI using the Emil Kowalski and Impeccable skills. Review the actual native shell, hierarchy, process rows, inspector and controls while preserving process discovery/signaling and terminal behavior. Check the final candidate in one batched dark/light desktop and compact capture pass, followed by at most one correction/confirmation round. Keep all screenshots local because they contain process metadata. Terminate only GUI instances and disposable fixtures created by QA. Do not change OS permissions or start Paperclip.

## Baseline evidence

Command: `/opt/homebrew/bin/python3 /tmp/whatisrunning-gui-lift-baseline.py`.

The current release executable launched, remained alive, and exposed a visible native window titled WhatIsRunning, 1120×772 including system chrome. A targeted screenshot succeeded and was visually inspected. The owned process was closed in the harness's `finally` block.

- Baseline release SHA-256: `cd214af045fba52f726178e5a845a5e018747607864fd7b722ee52f5741bd2aa`.
- Local screenshot: `/tmp/whatisrunning-gui-lift-baseline.png`.
- Local window/hash evidence: `/tmp/whatisrunning-gui-lift-baseline.json`.

| Before | Candidate expectation | Why |
|---|---|---|
| Row titles center over left-aligned folder/runtime lines (previous D2) | Restore one consistent left scanning edge | Existing text alignment did not reposition the allocated widget |
| Toolbar and list heading use substantial vertical space | Put more of the process inventory in view without crowding controls | Developers need an at-a-glance working surface |
| Runtime, folder, port and source read as repeated undifferentiated text | Establish a clear project/process hierarchy and distinct port/source treatment | The user should identify the server and its folder quickly |
| Copy controls appear cramped and a long command dominates the inspector | Clarify metadata sections and action hierarchy | Details should be readable while stop controls remain obvious |

The baseline has visible Stop/Force actions and no observed clipping blocker at desktop size. No native input/stop interaction pass is claimed from a screenshot.

## Candidate evidence

Command: `/opt/homebrew/bin/python3 /tmp/whatisrunning-gui-lift-candidate.py`.

Debug executable SHA-256: `d71977ea5bb98cf0bcd49e70cf6405d4831a1db2ea14ca2101e925549b213023`. The helper asserted that this artifact did not change throughout the batch.

Five QA-owned native windows launched, remained alive, exposed the correct title/dimensions and were captured successfully. Desktop content was 1120×740; compact content was 820×520 (system chrome adds32 points to height). Dark cases showed the actual local inventory; light cases used a debug initial query to show two real QA-owned fixtures in long Swedish/Greek folder names: one listening TCP socket and one non-listening worker. A fifth compact-light case exercised a genuinely empty filter. These are real fixtures, not fabricated inventory. Both control fixtures survived every read-only capture. Every owned app/fixture process was closed and temporary fixture folders removed.

Local screenshots (not copied into project files):

- `/tmp/whatisrunning-gui-lift-desktop-dark-first.png`
- `/tmp/whatisrunning-gui-lift-desktop-light-first.png`
- `/tmp/whatisrunning-gui-lift-compact-dark-first.png`
- `/tmp/whatisrunning-gui-lift-compact-light-first.png`
- `/tmp/whatisrunning-gui-lift-compact-empty-first.png`

Initial-batch metadata/hash evidence: `/tmp/whatisrunning-gui-lift-first-results.json`.

Observed improvements: previous D2 is resolved by actual widget positioning, not merely a text style. Titles and paths share a scanning edge; port/source chips, consistent authored icons, a shorter toolbar and restructured inspector render cleanly. Long fixture names truncate per line while full paths wrap in the inspector. Stop/Force stay visible above metadata. Empty-state guidance and Clear search are visible. No overlapping controls or clipping blocker was found in this batch; content cut at the bottom of a scrolling inspector is expected scroll behavior.

Source-palette contrast calculations for secondary text were at least 4.89:1 across light/dark content, panel and selected-row surfaces (dark 7.55/7.10/5.23; light 5.71/5.35/4.89). These are token calculations, not a full screen-reader/accessibility audit. Disabled controls may have reduced contrast during an in-progress refresh.

### Consolidated correction findings

| id | Before | Requested after | Why / status |
|---|---|---|---|
| G1 | Compact layout repeats a large scope title/subtitle above inline scope views; only two rows fit | Condense the compact heading, retaining inline scope controls and a small matching-count caption | Resolved in final native captures: compact view controls now carry the scope and a small matching-count caption replaces the duplicate heading |
| G2 | Global arrow handling changes selected PID without explicitly moving row-button focus | Verify focused row → arrow → Enter in framework event tests; transfer focus if stale button focus is confirmed | Verification concern addressed: initial Arrow→Enter regression passed (no stale-selection failure was established); explicit target-row focus and focused-widget identity assertions were added and pass |

### Final confirmation

After the single correction batch, the same five native cases were repeated once. The desktop-dark case launched the actual release executable inside the rebuilt local app bundle; the remaining cases used debug-only size/theme/query overrides. Every owned process/window was identified by its own PID, and both fixture controls survived until cleanup.

- Final release/bundle SHA-256: `e30851fbc41b118f71d7fec0a00a142a641362a3dc4e3ef38a9c546eb4fb42af`.
- Final debug SHA-256: `0d9a6803ab60ab949be967dbd3c94a5f5b17f5dfcdfb8df5ae416be16108fbba`.
- Final raw metadata/hash evidence: `/tmp/whatisrunning-gui-lift-candidate-results.json`.
- Final screenshots: `/tmp/whatisrunning-gui-lift-{desktop-dark,desktop-light,compact-dark,compact-light,compact-empty}.png`.

All five native launches/title/size checks/captures passed. Visual inspection confirms that D2 stays resolved, the compact duplicate heading/subtitle is removed, inline views and an explicit matching-count caption remain readable, and empty results omit the empty column header. The compact inventory gains vertical working space; a final partial row at the scroll boundary is normal clipping within the scroll area. No overlapping controls or clipping blocker was observed. Stop/Force remain in view above scrollable metadata. The final capture interval was 3.4 seconds rather than 3 seconds to avoid sampling exactly during the normal live-refresh busy interval.

Every owned GUI process and fixture was closed; no existing user process was stopped. Initial capture evidence was preserved with `-first` suffixes before confirmation.

### Independent framework-event verification

Executed independently after the candidate was frozen:

```sh
/Users/tommyalbinsson/.cargo/bin/cargo test --locked --bin whatisrunning gui::tests
```

Observed result: four tests passed, zero failed, four other binary tests filtered out. This reviewer did not alter those tests or implementation.

| Test | What its assertions establish | Boundary |
|---|---|---|
| `row_titles_align_with_folders_and_pointer_keyboard_selection_work` | Shared row title/path scanning edge, pointer selection, arrow selection, explicit focused-row identity and Enter behavior | Synthesized egui `RawInput`, not native OS key delivery |
| `search_focus_empty_state_and_escape_recovery_work` | Cmd/Ctrl-F focus, text filtering, empty state, Escape clearing/recovery and clear-search control | Framework event handling; native Accessibility trust remains false |
| `stop_and_force_are_modal_and_cancel_without_dispatching_a_signal` | Both confirmation variants, Cancel/backdrop/Escape recovery, underlying-row blocking and no signal dispatch in cancellation cases | No real GUI-driven termination of a system process |
| `copy_requests_complete_folder_and_abbreviated_command_values` | Original complete folder and long Unicode command values are requested for clipboard output despite shortened preview | Framework clipboard request, not a native paste/clipboard round trip |

The coordinator separately reports the full 15-test suite, formatting and Clippy checks. Those are attributed results; this reviewer independently executed the four GUI framework tests and the native capture harness above. No CI or public-release claim is made.

### Final visual summary

| Before | After | Why |
|---|---|---|
| Centered row titles (previous D2) | Direct-painted titles and folders share the same left edge in every final size/theme | Reliable scanning alignment |
| Broad repeated text rows | Consistent process/network icons, separate runtime/PID metadata, distinct port/source badges | Better hierarchy without inventing process information |
| Large toolbar and undifferentiated inspector | Slim search toolbar, wide-screen navigation rail, clearly separated metadata and visible stop controls | A more cohesive desktop work surface |
| Long commands dominate the details pane | Bounded preview with explicit expansion and full-value copy requests | Keeps connection/source context available without dropping data |
| Compact title/subtitle repeated the inline view names | Inline views plus a small matching-count caption | Reclaims space and clarifies filtered results |

No further polish was attempted after this confirmation. No unresolved functional or visual blocker was found within this review's scope.

## Verification limits

`/usr/bin/swift /tmp/whatisrunning-accessibility-status.swift` returned `false` in this review. No Accessibility permission was requested or changed. Native screenshots establish launch/rendering only; mouse/keyboard interactions require separate framework-event or authorized native evidence. Linux runtime, other operating systems, protected metadata and a public distribution/security audit are outside this visual change review.
