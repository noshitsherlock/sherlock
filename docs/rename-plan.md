# Rename: NoShitSherlock / sherlock

User-approved 2026-11-24: app NoShitSherlock, command sherlock, rename on-disk folders. Product lead and engineer: coordinator. Independent QA: separate rename review. Local patch version 0.2.2.

Acceptance: product resides in products/noshitsherlock; no old product folder remains; Cargo package/library noshitsherlock exposes executable sherlock; CLI help/version and GUI/window/app bundle show the approved names; bundle launcher, icons and app ID match; active instructions use the new paths; current tests and local native launch pass.

Source/config paths: src/, tests/, scripts/, Cargo.toml/lock, README, DESIGN, maintained requirements/success measures, and new handoff/evidence entries. Existing generated dist folders renamed and rebuilt. Remove obsolete generated top-level old binaries after the new build. Preserve historical QA/research/hashes/screenshots rather than relabeling their actual original artifacts. No process semantics or icon redesign, global installation, published release, push or deployment. Existing runtime/data limitations remain.
