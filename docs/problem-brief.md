---
artifact: problem-brief
stage: discovery
role: product-lead
---

# Problem brief: WhatIsRunning

## The condition

The requester reports difficulty identifying development servers left running by agents, their project folders, and which processes to stop. This is an intake statement; impact and occurrence have not been measured independently.

## Who it affects, and how much

One known requester. Frequency, wasted time, resource consumption and broader demand are unknown.

## Claims

| # | Claim | Evidence |
|---|---|---|
| C1 | An existing product documents both a macOS GUI and CLI for inspecting and stopping development servers with project context | E1, E2 |
| C2 | That product also advertises recognition of agent-started servers, but is Mac-only and focused on TCP listeners | E3 |
| C3 | Open-source terminal and GUI alternatives document substantial parts of the requested workflow | E4, E5 |
| C4 | A cross-platform CLI alternative documents broader process inspection and control | E6 |

## Assumptions

| # | Assumption | What would falsify it | Cost to check |
|---|---|---|---|
| A1 | Most immediate pain comes from TCP-listening local servers | A representative unwanted process is a worker or watcher without a listener | One local inventory and user review |
| A2 | macOS-only operation is acceptable initially | Linux is required for the user's daily workflow | One scope clarification |
| A3 | Existing documented features are sufficient in practice | A controlled trial misses folders, agent servers or safe shutdown | One trial with disposable test processes |
| A4 | A paid existing tool may be acceptable | The user requires a free/open-source solution | One preference clarification; open-source alternatives already identified |

## What is already true

Portlivo is the closest documented combined GUI/CLI match. port-audit is a terminal alternative; Portsly is a GUI alternative. proc warrants evaluation if broader Unix process support matters. These are documented options, not runtime endorsements.

## Why now

The requester reports active frustration. There is no external deadline or evidence that a custom build is urgent.

## Recommendation

Stop before custom implementation and evaluate an existing product first, honoring the request to avoid duplication. Portlivo is the first candidate; port-audit and Portsly offer open-source alternatives across separate interfaces.

Reopen WhatIsRunning only after documenting a concrete unmet need, such as non-listening jobs, persistent session attribution, Linux coverage, or a free unified experience. These are possible differentiators, not established market gaps: alternatives may already cover them.

## Discovery assessment

Existing-solution comparison is supported by reachable first-party sources. Runtime suitability and customer impact remain unverified. No implementation readiness, success-measure approval, release or QA pass is claimed.

## Superseding user decision: build

After reviewing the alternatives, the requester explicitly declined paid software and instructed us to build the local product, with Rust suggested and technology choice delegated. The earlier recommendation to try Portlivo is retained as discovery history, superseded for this requester by the free/self-built constraint. Requirements, success measures and ADR 001 define the implementation that followed.
