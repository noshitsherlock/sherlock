# Requirements: NoShitSherlock

Authorization: user explicitly said “go ahead and build it” after rejecting paid software, then suggested Rust and delegated technology choice. This scope concretizes the original CLI/GUI request; it does not authorize release or stopping existing user processes in tests.

## Requirements

| id | Requirement | Acceptance condition | Traces to | Priority |
|---|---|---|---|---|
| R1 | Free local CLI and GUI | Both launch without license, account or backend | Updated user decision | must |
| R2 | Identify servers | Two disposable TCP servers in different folders show correct PID, port and cwd | Intake | must |
| R3 | Include non-listening jobs | A recognized runtime without a listener appears; all-process mode exposes unrecognized same-user jobs | Intake | must |
| R4 | Inspect and search | Both interfaces search; details show available command, cwd, ancestry, start time, inferred agent source or unknown | Intake | must |
| R5 | Stop deliberately | CLI confirms unless --yes; GUI confirms; selected fixture exits and control survives; force is separate | Intake | must |
| R6 | Reject unsafe/stale targets | Stop rejects self/ancestors, other-user/root processes, absent targets and mismatched snapshot identity; no automatic escalation | Safe interpretation of stop request | must |
| R7 | Refresh | CLI watch and GUI reflect new/exited fixtures; scans run off GUI thread | Intake | must |
| R8 | Portable core | Rust core has macOS/Linux port backends; actual tested systems are stated | Unix preference and Rust suggestion | must |

## Out of scope

Windows, auto-start, automatic cleanup, historical session attribution, remote machines, Docker internals, service-manager integration, restart/log capture, signing/notarization and distribution are deferred. A supervisor can respawn a stopped PID.

## Constraints

No paid dependencies, telemetry, shell interpolation or privileged helpers. Test termination only on disposable fixtures. Preserve other products and keep Paperclip stopped.

## Open questions

Classification is heuristic; all-process mode is the escape hatch. Attribution can disappear with ancestry. Linux runtime verification depends on runner availability.


## Version 0.2 approved scope

The user authorized project/service grouping, process hierarchy, independent runtime/purpose filters and reviewed multi-service/project stopping. Acceptance conditions and stop boundaries are in [v0.2 plan](v0.2-plan.md). This supersedes the earlier deferral of bulk/tree stopping. Each service stop is an explicit captured PID set, validated against fresh identities and memberships; visual project grouping alone is insufficient. Agents, databases and ambiguous shared infrastructure are excluded from bulk plans.
