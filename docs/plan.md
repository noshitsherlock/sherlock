# Plan: WhatIsRunning local MVP

## Approach

Build ADR 001 within the authorized free CLI/GUI scope. Product lead owns requirements, coordinating engineer implements, and a separate QA agent exercises fixtures and reviews without editing implementation. The earlier discovery recommendation was superseded by the user's explicit instruction to build rather than pay.

## Changes

| # | Change | Paths it may touch | Satisfies | Depends on |
|---|---|---|---|---|
| 1 | Scope and build setup | docs/*, .gitignore, Cargo.toml, Cargo.lock, .delivery/config.yaml | R1, R8 | — |
| 2 | Discovery and guarded signaling | src/lib.rs, src/ports.rs, tests/* | R2–R6, R8 | 1 |
| 3 | CLI list/watch/inspect/stop/gui | src/main.rs | R1, R4–R7 | 2 |
| 4 | Desktop list and inspector | src/gui.rs, assets/*, scripts/* | R1, R4–R7 | 2 |
| 5 | Verification and local handoff | README.md, docs/*, tests/*, scripts/* | R1–R8 | 3, 4 |

Paths are relative to this product. Build output: ignored target/ and dist/. No sample lifecycle generator. Workspace is not a Git repository; no PR or CI result is claimed.

## Sequence

Core precedes interfaces, working build precedes independent QA. Fix concrete failures and recheck affected acceptance conditions.

## Risks

| Risk | First visible as | Response |
|---|---|---|
| Metadata permissions | Unknown cwd/listener | Label unknown and warn |
| Missing ancestors or respawn | Unknown source or new PID after stop | Explain inference and single-PID stop |
| Stale PID | Snapshot differs | Refuse signal |
| Linux backend differences | Platform-specific failure | Separate backend and disclose unverified systems |

## Rollback

Close window, remove local artifacts. No service, preferences daemon, server or auto-start registration. Rust toolchain setup is separate from application installation.

## Out of plan

Purchases, deployment, distribution, global app installation, automatic cleanup, tree kills and changes to existing products.

## Authorized visual refinement

The user additionally requested premium look and feel using Emil Kowalski and Impeccable. Extend change 4 to include DESIGN.md and native icon assets/scripts. Preserve core behavior and use one batched desktop/compact visual inspection, one correction batch if needed, and at most one confirmation round. Debug-only viewport/theme overrides support native screenshot verification without changing OS Accessibility permissions.

## Authorized terminal refinement

User requested prettier terminal output, a Chalk-like Rust library, and Emil Kowalski/Impeccable design principles. Extend CLI change 3 to `src/terminal.rs`, Cargo.toml/Cargo.lock, `tests/terminal_output.rs`, README.md, DESIGN.md and docs/qa-terminal.md. Preserve discovery/signaling and GUI behavior. Add restrained ANSI styling, Unicode-aware width fitting, compact terminal layouts, coherent help/details/status/prompt output and auto/always/never color control. JSON stays structurally unchanged, redirected output has no ANSI by default, NO_COLOR and TERM=dumb are honored. Watch redraw avoids clearing the whole terminal each interval. Independent QA will exercise real PTYs at 40/80/120 columns and pipe/JSON/color policy cases, with one visual batch and at most one correction/confirmation.

## Authorized GUI lift, second design pass

The user requested a more appealing GUI using Emil Kowalski and Impeccable. Refine the existing slate/blue visual identity and current workflows: reduce header height; add a wide-window navigation sidebar with compact inline views; fix centered titles through explicit-position row painting; distinguish port and inferred-agent badges; improve inspector hierarchy, copy feedback and progressive disclosure for long commands/advanced metadata; improve keyboard selection and empty/loading/status states. Scope: src/gui.rs, DESIGN.md, README.md, docs/*, and normal ignored build output. Core discovery/signaling, CLI, dependencies and app icon remain unchanged.

Acceptance: readable left-aligned rows and port information, visible safe stop actions, search/selection/cancel semantics, and unclipped dark/light layouts at1120×740 and820×520. Add meaningful framework-event UI regression tests for selection/search/confirmation without signaling real processes. Independent QA captures baseline then performs one combined candidate inspection, one correction batch if necessary, and at most one confirmation. OS Accessibility permissions stay unchanged; disclose remaining native-input verification limits.
