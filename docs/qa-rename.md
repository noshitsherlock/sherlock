# Independent QA: NoShitSherlock rename

Date: 2026-11-24. Scope: user-approved app name NoShitSherlock, CLI sherlock, product directory products/noshitsherlock. Reviewer is separate from implementation. Historical research, QA commands, artifacts and hashes retain the original names as actual evidence.

## Static inspection

- Product directory physically moved; old products/what-is-running is absent.
- Cargo package/library is noshitsherlock, with explicit binary target sherlock and src/main.rs path. Integration tests resolve CARGO_BIN_EXE_sherlock.
- Source, tests and runnable QA/build scripts use the new app/CLI/debug-variable names. Maintained instructions use the new commands and folders; the README’s deliberate “Formerly WhatIsRunning” note identifies the rename rather than an old command.
- GUI title and app ID, terminal branding/examples, bundle name/plist/icon and launch script consistently use the requested new identities.
- Build script preserves staged-inode executable replacement used to avoid macOS cached signature rejection.

## Runtime verification

Final release and bundled executable SHA256: `5b6d562eb75b633c496aa76d931bea4ac3065266113b1902d61785f163e794dd`. CLI reports `sherlock 0.2.2`. Twelve independent read-only checks passed; raw observations are retained in [runtime checks](qa-rename-runtime.json).

Actual execution: Python subprocesses invoked `target/release/sherlock --version`, `--help`, default `list --search ... --json`, and grouped `list --group project --tree --runtime unknown --kind server --json`. Version/help contain the new identities; JSON parses without styling and retains expected schema. Python plist inspection verified bundle name/display name `NoShitSherlock`, ID `local.noshitsherlock`, version `0.2.2`, executable/icon existence and renamed launcher command. Confirmed identical release/bundled CLI bytes, absent old product folder, absent old bundle and absent old top-level release export.

Launched `dist/NoShitSherlock.app/Contents/MacOS/launch` from the renamed product folder. The process stayed alive; CoreGraphics enumeration found a visible layer-zero native window titled `NoShitSherlock`, bounds 1120×772 including chrome. Captured [native window](rename-native.png), visually inspected title/header branding and found no clipping or overlap. The QA-owned process was terminated/reaped afterward; existing user processes were not selected or stopped. Exact window data: [native checks](qa-rename-native.json).

Both reusable Python QA scripts parsed successfully with Python AST and their default CLI paths point to `target/debug/sherlock`. Their destructive fixture flows were not repeated for this rename; prior actual-process evidence stays historical. Coordinator separately reports all 33 application tests, formatting and all-target Clippy passed; those are coordinator evidence rather than an additional independent run here.

No blocking rename finding remains in the inspected scope.

## Limits

No global installation, push/merge/deployment, distribution signing/notarization, Linux runtime or OS-level Accessibility automation is part of this rename verification. Naming availability/trademark clearance is not inferred from implementation. This native check establishes launch/rendering and brand fit, not OS-level mouse/keyboard automation. No new process-safety behavior is claimed.
