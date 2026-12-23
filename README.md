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

- **[`xcr-org/xcr-protocol`](https://github.com/xcr-org/xcr-protocol):** the deterministic consensus, cryptography, zero-knowledge, ledger and contract rules workspace (14 protocol crates with zero third-party Rust dependencies and zero network sockets).
- **[`xcr-org/xcr-core`](https://github.com/xcr-org/xcr-core):** the runtime, networking, storage, wallet and SDK workspace (18 crates with no third-party dependencies), the node library (`xcr-node`), the command-line wallet (`xcr-cli`) and the SDK (`xcr-sdk`). The specifications are in [`xcr-org/.github` `docs/`](https://github.com/xcr-org/.github/tree/main/docs).
- **[`xcr-org/xcr-console`](https://github.com/xcr-org/xcr-console):** **Credits Console** (`xcr-console`, 6 console crates with zero third-party dependencies): the unified cross-platform terminal wallet, miner, background daemon and headless server (`peer`, `daemon`, `genesis-status`, `compact-wal`, `repair-wal`, `self-check`), with `install.sh` and `install.ps1` source installers (replacing `xcr-tui` and `xcr-headless-node`).
- **[`xcr-org/xcr-keys`](https://github.com/xcr-org/xcr-keys):** the phrase-stretched operator and keyholder ceremony tool (`crates/xcr-operator-keys`).
- **[`xcr-org/xcr-gateway`](https://github.com/xcr-org/xcr-gateway):** the self-hosted merchant gateway workspace (5 gateway crates: `xcr-http-kit`, `xcr-tx-broadcaster`, `xcr-merchant-pos`, `xcr-http402`, `xcr-gateway`), alongside [`xcr-org/xcr-web-wallet`](https://github.com/xcr-org/xcr-web-wallet), [`xcr-org/xcr-explorer`](https://github.com/xcr-org/xcr-explorer) (whose `explorer-data` snapshot `xcr-credits.net` reads), and [`xcr-org/xcr-evm-swaps`](https://github.com/xcr-org/xcr-evm-swaps).
- **[`xcr-org/xcr-desktop`](https://github.com/xcr-org/xcr-desktop):** the windowed wallet, published after the command-line launch, Linux first and then Windows, with a gap between them. Mac is last, with iPhone and iPad.
- **[`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui):** the shared design system (`xcr-ui`) and the optional feature-gated multi-chain wallet (`xcr-multichain`).
- **[`xcr-org/xcr-mobile`](https://github.com/xcr-org/xcr-mobile):** the shared mobile app engine (`xcr-mobile`) plus the Android (`xcr-android`, published after Desktop) and iOS (`xcr-ios`, published last with Mac) platform workspaces.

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

Rebuild `web/org/`, both its hand-written pages (`web/org/src/`) and the pages generated from `xcr-org/.github/docs/` plus `LICENSING.md` and `TRADEMARK.md` in `xcr-core` (see [`web/org/README.md`](web/org/README.md)):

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
- When a document in [`xcr-org/.github` `docs/`](https://github.com/xcr-org/.github/tree/main/docs) (`WHITEPAPER`, `CLAIMS`, `CONSENSUS_PONC`, `QUANTUM_READINESS`, `ZK_COMPLIANCE`, `UPGRADES`, `SECURITY`) or `xcr-core`'s `LICENSING.md` or `TRADEMARK.md` changes, run `target/org-build/build` to refresh `web/org/` (`sites.yml` checks that committed `web/org/` matches those sources).

## Security & Audit Posture

Credits enforces zero third-party Rust dependencies across its shipping protocol, node, console, gateway, keys, explorer, and web-wallet workspaces, with custom hand-rolled Rust cryptography verified against official NIST, RFC, Wycheproof, Miden, differential, fuzz, and formal verification suites. No independent third-party security audit has been completed prior to Mainnet launch; a formal audit of `xcr-protocol` and `xcr-core` is planned post-launch. See [`xcr-org/.github/blob/main/docs/SECURITY.md`](https://github.com/xcr-org/.github/blob/main/docs/SECURITY.md) for the full threat model, known limitations, and private vulnerability reporting instructions.

## Contributing

Pull requests are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md) and the project's [governance and release process](https://github.com/xcr-org/.github/blob/main/docs/GOVERNANCE.md). Please report security issues privately through [GitHub Security Advisories](https://github.com/xcr-org/xcr-core/security/advisories/new).

## Licence

Licensed under **Apache-2.0** ([`LICENSE`](LICENSE)); brand assets are governed by [`TRADEMARK.md`](TRADEMARK.md).
