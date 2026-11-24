# Framework feedback from NoShitSherlock

2026-11-24. The user asked that ongoing product development also contribute to the shared software-building framework.

## Contributed now

**Implemented documentation:** workspace AGENTS.md and TEAM.md now make product-to-framework feedback a standing delivery responsibility. Shared `product-realization-system/docs/product-feedback.md` records the contribution loop and reusable verification lessons; linked from the framework README. This is durable workflow guidance, not newly implemented automation.

## Evidence and remaining gaps

| Observation | Evidence | Status / acceptance condition |
| --- | --- | --- |
| A valid build and on-disk signature check missed a packaged native launch failure | qa-gui-refine.md: macOS signature-cache termination and staged-inode bundle correction | Observed reusable verification lesson contributed to shared guidance. Native launch automation remains product harness work, not a new shared runner |
| Renaming required coordinated package/bin, app metadata, launcher, docs, tests and physical folder changes | qa-rename.md and rename-plan.md | Observed; shared rename verification guidance added. A future automated rename check should detect an intentionally stale command/path and report the actual packaged artifact |
| Product delivery still required manual coordination, targeted fixture orchestration and handoff updates | handoff.md, qa-v0.2.md, qa-gui-refine.md and qa-rename.md | Observed automation gap. A scoped integration must drive a real product slice through the existing work coordinator, execute actual product checks, obtain independent QA, preserve evidence and stop at declared authorization boundaries without canned sample documents |

No framework executable code or automated coordinator run was changed/executed in this contribution. No passing automation claim is made. Keep future framework improvements tied to actual product evidence and scoped acceptance conditions.
