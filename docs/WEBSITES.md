<p align="center"><img src="../assets/brand/doc-banner.jpg" alt="Credits (XCR) — shield mark over vertical ∀ cryptographic and mathematical streams" width="100%" /></p>

# Credits websites

Credits has four domains, each with one job. They share one look (see [`DESIGN.md`](DESIGN.md)) and one stylesheet, and link to each other from the same header and footer, so a visitor always knows which site they're on and where to go next.

| Domain | Who it's for | Job |
|---|---|---|
| **xcr-credits.com** | Everyday people | What Credits is, why it's safe, download the apps, get help |
| **xcr-credits.org** | Everyone who wants to know the project | Whitepaper, how it works, privacy, safety, governance and upgrades, roadmap, security, licence, brand |
| **xcr-credits.dev** | Developers and merchants | Quick start, CLI, SDK and RPC reference, accepting payments, running a node |
| **xcr-credits.net** | Node operators and the curious | Block explorer, live aggregate network status, node participation guides, node releases |

## Shared rules

- **Static and private.** Plain HTML and CSS with a little vanilla JavaScript where needed. No trackers, analytics, cookies, third-party scripts or third-party fonts. Inter and JetBrains Mono are self-hosted. A strict Content-Security-Policy (`default-src 'self'`).
- **One stylesheet.** `web/shared/credits.css` holds the tokens and components from `DESIGN.md`; each site adds only its own layout. Fonts, the logo and icons live in `web/shared/` and are copied into each site when it's built for deployment (see Publishing).
- **Shared header and footer.** Header: logo, the site's own sections, a "Credits sites" switcher (Product · Project · Developers · Network) and the primary action for that site. Footer: the four sites, licence, security contact, brand.
- **Fast.** Each page under 200 KB before images; images in AVIF/WebP with explicit sizes; no layout shift.
- **Accessible.** WCAG 2.2 AA (see `DESIGN.md` §11); works without JavaScript except the live explorer.
- **Light and dark.** Smoked Gunmetal (dark) is the canonical first-visit default on all four websites, with a 44 × 44 toggle to switch to Mist Pewter (light) remembered per visitor and synchronized across `xcr-credits.{com,org,dev,net}` without cookies (`localStorage` + URL-fragment handoff). Pages that run ambient background motion (`.org`, `.dev`, `.net`) include a persistent 44 × 44 **Pause / Play ambient motion** control (WCAG 2.2.2) and a live `prefers-reduced-motion` listener; consumer-facing `xcr-credits.com` keeps ambient motion off by default (`data-ambient="off"`).
- **Honest.** Mainnet launches on **1 January 2027 at 00:00 UTC** (`2027-01-01T00:00:00Z`). Until then, anything live is labelled "Practice network". Only claim what the code on `main` does. No price predictions, returns or investment language anywhere.

## Layout of the repository

```
web/
  shared/        credits.css, theme.js, fonts/, logo files, header/footer snippets
  com/           xcr-credits.com
  org/           xcr-credits.org
  dev/           xcr-credits.dev
  net/           xcr-credits.net
```

## xcr-credits.com: the product

Primary action: **Get Credits** (download).

- **Home:** hero on the brand gradient ("Digital cash that's private, instant and yours"), the apps with real screenshots, what you can do (send and receive, swap, earn with your computer, the Safety Vault, pay and get paid, do things together), safety in plain words, a short "how it works", download again.
- **Download:** at launch, instructions to build **Credits Console** (`xcr-console`: unified terminal wallet, miner and server node) and the command-line tools (`xcr-cli`) from source on Linux and Windows, with release-verification steps and the staged release order that follows: Credits Desktop (Linux first, then Windows), Android, and finally Mac, iPhone and iPad together.
- **Features:** one page per home in the app (Pay, Trade, Grow, Together, Ownership, Family and recovery, Security), written for people, not engineers. A feature that exists only in the command line or SDK is not described as an app feature.
- **Help centre:** getting started, backing up and restoring, fees, safety and scams, troubleshooting, contact.
- **Safety:** how the Safety Vault, review sheets and cancellable sends protect you; how to spot scams.

## xcr-credits.org: the project

Primary action: **Read the whitepaper**.

- **Home:** what Credits is trying to do and the principles behind it; the current status; links to the other three sites.
- **Whitepaper** and **How it works** (consensus, privacy, quantum readiness), from `docs/WHITEPAPER.md`, `docs/CONSENSUS_PONC.md`, `docs/ZK_COMPLIANCE.md` and `docs/QUANTUM_READINESS.md` in [`xcr-org/.github`](https://github.com/xcr-org/.github/tree/main/docs).
- **Privacy** and **Safety** in plain words.
- **Upgrades and governance**, from `docs/UPGRADES.md` in the document library.
- **Roadmap and status.**
- **Security:** how to report a vulnerability, from `docs/SECURITY.md` in the document library.
- **Licence and trademark**, from `LICENSING.md` and `TRADEMARK.md`.
- **Brand kit:** logo files (`credits-mark.svg`, optical small cut `credits-mark-small.svg`, horizontal and stacked SVG lockups `credits-wordmark-horizontal.svg` / `credits-wordmark-stacked.svg`, `credit-symbol.svg`), downloadable W3C Design Tokens (`tokens.json`), colours, usage rules.

## xcr-credits.dev: developers

Primary action: **Start building**.

- **Home:** three paths: accept payments, build with the SDK, run a node.
- **Quick start:** install, create a practice wallet, send a first payment, in under ten minutes.
- **Accept payments:** pay buttons, invoices priced in dollars or euros and paid in XCR, payment requests (`xcr:` links and QR), merchant reports.
- **How it works** and **Building safely** for developers.
- **SDK reference** (`xcr-sdk`), **RPC reference** (the gateway's JSON-RPC and HTTP API), **CLI reference** (`xcr-cli`), generated from the code by `scripts/dev-site.rs`.
- **Rustdoc API** (`web/dev/rustdoc/`): full `cargo doc --no-deps` output across all ten Rust repositories (generated by `scripts/build-rustdoc.sh` / `scripts/build-rustdoc.ps1`), with a strict-CSP landing index and a scoped `_headers` policy for `/rustdoc/crates/*`.
- **Codebase maps** (`web/dev/maps/`): interactive, strict-CSP architecture and dependency maps of `xcr-protocol`, `xcr-core`, and `xcr-console` compiled from real `Cargo.toml` and `src/` files into validated JSON IR by `scripts/arch-map.rs`.
- **Run a node:** requirements, install, configure, upgrade (links to `.net` for releases and status).
- Code blocks with copy buttons, a sidebar table of contents and search over the docs.

## xcr-credits.net: the network

Primary action: **Explore the network**.

- **Home:** live stat tiles from the network snapshot (latest epoch, confirmed transactions, supply, burned fees, consensus sync state, ledger state root) and network health.
- **Explorer:** network totals and the latest epoch. Lookups by transaction, address or `@handle` need a public gateway and are labelled as not available until one exists.
- **Status:** aggregate network health, latest epoch, confirmed transactions, supply, burned fees, consensus sync state and ledger state root from the snapshot.
- **Validators and nodes:** how nodes participate and how to run a node (individual validator IP addresses are not published).
- **Releases:** node and CLI releases with checksums, and how each release is signed.

The site reads the `explorer.json` snapshot that `xcr-explorer` publishes about every 30 minutes; it switches to a public gateway when one exists. `web/net/README.md` lists what the network doesn't publish yet.

## Publishing

The four sites are hosted on Cloudflare as static-asset Workers, one per domain. This repository is **private** (`xcr-org/xcr-websites`). Cloudflare's GitHub App `cloudflare-workers-and-pages` is installed on the organisation with access to every repository, including private ones. Each Worker project has to be connected to `xcr-org/xcr-websites` (the old public name `xcr-web` does not resolve). Workers Builds clones only this repository and runs the build below; it does not clone the other private repositories.

- **Build.** `scripts/build-sites.sh <tld>` copies `web/<tld>/` to `target/sites/<tld>/`, adds `web/shared/` as `shared/`, leaves out source-only files (READMEs and each site's `src/` and `tools/`), and writes a `_headers` file with the security headers sent with every response: the site's full Content-Security-Policy (everything from the site itself, no inline script or style, no plugins, no framing; `xcr-credits.net` may also fetch the one network snapshot file named in `web/net/assets/data.js`, and nothing else), HTTPS only, no MIME sniffing, no referrer, and no camera, microphone, location, payment or sensor access. Pages keep the same policy in a `<meta>` tag for hosts that don't read `_headers`; a browser enforces both, so a new kind of resource has to be allowed in both places. It then checks that every internal link resolves the way a browser will resolve it on the live domain, and fails if one doesn't. Run it locally with `bash scripts/build-sites.sh` (all four) or name sites.
- **App links on xcr-credits.com.** Credits tags and QR codes carry `https://xcr-credits.com/pay#<payment request>`. The `/pay/` page (`web/com/src/pay.html`, `web/com/pay.js`) shows the request from the part after `#`, which browsers never send to the server, so it reaches no log and the page sends nothing anywhere. For the phone apps to open these links themselves, the site serves `/.well-known/apple-app-site-association` (iPhone, needs the Apple Team ID) and `/.well-known/assetlinks.json` (Android, needs the SHA-256 fingerprint of the release signing key). Both are generated at build time by `web/com/tools/well-known.pl` from the inputs in `web/com/src/well-known.conf`; while an input is empty its file is left out of the site with a notice, and a malformed or placeholder-looking input, or a hand-copied file, stops the build. `perl web/com/tools/well-known.pl check` validates the inputs and runs the generator's self-tests.
- **Publish.** `web/wrangler/<tld>.jsonc` tells Cloudflare the Worker's name (`xcr-credits-<tld>`) and to serve `target/sites/<tld>` as static files.
- **Check and publish.** `.github/workflows/sites.yml` builds and link-checks all four, then deploys each Worker with `wrangler deploy` when `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` are set on this private repository. A push to `main` that changes `web/` or `scripts/build-sites.sh` runs that deploy. The token needs permission to edit Workers scripts for the account. It also rebuilds `web/org` from `.github` + `xcr-core` and checks `web/dev` against `xcr-protocol`, `xcr-core`, and `xcr-gateway`, failing if the committed pages differ (`verify-dev-reference` gates `publish`). That drift check needs `XCR_ORG_CHECKOUT_TOKEN` (read access to `xcr-protocol`, `xcr-core`, `xcr-gateway`, and `.github`). The org site's HTML check needs a Rust compiler (`1.100.0`), which Cloudflare's build image lacks, so `build-sites.sh` skips it there with a notice; `sites.yml` requires it (`XCR_REQUIRE_HTML_CHECK=1`).

Setting up a site in the Cloudflare dashboard (once per domain; the domains are registered with Cloudflare, so their DNS is already there):

1. Workers & Pages → Create → Continue with GitHub → `xcr-org` / `xcr-websites`. The repository is private; the Cloudflare GitHub App must stay allowed to read it (organisation installation, all repositories). If a project still names `xcr-web`, open its Settings → Builds → reconnect the Git repository to `xcr-websites`.
2. Project name: `xcr-credits-<tld>` (it must match `name` in `web/wrangler/<tld>.jsonc`).
3. Build command: `bash scripts/build-sites.sh <tld>`.
4. Deploy command: `npx wrangler deploy --config web/wrangler/<tld>.jsonc`.
5. Preview command: `npx wrangler versions upload --config web/wrangler/<tld>.jsonc`.
6. Advanced settings → Build watch paths: include `web/*` and `scripts/build-sites.sh`, so changes elsewhere in the repository don't rebuild the sites.
7. After the first deploy: the Worker's Settings → Domains & Routes → Add → Custom domain → `xcr-credits.<tld>` (and `www.xcr-credits.<tld>` if wanted). Cloudflare creates the DNS record and HTTPS certificate. If it reports an existing record, delete the placeholder A/AAAA/CNAME record for the bare domain under the domain's DNS settings and try again.
