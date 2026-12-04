# Exact TCP port filtering — NoShitSherlock

User approved 2026-11-24 for the first real product feature through the shared local coordinator. CLI only; preserve existing GUI and stop behavior.

## User value

Precisely answer what owns a TCP port. Text search currently matches commands/folders/similar numbers as well as sockets.

## Requested commands

```sh
sherlock list --port 3000
sherlock list --port 3000 --json
sherlock watch --port 3000
```

## Acceptance criteria

1. List and watch accept one optional numeric --port value in 1..=65535 and retain only processes with an observed TCP listener on exactly that port. The option selects the listening-process scope unless --all or --listeners already broadens it; custom binaries remain discoverable. Do not infer ports from command text, PID, folder or substrings.
2. Existing search, project and runtime/purpose filters continue to combine with exact-port filtering using AND. Grouped/tree output preserves established helper-context semantics; context is not a matching listener.
3. JSON retains its existing schema and contains only the matching process records in the primary processes array; existing documented grouped context fields remain context. --port without a value, nonnumeric values, 0 and values above 65535 fail clearly with a nonzero exit.
4. No matching listener uses the normal empty-state output. Default output is unchanged when --port is absent.
5. A meaningful integration fixture starts two loopback TCP servers on available OS-assigned ports, selects one by its actual port, verifies the other is excluded, and verifies both servers remain alive. Include a process carrying the requested number in text without listening on it, or equivalent meaningful exact-match regression. Watch filtering must be tested with a bounded fixture process and cleanup.
6. Existing process safety, CLI formatting and GUI tests continue to pass. Help and README explain --port. Do not change stop/signaling behavior or GUI filters.

## Scope constraints

Small product feature, not a coordinator rewrite, new daemon, GUI redesign or global installation. No remote, push, merge, deployment or feature commit. Existing local baseline was separately authorized by the user. No new dependencies unless the proposal identifies a concrete necessity. Keep credentials, private logs and approval records out of product source. Real host-observed checks and independent QA must run through the coordinator; root does not implement the feature by hand.

Prepare a bounded scope/implementation plan from the actual source. Future scope approval is an execution gate, not a reason to block preparing the proposal. Report any sandbox/tool prerequisites honestly; tests use local loopback sockets, not external services.


## Verified operator prerequisites (2026-11-24)

Local repository and baseline commit b8b4a9f were explicitly authorized and created with no remote. Codex CLI 0.172.0 is installed at /opt/homebrew/bin/codex and already logged in using ChatGPT. Rust tools are available at /Users/tommyalbinsson/.cargo/bin; use offline/locked Cargo commands.

The original network-disabled check sandbox rejected loopback bind with EPERM. The shared framework now supports explicit operator-selected --check-network loopback: managed network proxy, loopback binding enabled and empty external allowlist. The default remains no network. The mode is frozen in this run definition and approval, and role commands retain their original offline/read-only or workspace permissions.

Independent framework QA passed 30 coordinator and 21 adapter tests plus 17 actual sandbox assertions: local IPv4/IPv6 bind/listen/connect works, direct external IPv4 is denied with EPERM, a proxy-routed external request receives 403, Git metadata remains protected, and unsupported runtimes do not fall back. The operator also ran all 33 existing product tests through this exact loopback check wrapper successfully. Details are protected in .git/operator-preflight and in the shared framework's docs/loopback-check-qa.md.

The first real product lead proposal exact-port-001 was unapproved and is preserved. This run uses a fresh request/definition with the reviewed loopback prerequisite resolved. Lead/engineer/QA must distinguish their own network-disabled role commands from the coordinator's frozen host checks. Do not attempt to broaden role permissions or treat a fixture as proof of external integration. Engineering can implement and run permitted checks; the host executes socket-dependent acceptance checks under the approved loopback policy, and independent QA reviews their actual evidence.

The root operator uses delivery work for the lead proposal and subsequent gated execution, not manual feature implementation. No feature code has been changed. Future scope approval is handled by the coordinator; it is not a planning blocker. Do not start or delegate engineer/QA roles within the lead invocation.
