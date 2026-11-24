# Success measures: NoShitSherlock

## Measures

| id | Measure | Source | Baseline | Direction | Target | By when |
|---|---|---|---|---|---|---|
| M1 | Controlled servers and folders discovered | Integration fixture report | No product | Increase | Both fixtures correct | Local handoff |
| M2 | Only selected fixture stopped | Integration fixture report | No product | Increase | Target exits; control survives | Local handoff |
| M3 | Both interfaces usable | Independent QA report | No product | Increase | CLI/GUI run with inspection, refresh, stop | Local handoff |

## How each measure could mislead

M1 synthetic fixtures do not cover every runtime. M2 cannot prove absence of all OS races or supervisor behavior. M3 launch does not prove accessibility parity or long-term reliability.

## What we are not measuring

Market demand, time saved and sustained resource savings need real usage. No fabricated customer outcomes.

## Process measurement

Record local build and independent QA evidence. No automated lifecycle or CI pass is claimed.
