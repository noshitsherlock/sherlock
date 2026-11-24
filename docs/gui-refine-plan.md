# GUI refinement 0.2.1

User request (2026-11-24): another GUI design pass using Emil Kowalski and Impeccable. Preserve discovery, grouping and reviewed stop semantics; refine the existing Operate interface. The user authorized implementation.

Product lead: coordinator owns the scope and design direction recorded in DESIGN.md. Engineer: coordinator implements GUI and native bundle. Independent QA: separate reviewer exercises framework tests and checks focus, compact scope, accessibility names and exact stop review. Reuse TEAM and existing framework requirements/test-report conventions.

Acceptance: project/service hierarchy is easier to scan, metadata aligns at desktop and compact sizes, all scopes/filters remain accessible, checkbox/disclosure/inspector actions stay independent, stop review/cancel stays exact, popup/modal keyboard input cannot leak to process navigation, and focus remains attached to a process across live insertion.

Paths: src/gui.rs, src/lib.rs (one display-count consistency fix), Cargo.toml/Cargo.lock and macOS bundle version, README.md, DESIGN.md, docs and native screenshot evidence. No signaling, backend discovery, terminal layout or service-boundary changes. No global installation or release/deployment.

Verification: existing tests plus interaction regressions, all-target Clippy and formatting; bounded native theme/size/state capture sequence; independent QA; rebuild local bundle. Actual commands and limits belong in the QA/handoff documents.


Packaging correction found during final native verification: update bundle executable via a staged new inode and atomic replacement. Direct overwrite of a previously launched Mach-O was rejected by macOS cached signature validation despite a valid on-disk signature. Necessary to deliver a runnable local app; binary contents and process behavior are unchanged.
