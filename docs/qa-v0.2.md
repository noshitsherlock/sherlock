# WhatIsRunning v0.2 independent QA

Date: 2026-11-24. Reviewer: independent QA agent. Environment: local macOS arm64. No Git repository or CI run exists for this workspace; there is no commit SHA or hosted check status to claim. Current tested debug binary SHA256: `c58e7e59d0d305a74404ffafff4dbba1489347eea0b67bc3444615567dcbc818`.

## Actual execution

Ran from `products/what-is-running/`:

```sh
python3 scripts/qa/v02-fixtures.py target/debug/whatisrunning
python3 scripts/qa/v02-protection.py target/debug/whatisrunning
```

Both exited 0. Repeated the same two commands against `dist/WhatIsRunning.app/Contents/MacOS/whatisrunning`; both exited 0 again with all 22 assertions passing. Bundled release SHA256 at execution: `84a84565da098eba5c3dab1c452bf095a720225159555e1e03a1a231f2383e2a`. These are independent live-process fixtures rather than canned lifecycle demonstrations. They created disposable Node and Python services, a package-launcher tree, nonsocket helpers, C TCP listeners, and temporary project folders. All fixture processes and temporary folders were cleaned up. No existing user processes were selected or stopped.

Detailed outputs are preserved in [qa-v0.2-results.json](qa-v0.2-results.json). The first script passed 13 assertions and the second passed 9, for 22 independent assertions.

| Acceptance condition | Observed assertion | Result |
|---|---|---|
| Project/service grouping and hierarchy | Two independent services in one project remain distinct; another project and a `.git` file worktree marker remain distinct; known npm launcher contains exactly its server and helper | Pass for CLI/core; marker fixture does not create a real Git worktree |
| Independent runtime/purpose filters | Node + server retains listening services and removes nonsocket helpers; unknown + server finds a compiled custom C listener | Pass |
| Unknown server visibility | Compiled custom server appears in the default development view, with runtime unknown | Pass |
| Exact preview, no signal | Dry run contains only the captured launcher/server/helper PIDs and leaves all alive | Pass |
| All-target membership preflight | After interactive review, fixture adds a child. Confirmation refuses the entire plan; launcher, original server/helper and new child remain alive | Pass |
| All-target identity preflight | In a two-service interactive review, the later selected fixture executes new argv under the same PID and retains its listening socket. Confirmation refuses the entire plan; the earlier target remains alive | Pass |
| Safe service stopping | Fresh review stops exact launcher/server/helper membership, reports every target and preserves independent same-project services plus another project | Pass |
| Safe project stopping | Project preview/execution includes eligible listening services, excludes unrelated projects and ordinary nonsocket jobs, and leaves controls alive | Pass |
| Protected categories | Compiled binaries named codex/postgres are classified as own-process agent/database roles, excluded from project stop, and explicit protected service bulk stop refuses | Pass for observed role evidence; these are simulated roles, not real agent/database engines |
| Multiple services | Fresh two-service stop exits both selected listeners; protected agent/database fixture listeners survive | Pass |
| GUI group/filter/review controls | Source inspected; coordinator owns event tests and native captures | See implementation findings and delivery evidence; not independently OS-automated |

## Findings sent to implementation

| Before | Requested correction | Why |
|---|---|---|
| Compact grouped view omitted scope controls | Shared/compact Development, Listening and All controls | Users need all supported scopes at the minimum window size. Source subsequently contains compact scope ComboBox |
| Members sorted only by depth then PID | Contiguous parent-child traversal or ancestor-path sorting | A grandchild under one branch could appear below an unrelated sibling and imply a false parent |
| Service selection uses Checkbox::without_text | Accessible name containing service name and PID | An unlabeled checkbox cannot explain its target to assistive technology |

A final functional source review also found that displayed service-context helpers could lose inspector selection next frame when they did not match the active filter; this was sent to the coordinator for a narrow selection-validity correction.

The three listed corrections were subsequently confirmed by independent source inspection: compact scope ComboBox, ancestor-PID-path member sorting, and checkbox WidgetInfo with service name/PID. This preserves the original findings. Event/native behavior remains the separate coordinator evidence.

## Security review and limits

- Signal selection: pass in fixture tests. Bulk execution uses exact captured PIDs and identity checks; it does not send OS process-group signals or terminate by folder/name.
- Authorization boundaries: pass in observed fixtures. Same-folder grouping does not select unrelated services automatically. Own-process agent/database evidence blocks bulk selection. Existing explicit single-PID stop remains separate.
- Staleness: pass for observed new-child and changed-exec cases. Entire-plan preflight precedes the first signal. Ordinary Unix inspection/signaling races remain; this is not an atomic transaction and has no rollback.
- Force behavior: source shows SIGKILL only when force is explicitly selected. These independent destructive checks used SIGTERM. Partial per-target outcomes remain possible; no automatic escalation is claimed.
- Data/credentials/network service: no accounts, credential storage or external application writes were introduced by these checks. Test TCP sockets bound loopback only. The observer still necessarily reads command lines and working folders; they can contain local sensitive data.
- Other ownership: tests selected only children owned by this fixture. Cross-user and elevated privilege runtime behavior was not exercised by these scripts; shared guard behavior remains covered by implementation tests/source inspection.
- Native GUI: these scripts do not establish OS Accessibility automation or visual correctness. GUI event tests/native screenshots are separate coordinator evidence.
- Platforms: no Linux runtime, Windows, remote host, UDP, container namespace, root-owned service or production-scale process load verification is claimed.
- Worktrees: filesystem `.git` file/directory boundaries were exercised. Git itself was not invoked and no real worktree checkout was created.


## Coordinator final correction and artifact identity

After the independently tested release, the coordinator fixed displayed-context helper selection: grouped mode now accepts selection of every member in a displayed service, even if that helper does not itself match runtime/purpose/scope. The new regression `grouped_filtered_helper_remains_inspectable` passes and verifies selection also clears when the whole service is filtered out. This is coordinator evidence, not an additional independent execution claim. Final GUI-only rebuilt CLI/bundle hash: `e842058b4e5ba8970291aa17deb7b8a11cbebca5acecee0fe0f684b13d2b57db`. The 22 destructive fixture checks were not repeated after this GUI-only correction. Their actual tested artifact remains recorded above.
