# Agent Rules & Skills Index

> Load only the rules and skills relevant to your current task. Keep root `AGENTS.md` strictly under 100 lines by registering all stack packs, domain packs, and new skills here instead of inline in `AGENTS.md`. Enforce zero-token mechanical checks in [`.agents/fitness.json`](./fitness.json), per-repo autonomy & command-family allowlists in `.agents/interlinked.toml`, deterministic lifecycle hooks in [`.agents/hooks.json`](./hooks.json), and ruled-out experiments in [`docs/decisions/TOMBSTONES.md`](../docs/decisions/TOMBSTONES.md).

## Core Rules (`.agents/rules/`)

- [`engineering.md`](./rules/engineering.md) — Deep modules, Functional Core / Imperative Shell, Rule of Three vs. knowledge-DRY, build-vs-buy minimalism, & fitness functions.
- [`agent-legibility.md`](./rules/agent-legibility.md) — The 7 Laws of Dual-Sympathy (Human + Agent) Code: LoB, literal grep-ability, inverted-pyramid files, & token efficiency.
- [`verification.md`](./rules/verification.md) — Evidence-based completion, `Single → Affected → Full` test progression, immutable characterization tests, and 2-hypothesis stop rule.
- [`security.md`](./rules/security.md) — OWASP ASVS 5.0 / NIST SSDF / CWE Top 25 defaults: boundary parsing, deny-by-default auth, resource bounds, and secrets hygiene.
- [`git-workflow.md`](./rules/git-workflow.md) — Protected `main`, worktrees, parallel ownership, atomic commits, zero AI co-author trailers, `.git-blame-ignore-revs`, & Draft PRs.
- [`documentation.md`](./rules/documentation.md) — Diátaxis separation, Google Style Guide voice, cognitive ergonomics, and same-PR code-to-docs parity.

## Core On-Demand Skills (`.agents/skills/`)

| Skill | When to Use |
| :--- | :--- |
| [`orient-codebase`](./skills/orient-codebase/SKILL.md) | Short cold-start orientation: handoff, lockfile posture, INDEX as catalog, then the active slice. |
| [`spec-feature`](./skills/spec-feature/SKILL.md) | Lean 1-page Given/When/Then spec and non-goals before ambiguous or Tier 3 builds. |
| [`threat-model`](./skills/threat-model/SKILL.md) | Shift-left STRIDE/LINDDUN and attack-tree modeling across trust boundaries, authz, keys, and Lethal Trifecta. |
| [`plan-and-verify`](./skills/plan-and-verify/SKILL.md) | Tier 2/3 spine: blast radius, plan, implement, verify, and evidence. |
| [`agent-orchestration`](./skills/agent-orchestration/SKILL.md) | Opt-in fan-out for disjoint shards: leases, workers, and fan-in. |
| [`review-change`](./skills/review-change/SKILL.md) | Diff or PR review for spec fit, risk, tests, and docs; no drive-by rewrites. |
| [`safe-refactor`](./skills/safe-refactor/SKILL.md) | Legacy/brownfield refactors: characterization tests, impact map, Strangler Fig slices. |
| [`systematic-debug`](./skills/systematic-debug/SKILL.md) | Root-cause debugging for unclear bugs or failures surviving 2 hypotheses. |
| [`convergent-audit`](./skills/convergent-audit/SKILL.md) | Bounded security and fault audit with deterministic gate, retraction pass, and sign-off. |
| [`performance-audit`](./skills/performance-audit/SKILL.md) | Measure-first optimization: USE, open-loop latency, Roofline, then a focused change. |
| [`git-pr-workflow`](./skills/git-pr-workflow/SKILL.md) | Atomic commits, small-batch PRs, stacking, and Draft PRs. |
| [`sync-docs`](./skills/sync-docs/SKILL.md) | Same-PR code-to-docs parity, Diátaxis authoring, and doctest/link verification. |
| [`compound-and-prune`](./skills/compound-and-prune/SKILL.md) | After bugs or repeated mistakes: tag escapes and graduate rules to fitness checks. |
| [`garbage-collect`](./skills/garbage-collect/SKILL.md) | Periodic entropy sweeps via `interlinked doctor`, retiring expired landmines and dead links. |
| [`audit-context`](./skills/audit-context/SKILL.md) | Drift, link, command, and token-budget audit of agent instructions. |
| [`session-handoff`](./skills/session-handoff/SKILL.md) | Compact gitignored `.agents/handoff.md` before context rot or tool switches. |
| [`record-decision`](./skills/record-decision/SKILL.md) | Concise ADRs in `docs/decisions/`, or tombstones for rolled-back experiments. |

## Installed Stack & Domain Packs

<!-- Appended during bootstrap or incremental pack installation. -->
- Stack Rule: [`rust.md`](./rules/rust.md) — Rust deterministic gates (Clippy, Miri, cargo-audit), unsafe/panic kill-list, fitness functions, and fuzz/PBT standards.
- Stack Skill: [`unsafe-review`](./skills/unsafe-review/SKILL.md) — Review Rust unsafe and FFI for SAFETY proofs, aliasing, layout, and Miri.
- Stack Rule: [`shell-and-automation.md`](./rules/shell-and-automation.md) — Shell, PowerShell, Make/Just, and GitHub Actions gates (`shellcheck`, `shfmt`, `PSScriptAnalyzer`, `actionlint`) and injection/quoting/strict-mode kill-list.
- Rule: [`web-engineering.md`](./rules/web-engineering.md) — Progressive enhancement, rendering modes, CSP/HSTS/CORS security, caching/assets, & technical SEO.
- Skill: [`web-audit`](./skills/web-audit/SKILL.md) — Convergent web platform audit (security headers, caching, bundles, media, SEO, & resilience).
- Skill: [`web-implement`](./skills/web-implement/SKILL.md) — Implement and verify web changes with platform HTML, headers, caching, and browser checks.
- Rule: [`ui-engineering.md`](./rules/ui-engineering.md) — HCI craft, 3-tier design tokens, semantic HTML, WCAG 2.2 AA, 5 UI states, & rendering budgets.
- Skill: [`ui-audit`](./skills/ui-audit/SKILL.md) — Convergent UI quality audit (axe-core, keyboard Tab/Esc test, 5 states, tokens, & CWV/frame budget).
- Skill: [`ui-implement`](./skills/ui-implement/SKILL.md) — Implement and verify UI with tokens, five states, keyboard flow, and a11y-tree checks.
- Rule: [`api-design.md`](./rules/api-design.md) — RFC 9457 errors, idempotency keys, cursor pagination, response caps, & ergonomic CLIs.
- Skill: [`contract-and-compat`](./skills/contract-and-compat/SKILL.md) — Audit API/CLI/wire/SDK contracts for RFC 9457 uniformity, idempotency, schema diffs, & `N`/`N-1` wire compatibility.
- Rule: [`testing-architecture.md`](./rules/testing-architecture.md) — Anti-theater testing, Red-Green TDD, deterministic fakes, and 4-quadrant coverage.
- Skill: [`mutation-tdd`](./skills/mutation-tdd/SKILL.md) — Prove test teeth via Red-Green spec tests, mutation testing, and property/oracle checks.
- Rule: [`architecture-health.md`](./rules/architecture-health.md) — Deep modules, Parnas file splitting, pattern selection, & Day-1 Quality Ratchets.
- Skill: [`architecture-review`](./skills/architecture-review/SKILL.md) — Objective codebase health audit (complexity, duplication, dead code, layer boundaries).
- Skill: [`design-and-modularize`](./skills/design-and-modularize/SKILL.md) — Pattern Selection Matrix & Parnas/Connascence file-splitting criteria.
