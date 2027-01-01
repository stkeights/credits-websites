<p align="center"><img src="assets/brand/doc-banner.jpg" alt="Credits (XCR) — shield mark over vertical ∀ cryptographic and mathematical streams" width="100%" /></p>

# Credits websites and brand kit (`xcr-websites`)

The four static websites, shared design tokens, brand kit and research reports for **Credits (`XCR`)**:

| Domain | Folder | Cloudflare Worker | Purpose |
| :--- | :--- | :--- | :--- |
| **`xcr-credits.com`** | `web/com/` | `xcr-credits-com` | Product site, downloads, safety guides and help centre |
| **`xcr-credits.org`** | `web/org/` | `xcr-credits-org` | Project overview, whitepaper, protocol specifications, governance, roadmap and brand kit |
| **`xcr-credits.dev`** | `web/dev/` | `xcr-credits-dev` | Developer guides, and CLI, RPC, HTTP and `xcr-sdk` references generated from source |
| **`xcr-credits.net`** | `web/net/` | `xcr-credits-net` | Network status, explorer, node information and release downloads |

The shared stylesheet, fonts, theme toggle and logo live in `web/shared/`. `scripts/build-sites.sh` copies them into each site's `/shared/` directory.

## Related repositories

- **[`stkeights/credits-protocol`](https://github.com/stkeights/credits-protocol):** the deterministic consensus, cryptography, zero-knowledge, ledger and contract rules workspace (14 protocol crates with zero third-party Rust dependencies and zero network sockets).
- **[`stkeights/credits`](https://github.com/stkeights/credits):** the zero-dependency Rust runtime (`core/`), networking, storage, wallet, SDK, CLI (`xcr-cli`), **Credits Console** (`core/crates/xcr-console`, unified terminal wallet, miner, daemon, and headless server with `install.sh` / `install.ps1`), and operator key ceremony CLI (`core/crates/xcr-keys`). The specifications are in [`stkeights/credits` `docs/`](https://github.com/stkeights/credits/tree/main/docs).
- **[`stkeights/credits/tree/main/apps`](https://github.com/stkeights/credits/tree/main/apps):** multi-platform end-user clients — shared design system & multi-chain wallet (`crates/xcr-ui`), windowed **Credits Desktop** (`apps/desktop`), **Credits Mobile** for Android & iOS (`apps/mobile`), and the loopback browser wallet (`apps/web-wallet`).
- **[`stkeights/credits/tree/main/services`](https://github.com/stkeights/credits/tree/main/services):** public infrastructure & chain interop — self-hosted merchant gateway (`services/gateway`), keyless network explorer & `explorer-data` snapshotter (`services/explorer`), and EVM cross-chain atomic swap contracts (`contracts/evm-swaps`).

## Build and preview

Assemble and link-check all four static sites:

```bash
bash scripts/build-sites.sh
```

Rebuild or check the generated parts of the developer site (`web/dev/`) against checkouts of `xcr-protocol`, `xcr-core` and `xcr-gateway` next to this repository (or set `XCR_PROTOCOL_DIR`, `XCR_CORE_DIR` and `XCR_GATEWAY_DIR`):

```bash
rustc --edition 2024 -O scripts/dev-site.rs -o target/dev-site
./target/dev-site build        # regenerate the CLI, RPC, HTTP and SDK reference blocks
./target/dev-site check        # fail if anything generated is out of date; run the HTML checks
./target/dev-site serve 8000   # preview at http://127.0.0.1:8000/dev/
./target/dev-site lint DIR     # the same HTML checks over every page under DIR (build-sites.sh runs it on the built org site)
```

Rebuild `web/org/`, both its hand-written pages (`web/org/src/`) and the pages generated from `stkeights/credits/docs/` plus `LICENSING.md` and `TRADEMARK.md` in `core/` (see [`web/org/README.md`](web/org/README.md)):

```bash
rustc --edition 2021 -O web/org/tools/build.rs --out-dir target/org-build
target/org-build/build
```

Rebuild the product site (`web/com/`) from `web/com/src/`:

```bash
perl web/com/tools/build.pl
perl web/com/tools/check.pl "$PWD/web/com"
```

Check the inputs of the phone apps' link files (`web/com/src/well-known.conf`) and run the generator's self-tests:

```bash
perl web/com/tools/well-known.pl check
```

`web/net/` is hand-written HTML with no build step.

[`docs/WEBSITES.md`](docs/WEBSITES.md) describes each site's job and how the sites are published (Cloudflare Workers Builds, `web/wrangler/*.jsonc`). [`docs/DESIGN.md`](docs/DESIGN.md) is the visual guide.

### Keeping the sites in step with the code

The `Websites` workflow checks out `xcr-protocol`, `xcr-core` and `xcr-gateway` and fails if `web/dev/` or `web/org/` is out of date with the Rust sources and specifications:
- Adding a public module in `xcr-sdk` requires an entry in `SDK_MODULES` in `scripts/dev-site.rs`.
- Adding a CLI subcommand or flag variable in `xcr-cli/src/main.rs` requires an entry in `CLI_DOCS` / `value_hint`.
- Adding a JSON-RPC method (`crates/xcr-http-kit/src/jsonrpc.rs`) or HTTP route (`crates/xcr-gateway/src/headless_gateway.rs`) in `xcr-gateway` requires an entry in `JSONRPC_DOCS` / `HTTP_DOCS`.
- When a document in [`stkeights/credits` `docs/`](https://github.com/stkeights/credits/tree/main/docs) (`WHITEPAPER`, `CLAIMS`, `CONSENSUS_PONC`, `QUANTUM_READINESS`, `ZK_COMPLIANCE`, `UPGRADES`, `SECURITY`) or `core/`'s `LICENSING.md` or `TRADEMARK.md` changes, run `target/org-build/build` to refresh `web/org/` (`sites.yml` checks that committed `web/org/` matches those sources).

## Security & Audit Posture

Credits enforces zero third-party Rust dependencies across its shipping protocol, node, console, gateway, keys, explorer, and web-wallet workspaces, with custom hand-rolled Rust cryptography verified against official NIST, RFC, Wycheproof, Miden, differential, fuzz, and formal verification suites. No independent third-party security audit has been completed prior to Mainnet launch; a formal audit of `xcr-protocol` and `xcr-core` is planned post-launch. See [`stkeights/credits/blob/main/docs/SECURITY.md`](https://github.com/stkeights/credits/blob/main/docs/SECURITY.md) for the full threat model, known limitations, and private vulnerability reporting instructions.

## Contributing

Pull requests are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md) and the project's [governance and release process](https://github.com/stkeights/credits/blob/main/docs/GOVERNANCE.md). Please report security issues privately through [GitHub Security Advisories](https://github.com/stkeights/credits/security/advisories/new).

## Licence

Licensed under **Apache-2.0** ([`LICENSE`](LICENSE)); brand assets are governed by [`TRADEMARK.md`](TRADEMARK.md).
