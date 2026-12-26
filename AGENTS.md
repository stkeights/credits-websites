# xcr-websites

> Static public websites (`xcr-credits.com`, `.org`, `.dev`, `.net`), brand kit, and zero-dependency Rust/shell assembly & CSP lint tooling for Credits (`XCR`).

- **Stack:** Static HTML/CSS/JS, Cloudflare Workers static hosting, Rust 2024 site builder/linter (`scripts/dev-site.rs`), Bash/Perl build scripts
- **Single Source of Truth:** This file and `.agents/` govern all coding agents. Check `.agents/handoff.md` (if present) and any local `AGENTS.md` in subdirectories you touch.

## Commands

| Task | Command |
| :--- | :--- |
| Install | `No package install required (zero-dependency static assets + rustc)` |
| Dev | `rustc --edition 2024 -O scripts/dev-site.rs -o target/dev-site && ./target/dev-site serve 8000` |
| Single Test | `./target/dev-site lint web/org` |
| Affected / Package Test | `./target/dev-site lint web/org && ./target/dev-site lint web/dev` |
| Full Test | `bash scripts/build-sites.sh` |
| Lint / Format | `rustc --edition 2024 -O scripts/dev-site.rs -o target/dev-site && ./target/dev-site lint web/org && ./target/dev-site lint web/dev` |
| Typecheck | `rustc --edition 2024 -O scripts/dev-site.rs -o target/dev-site` |
| Build | `bash scripts/build-sites.sh` |

## Boundaries

| Policy | Scope |
| :--- | :--- |
| **Do freely** | Read code, trace callers/graphs, run local tests/linters/builds, make focused edits on a feature branch, and execute approved plans continuously to completion without pausing between subtasks (recording reversible `[ASSUMPTION]` defaults for optional user override instead of stalling). |
| **Ask first** | *(Unless already covered by an approved plan)* Add/upgrade dependencies, alter public APIs or DB schemas, rename/delete shared modules, change CI/infra, edit `AGENTS.md` or `.agents/`, merge PRs, or do broad refactors. |
| **Never do** | Push directly to `main`, pass `--no-verify`, force-push shared branches, commit secrets/env files, run unapproved destructive resets (`reset --hard`, `DROP`), weaken checks/characterization tests, imitate quarantined legacy code, or guess past 2 failed bug hypotheses. |

## Task-Tier Routing

| Tier | Scope | Required Rigor |
| :--- | :--- | :--- |
| **Tier 1** | Localized fix / 1–2 files | Edit directly, run single test + lint, atomic commit, report concisely. No ceremony. |
| **Tier 2** | Multi-file feature or refactor | Brief plan + blast-radius check (`plan-and-verify` / `safe-refactor`), affected suite, `sync-docs` if public surface changed, fresh-context diff review, Draft PR. |
| **Tier 3** | Schema, auth, infra, architecture | Explicit approval upfront, full suite, `sync-docs`, fresh-context verifier, Draft PR, log ADR (`record-decision`). |

## Canonical Examples vs. Legacy Quarantine

| Pattern | Canonical Reference (Mirror This) |
| :--- | :--- |
| Multi-site static assembler & CSP headers | [`build-sites.sh`](./scripts/build-sites.sh) |
| Zero-dep HTML linter & dev-site builder | [`dev-site.rs`](./scripts/dev-site.rs) |
| Network explorer snapshot feed | [`data.js`](./web/net/assets/data.js) |

- **Legacy Quarantine (Do Not Imitate):** Links to deleted standalone repos (`xcr-console`, `xcr-keys`, `xcr-desktop`, `xcr-mobile`, `xcr-ui`, `xcr-web-wallet`, `xcr-gateway`, `xcr-explorer`, `xcr-evm-swaps`), moving-branch download URLs (`/main/` or `/releases/latest/download/`), and inline scripts/styles violating strict zero-`unsafe-inline` CSP.

## Known Landmines & Non-Obvious Rules

- **Strict Zero-Inline CSP:** Every site enforces `Content-Security-Policy` with zero `'unsafe-inline'` (except scoped `/rustdoc/crates/*`). Keep `<meta>` CSP tags in lockstep with `scripts/build-sites.sh` `_headers`.
- **Explorer Snapshot URL:** `web/net/assets/data.js` `SNAPSHOT_URL` must match `https://raw.githubusercontent.com/xcr-org/xcr-services/*` validated by `scripts/build-sites.sh` and `web/net/*/index.html` CSP `connect-src`.
- **Source vs. Generated HTML:** Keep source templates (`web/com/src/`, `web/org/src/`) in sync with generated HTML pages (`web/com/`, `web/org/`) whenever editing copy or links.

## On-Demand Context Hub

- **Rules & Skills Catalog:** [`.agents/INDEX.md`](./.agents/INDEX.md) *(skills under `.agents/skills/` are auto-discovered natively; read `INDEX.md` for all installed core, stack, and domain packs)*
- **Project Docs:** [`docs/architecture.md`](./docs/architecture.md) · [`docs/assurance-ledger.md`](./docs/assurance-ledger.md) · [`docs/decisions/`](./docs/decisions/0000-template.md)
