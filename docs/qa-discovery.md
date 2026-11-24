# Independent QA: WhatIsRunning discovery

Date: 2026-11-23. Reviewer: separate QA agent. Documentation review only; no installation or runtime checks.

## Verdict

Existing software closely matches the requested macOS use case. Evaluate an existing product before building. This is not a product test pass.

## Documented fit

Portlivo's first-party pages describe GUI and CLI access, project folders, command/PID/uptime, stop controls and recognition of Claude Code/Codex servers.

Sources:

- https://portlivo.com/
- https://portlivo.com/features/cli
- https://portlivo.com/faq
- https://portlivo.com/features/ai-agents

## Findings and limitations

- TCP-listener discovery does not establish comprehensive coverage of workers, builds, watchers or agent sessions without listening ports.
- macOS 14+; Linux and other Unix platforms are not supported by this candidate.
- Attribution based on process ancestry does not establish historical attribution after ancestors exit.
- An active trial/license is required for the CLI. A seven-day trial precedes paid use.
- Current CLI documentation says portlivo; older indexed pages and the agent page still mention devports. Follow current application setup rather than copying stale snippets.
- Published safety behavior has not been exercised. No security audit, termination test or PID-reuse test was performed.

## Recommended next verification

With the selected candidate, run two disposable servers from different folders. Compare GUI and CLI results, stop one and verify that the other survives. Assess non-listening jobs separately. Record missing or incorrect attribution before considering a custom implementation.
