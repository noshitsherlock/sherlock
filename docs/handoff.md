# Local handoff: NoShitSherlock 0.2.2

Shared framework contribution: standing workspace delivery instructions and reusable feedback/verification guidance were updated. [Framework feedback](framework-feedback.md) records the actual contribution and remaining automation gaps; this documentation change does not claim new executable automation.

Renamed by the user’s instruction on 2026-11-24. App: **NoShitSherlock**. CLI: **sherlock**. Product directory: `products/noshitsherlock/` (the old product folder has moved, without a duplicate or compatibility symlink). Rust package/library: `noshitsherlock`; binary target: `sherlock`. App ID: `local.noshitsherlock`.

From the product directory:

```sh
./target/release/sherlock
./target/release/sherlock gui
open dist/NoShitSherlock.app
```

Bundled CLI: `dist/NoShitSherlock.app/Contents/MacOS/sherlock`. CLI and bundle executable SHA256: `5b6d562eb75b633c496aa76d931bea4ac3065266113b1902d61785f163e794dd`. Version 0.2.2. The script/icon asset paths, bundle metadata/launcher, GUI/window title, help, diagnostics, examples and integration-test executable names now match. QA-only debug environment variables now use `SHERLOCK_`.

All 33 existing tests passed after rename; formatting and all-target Clippy passed. [Independent rename QA](qa-rename.md) records final command and native launch observations. Process discovery and stopping behavior are unchanged. Eight obsolete top-level generated old-name binaries/library exports were removed; reusable compiler caches were retained.

Maintained README, design and requirements use the new identity. Older reports, screenshots, recorded commands and hashes below retain their actual historical names rather than being rewritten as evidence of this build. Previous operational limitations still apply. No global installation, publication, push, merge or deployment.

---

## Historical handoffs (original artifact names)

# Local handoff: WhatIsRunning 0.2.1

GUI refinement complete, 2026-11-24. Launch `open dist/WhatIsRunning.app` from this product directory. CLI remains `./target/release/whatisrunning`.

The grouped GUI now has compact project headers, aligned two-line service summaries, measured port badges, separate selection review, quieter inspector stopping, improved empty-state recovery, stable live-update keyboard focus and popup/modal arrow isolation. Fixed Development count to include observed custom listeners. Discovery and signaling boundaries remain unchanged.

Final CLI/app executable SHA256: `f6c0f249aa306f4b3536338c3db288ab30c032218205dcc4d28843aa867b1f4e`. Both report 0.2.1. Final native window launch passed and QA-owned window was closed; see `gui-refine-final-smoke.json`. The bundle script now stages executable updates through a fresh inode so macOS does not reject cached code-signature pages from an overwritten prior binary. No distribution signing/notarization added.

Validation: 33 tests passed, formatting and all-target Clippy passed; independent nine-test GUI review passed. Seven native theme/size/state confirmation captures passed; actual artifact hashes and final startup-regression timing are documented in [GUI QA](qa-gui-refine.md). No process-safety semantics changed. OS Accessibility input, screen-reader operation and Linux runtime/GUI remain unverified. No push, merge, deployment or global installation.

---

## Historical 0.2.0 handoff

# Local handoff: WhatIsRunning 0.2.0

Built 2026-11-24. Open `dist/WhatIsRunning.app`, or run `./target/release/whatisrunning gui` from this product directory. CLI: `./target/release/whatisrunning list --group project --tree`. Nothing is globally installed.

Includes project/service grouping, parent-child disclosures, independent runtime/purpose filters, unknown custom listeners, multi-service selection and project server selection, exact stop review, explicit force choice and individual outcomes. Flat list and single-PID actions remain available.

Final CLI and app executable share SHA256 `e842058b4e5ba8970291aa17deb7b8a11cbebca5acecee0fe0f684b13d2b57db`. Bundle plist and CLI both report 0.2.0.

Validation: 29 tests passed (14 core, 13 binary including 6 GUI, 2 integration); formatting, all-target Clippy and Linux CLI cross-target Clippy passed. Independent QA passed 22 actual-process assertions on debug and the pre-final-GUI-fix bundled release. The only subsequent source change retains inspector selection for displayed helper context; its regression test passes. See [independent QA](qa-v0.2.md), [GUI evidence](qa-gui-v0.2.md), [requirements](v0.2-plan.md), [architecture](adr-002.md), and README for usage. Native desktop/compact light/dark captures are pinned to their actual binaries. Final artifact native launch evidence is in `gui-v0.2-final-smoke.json`.

Boundaries: bulk stop excludes agents, databases and ambiguous/shared infrastructure; project stop selects eligible servers. Grouping is observed and conservative. Entire-plan preflight rejects changed identities/memberships before signaling, with per-target revalidation afterward. Unix inspection/signaling is not atomic; late respawns and partial results remain possible. No automatic escalation. Linux runtime/GUI, OS-level accessibility automation, signing/notarization and distribution remain unverified or out of scope. No deployment, push or merge performed.

---

## Historical 0.1 handoff

# Local handoff: WhatIsRunning 0.1.0

Built on 2026-11-23. No deployment, global installation, push, merge or public release.

## Artifacts

- CLI: `target/release/whatisrunning`.
- macOS app: `dist/WhatIsRunning.app`.
- Bundle CLI: `dist/WhatIsRunning.app/Contents/MacOS/whatisrunning`.
- Both executables match SHA-256 `e30851fbc41b118f71d7fec0a00a142a641362a3dc4e3ef38a9c546eb4fb42af`.
- Runtime inventory is local and read on demand. Closing the window stops its refresh workers; no daemon is installed.

## Success measures

| Measure | Observed outcome | Limits |
|---|---|---|
| M1: controlled server/folder discovery | Met on this Mac using distinct IPv4/IPv6 fixtures, including spaces/Unicode in paths | Not every framework or permission case |
| M2: stop selected fixture only | Met: selected server exited, control survived; force and non-escalation independently checked | Unix identity-check/signal race remains; one PID only |
| M3: both interfaces usable | CLI flows passed; native GUI launched and rendered at desktop/compact sizes | Native GUI click/input automation unavailable; framework pointer/key flows now tested |

## Verified evidence

Thirteen unit tests plus two integration tests passed, including the real-process flow and terminal output contracts. Independent QA passed 25 fixture assertions. macOS native window rendering and the local bundle were exercised. Linux CLI source passed cross-target Clippy, but Linux was not run. See test-report.md and qa-report.md for exact commands, corrections and verification gaps.

## Design

Requested Emil Kowalski and Impeccable skills informed platform typography, slate light/dark palettes, restrained selection, per-line metadata truncation, prominent deliberate stop controls and an original process/socket icon. Impeccable context was loaded once, its detector returned an empty finding list, and the premium pass used one combined desktop/compact inspection and one confirmation. The detector's Rust coverage is limited. D2 was corrected in the second GUI pass: native screenshots and an event-driven regression test verify one shared left edge for titles and folders.

## Practical limitations

Use Listening or All when the runtime-name classifier misses a custom executable. Agent source is inferred from surviving ancestry. No remote/container internals, service-manager shutdown, tree/bulk termination, restart or historical session tracking. Root/other-user/self/ancestor/stale targets are refused. Native OS-level GUI input automation, Linux runtime and other macOS versions remain unverified; framework-level pointer/keyboard, modal and clipboard behavior is now covered. The local app is not notarized for distribution.

## Rollback

Quit the app and remove the product's dist/ and target/ build output if no longer needed. No process/service manager or auto-start entry was installed. The Rust toolchain remains in the user's .cargo/.rustup directories; its installation did not modify shell PATH startup files.

## Terminal presentation refinement

The user subsequently requested Chalk-like Rust styling using Emil Kowalski and Impeccable principles. The release now uses owo-colors with Unicode-aware width/grapheme handling and adaptive table/stacked layouts. Help, details, prompts, results and errors share the hierarchy. Auto/always/never color policy, NO_COLOR, TERM=dumb, unstyled JSON and in-place watch output are documented in README.md.

Independent terminal QA passed 58 initial assertions (with one harness-only canonical-path/wrapping expectation correction) and 22 targeted confirmation assertions on real 40/80/120-column PTYs. One whitespace-wrapping polish defect was corrected within the bounded pass. See qa-terminal.md for artifact identities and limits. The macOS bundle was rebuilt with the matching release CLI; GUI source and process discovery/signaling were unchanged. Historical GUI QA remains in qa-report.md; no new GUI interaction claim is made.

## Second GUI design pass

The user requested a further lift using Emil and Impeccable. A slim toolbar, wide-window navigation sidebar, compact inline views, explicit row alignment, geometric process icons, port/agent badges and a reorganized inspector now form a coherent desktop shell. Full commands/advanced metadata remain available through progressive disclosure; clipboard actions retain full values. Arrow selection and search use immediate feedback, with real modal cancellation and copy acknowledgments.

Four new egui event tests assert interaction and clipboard contracts, with 15 automated tests passing overall. The shared stop engine and terminal presentation were unchanged. See qa-gui-lift.md for independent native captures, contrast checks and final confirmation. Historical limitations in older review sections describe their earlier artifact; current GUI interaction evidence is framework-level, not OS Accessibility automation.

Final confirmation: independent QA captured five native cases (desktop/compact, light/dark, long Unicode fixture paths and empty recovery), confirmed D2 and compact-density corrections, and independently reran the four GUI event tests successfully. No clipping/overlap blocker remains in the checked cases. All QA-created windows and process fixtures were closed; no existing user process was stopped.
