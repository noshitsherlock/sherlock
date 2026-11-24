---
artifact: evidence-log
stage: discovery
role: product-lead
---

# Evidence log: WhatIsRunning

## Sources

Reviewed 2026-11-23. Web documentation establishes published capabilities, not verified runtime behavior. Search snippets sometimes contained older naming; prefer the opened first-party pages.

| id | What it shows | Source | Date | Strength | Reachable by |
|---|---|---|---|---|---|
| E1 | Portlivo advertises a Mac GUI, project context and terminal access | https://portlivo.com/ | 2026-11-23 | reported, publisher | Public web |
| E2 | CLI lists and stops servers independently of the GUI; trial/license applies. Current page calls the command portlivo; older indexed results say devports | https://portlivo.com/features/cli | 2026-11-23 | reported, publisher | Public web |
| E3 | Mac-only, TCP-listener discovery, agent ancestry detection, graceful stopping; seven-day trial then paid license | https://portlivo.com/faq | 2026-11-23 | reported, publisher | Public web |
| E4 | port-audit supplies terminal interaction, folder/source hints, inferred launcher ancestry and stop controls | https://github.com/hehehai/port-audit | 2026-11-23 | reported, maintainer README | Public web |
| E5 | Portsly supplies a Mac GUI with working-directory inspection and stop controls | https://github.com/ghinkle/portsly | 2026-11-23 | reported, maintainer README | Public web |
| E6 | proc documents cross-platform process inspection and control, including project context and ancestry | https://proc-cli.com/ | 2026-11-23 | reported, publisher | Public web |

## Gaps

- No alternative has been installed, executed, audited or benchmarked in this discovery pass.
- The user's problem is self-reported in the intake; it has not been independently measured. It establishes the request, not market demand.
- No evidence yet that a new product improves on these alternatives.
- TCP listeners do not establish coverage of background workers, build watchers or agent sessions without listening ports.
- Historical agent attribution after ancestry disappears is unverified. An inferred parent chain does not establish reliable ownership of every process.
- No hands-on evidence yet for process-tree shutdown, supervised respawns, permission-denied handling or PID-reuse safety.
- Publisher prices and CLI names can change. Do not treat search snippets as definitive installation instructions.

## Follow-up decision

The requester explicitly declined the paid candidate and authorized building WhatIsRunning, subsequently suggesting Rust for portability and delegating the language choice. This is direct scope authorization, not independent market research. See requirements.md, adr-001.md and qa-report.md for the resulting implementation and observed evidence.
