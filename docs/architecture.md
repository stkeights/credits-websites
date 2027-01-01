# Architecture Overview — credits-websites

> Keep this document concise and high-signal so any engineer or coding agent can understand the system in one read. Update it when boundaries or data flows change.

## System Summary

Tier-5 static web monorepo hosting four independent domains (`web/com`, `web/org`, `web/dev`, `web/net`) plus shared styling/fonts (`web/shared`) assembled into `target/sites/` with strict security headers.

## Components & Boundaries

| Component | Location | Responsibility |
| :--- | :--- | :--- |
| _TBD_ | _TBD_ | _Populate as core modules are created._ |

## Key Invariants & Contracts

- Zero `'unsafe-inline'` scripts or styles across main pages.
- Zero moving-branch download commands (`raw.githubusercontent.com/.../main/` or `/releases/latest/download/`).
- `scripts/dev-site.rs` lint passes cleanly on `web/org` and `web/dev`.

## External Integrations & Data Stores

- _List external APIs, databases, queues, or third-party services as they are added._

## Decision History

Significant architectural choices are recorded in [`docs/decisions/`](./decisions/0000-template.md).
