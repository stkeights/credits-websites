// ============================================================================================== //
//                          ..::-----::..                                                         //
//                    ..::--=============--::..                     CREDITS (XCR)                 //
//              ..::--=========================--::..               ----------------------------- //
//        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  //
//  ..::--==================-------------==================--::..                                 //
// :==================-------------------------==================:  INTEGRITY                     //
// :==============---------------------------------==============:  INNOVATION                    //
// :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           //
// :=========--------###---------------------###--------=========:                                //
// :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      //
// :=========--------#####-----------------#####--------=========:  Apache-2.0                    //
// :=================#####=================#####=================:  Copyright (c) 2026 Credits    //
// :---------======###############################======---------:                                //
// :---------======###############################======---------:  ----------------------------- //
// :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci //
// :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy //
//  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe //
//  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs //
//  :----------=============######+######=============----------:   xgdo xgfu                     //
//   :----------=============###########=============----------:    ----------------------------- //
//    :----------=============#########=============----------:                                   //
//     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  //
//      :-----------============#####============-----------:                                     //
//        :-----------===========###===========-----------:                                       //
//         :------------==========#==========------------:                                        //
//           :-------------===============-------------:                                          //
//             ::---------------=====---------------::                                            //
//                ::-------------------------------::                                             //
//                   ::-------------------------::                                                //
//                       :::---------------:::                                                    //
//                            :::::::::::                                                         //
// ============================================================================================== //

//! Builds the generated parts of xcr-credits.dev (`web/dev/`) from the source code, and serves
//! `web/` for local previews. One file, standard library only, no network.
//!
//! From the repository root (with `xcr-protocol`, `xcr-core` and `xcr-gateway` checked out
//! alongside `xcr-websites`, or `XCR_PROTOCOL_DIR`, `XCR_CORE_DIR` and `XCR_GATEWAY_DIR` set):
//!
//! ```text
//! rustc --edition 2024 -O scripts/dev-site.rs -o target/dev-site
//! target/dev-site build        # regenerate the pages' generated blocks, SDK pages, search index
//! target/dev-site check        # exit 1 if anything generated is out of date
//! target/dev-site serve 8000   # preview at http://127.0.0.1:8000/dev/
//! ```
//!
//! Hand-written pages keep their prose; the parts that must match the code are generated between
//! `<!-- gen:NAME -->` and `<!-- /gen:NAME -->` markers: the shared header, sidebar and footer,
//! and the reference tables (CLI commands and options, JSON-RPC methods, gateway endpoints, node
//! RPC messages, SDK modules and items). Plain-language descriptions live in the tables below;
//! the build fails if a command, method or endpoint in the code has none, or if one listed here
//! no longer exists, so the site can't silently drift from the code.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process;

const SITE: &str = "web/dev";
const SITE_NAME: &str = "Credits for developers";

// ---------------------------------------------------------------------------------------------
// Pages
// ---------------------------------------------------------------------------------------------

struct Page {
    /// Directory under `web/dev/` ("" for the home page).
    dir: &'static str,
    title: &'static str,
    /// Short label for the header.
    nav: &'static str,
    /// Sidebar group.
    group: &'static str,
    description: &'static str,
}

const PAGES: &[Page] = &[
    Page {
        dir: "",
        title: "Build with Credits",
        nav: "Home",
        group: "",
        description: "Accept XCR payments, build with the Credits SDK, or run a node. Guides and references that match the code.",
    },
    Page {
        dir: "how-it-works",
        title: "How it works",
        nav: "How it works",
        group: "Get started",
        description: "Pictures of how Credits fits together: accounts and addresses, a payment's path to finality, contracts, the gateway and RPC, and how upgrades start.",
    },
    Page {
        dir: "quick-start",
        title: "Quick start",
        nav: "Quick start",
        group: "Get started",
        description: "Install the Credits command-line tools, make two practice wallets and send your first payment on the practice network.",
    },
    Page {
        dir: "building-safely",
        title: "Building safely",
        nav: "Safety",
        group: "Get started",
        description: "Handling keys, quantum-safe accounts, testing on the practice network first, and reporting a vulnerability.",
    },
    Page {
        dir: "accept-payments",
        title: "Accept payments",
        nav: "Payments",
        group: "Build",
        description: "Pay buttons, payment requests and QR codes, invoices priced in dollars or euros and paid in XCR, webhooks and merchant records.",
    },
    Page {
        dir: "sdk",
        title: "SDK reference",
        nav: "Reference",
        group: "Reference",
        description: "The xcr-sdk Rust crate: modules, types and functions, generated from the source.",
    },
    Page {
        dir: "rpc",
        title: "RPC reference",
        nav: "",
        group: "Reference",
        description: "The gateway's JSON-RPC and HTTP endpoints, and the node's UDP RPC messages, generated from the source.",
    },
    Page {
        dir: "cli",
        title: "CLI reference",
        nav: "",
        group: "Reference",
        description: "Every xcr-cli command and option, generated from the source.",
    },
    Page {
        dir: "rustdoc",
        title: "Rustdoc API",
        nav: "",
        group: "Reference",
        description: "Generated cargo doc API reference for every Rust crate across all ten Credits repositories.",
    },
    Page {
        dir: "maps",
        title: "Codebase maps",
        nav: "",
        group: "Reference",
        description: "Interactive architecture and dependency maps of xcr-protocol, xcr-core, and xcr-console with post-launch boundary overlays.",
    },
    Page {
        dir: "run-a-node",
        title: "Run a node",
        nav: "Run a node",
        group: "Operate",
        description: "What a Credits node needs, and how to install, configure and upgrade it on the practice network and get ready for mainnet.",
    },
];

const SIDEBAR_GROUPS: &[&str] = &["Get started", "Build", "Reference", "Operate"];

// ---------------------------------------------------------------------------------------------
// Plain-language descriptions (the code supplies names, flags, fields and signatures)
// ---------------------------------------------------------------------------------------------

const CLI_GROUPS: &[(&str, &str, &str)] = &[
    ("wallet", "Wallet and backups", "Create, protect, back up and move a wallet file."),
    ("pay", "Send and receive", "Payments, payment requests and claim links."),
    ("records", "History, proofs and reports", "What a wallet has done, and proof of it for someone else."),
    ("private", "Private balances", "The private pools: shielding, private transfers and read-only keys."),
    ("trade", "Trade", "The order book, liquidity pools, converting payments and bundles."),
    ("assets", "Tokens, names, deeds and endorsements", "Things issued and held on Credits."),
    ("together", "Together", "Held payments, drops, group pledges, burns and polls."),
    ("keys", "Keys, checks and contracts", "Limited and restricted keys, pre-signed and cold transfers, checks, subscriptions, channels and scripts."),
    ("chains", "Other chains", "Atomic swaps with Bitcoin, Litecoin and Lightning."),
    ("node", "Network and node", "Ask a node about the network, or control your own node."),
    ("maint", "Maintainers and testing", "Release signing and tools for testing your own network."),
];

/// (command, group, description, practice network only)
const CLI_DOCS: &[(&str, &str, &str, bool)] = &[
    ("status", "node", "Shows the node's epoch, circulating supply, burned fees, finalized transactions, active nodes and peers.", false),
    ("init-wallet", "wallet", "Creates a wallet file, registers it with the node and prints its 24 recovery words. On the practice network a new wallet starts with up to 20 practice XCR; on mainnet every wallet starts empty.", false),
    ("encrypt-wallet", "wallet", "Encrypts a wallet file with a new passphrase, typed twice at a hidden prompt or given on standard input with <code>--password-stdin</code>.", false),
    ("decrypt-wallet", "wallet", "Removes the password from a wallet file, after checking it.", false),
    ("backup", "wallet", "Prints the wallet's 24 recovery words. Anyone with them controls the wallet.", false),
    ("century-backup", "wallet", "Prints the wallet's language-neutral Reed–Solomon numeric backup plate (44 three-digit groups that self-heal up to 8 unreadable groups or 4 misread groups).", false),
    ("recover", "wallet", "Rebuilds a wallet file from its 24 recovery words, typed at a hidden prompt or given on standard input with <code>--password-stdin</code> (the new wallet's passphrase on the first line, the words on the second). Never on the command line.", false),
    ("century-recover", "wallet", "Rebuilds a wallet file from a numeric century backup plate or URI, typed at a hidden prompt or given on standard input with <code>--password-stdin</code> (passphrase first, then the plate). Never on the command line.", false),
    ("split-backup", "wallet", "Splits the wallet's seed into guardian shares: any <code>--threshold</code> of the <code>--shares</code> can restore it, fewer reveal nothing.", false),
    ("combine-backup", "wallet", "Rebuilds a wallet from enough guardian shares (<code>--shares-list</code>, comma-separated).", false),
    ("check-seed", "wallet", "Says whether the wallet was made by this version or by an earlier build whose seed could be guessed.", false),
    ("verify-backup", "wallet", "Checks a 24-word recovery phrase or <code>RS(44,36)</code> Century Backup plate/URI strictly in memory against this wallet's seed without writing to disk.", false),
    ("sweep-node-wallet", "wallet", "Sweeps mined rewards from a node's <code>node.wallet</code> in <code>--data-dir</code> into this wallet (<code>--wallet</code>).", false),
    ("pair-approve", "wallet", "On an existing wallet: approves a mutually-authenticated V2 post-quantum device pairing request (<code>--pair-request</code>, <code>xcrpair2:…</code>) after confirming the 6 spoken verification words (<code>--sas-words</code>). Passes a scoped session grant by default; <code>--full-seed</code> migrates the root master seed.", false),
    ("pair-receive", "wallet", "On a new device: starts a single-use <code>ML-KEM-768</code> V2 device pairing session, prints the <code>xcrpair2:…</code> request and 6 verification words, and saves the new wallet once the approved bundle (<code>--pair-bundle</code>) arrives.", false),
    ("pair-complete", "wallet", "Same as <code>pair-receive</code>.", false),
    ("move-wallet", "wallet", "Moves everything to a new wallet with new recovery words (<code>--new-wallet</code>). Safe to run again if it stops part-way.", false),
    ("key-change", "wallet", "Builds a request to change the account's key to the key of another wallet (<code>--new-wallet</code>), keeping the address (supports agile <code>--scheme</code> and escape-key rotation via <code>--use-escape</code>). Active from Mainnet genesis under <code>KeyRotationRules::DEPLOYMENT</code>.", false),
    ("rotate-key", "wallet", "Same as <code>key-change</code>.", false),
    ("escape-rotate-key", "wallet", "Same as <code>key-change</code> (rotates an account's key using its hash-based escape key with <code>--use-escape</code>).", false),
    ("escape-key-register", "wallet", "Registers the wallet's hash-only FORS escape key once, for changing the key if hybrid signatures were ever broken (<code>--escape-only</code> accepts only key changes it signs; <code>--shake256</code> uses century-hardened <code>FORS-SHAKE256</code>). Active from Mainnet genesis under <code>KeyRotationRules::DEPLOYMENT</code>.", false),
    ("register-escape-key", "wallet", "Same as <code>escape-key-register</code>.", false),
    ("replace-escape-key", "wallet", "Replaces an account's registered FORS escape key with a fresh escape key from <code>--new-wallet</code> (supports century-hardened <code>--shake256</code>).", false),
    ("escape-key-replace", "wallet", "Same as <code>replace-escape-key</code>.", false),
    ("escape-policy-plan", "wallet", "Plans an offline threshold multisig escape policy (<code>--threshold</code>, <code>--members</code>) over <code>SLH-DSA-256s</code> or <code>FORS-SHAKE256</code> escape keys.", false),
    ("key-record", "wallet", "Shows the account's key record: which key may act for it, its generation and its escape key, if any.", false),
    ("export-pubkey", "wallet", "Prints the wallet's public key, for a watch-only device that prepares cold transfers.", false),
    ("pocket-id", "wallet", "Prints the wallet's public key and address, for setting up restricted keys and held payments.", false),
    ("balance", "pay", "Shows the wallet's spendable balance, configurable daily limit (<code>250 XCR/day</code> default instant-tap protection; adjustable higher or to <code>No limit</code> with a 24-hour cooling-down period) and nonce, as the node reports them (strictly read-only by default; pass <code>--auto-shield</code> or <code>--consolidate</code> to opt in to shielded-pool maintenance).", false),
    ("pay", "pay", "Pays a payment request (<code>xcr:</code> link), <code>@handle</code> or address (<code>--to</code>). Shielded-pool deposits ship open from Mainnet genesis (as well as on practice and development networks), so ordinary payments to a shielded address (<code>address/shielded:…</code>) are private pool spends by default, while a payment to a public (<code>address:…</code>) or stealth (<code>address/private:…</code>) address requires explicit <code>--public</code>.", false),
    ("http402-pay", "pay", "Fetches an <code>HTTP 402 Payment Required</code> challenge from <code>--url</code>, enforces the optional <code>--amount</code> ceiling, settles the payment on Credits, and retries with the signed <code>XCR-402</code> receipt.", false),
    ("cancel-pending-nonce", "pay", "Submits a priority zero-output self-cancel (at least <code>2x</code> the base fee) to clear a stalled, uncertified pending nonce on this account.", false),
    ("cancel-nonce", "pay", "Same as <code>cancel-pending-nonce</code>.", false),
    ("direct-stealth", "pay", "Spends a received stealth output directly to a recipient's stealth address (<code>--to</code>, <code>--amount</code>) without first claiming it into a public account.", false),
    ("stealth-pay", "pay", "Same as <code>direct-stealth</code>.", false),
    ("pool-target", "pay", "Sets the private balance the wallet keeps topped up from its spending balance while the pool takes deposits (<code>--amount</code>, in XCR; 0 turns automatic shielding off). Defaults to the account's daily limit (<code>250 XCR</code> by default); private pool spends themselves have no daily cap.", false),
    ("pay-free", "pay", "Sends a public payment to an <code>address:</code> address, using one of the wallet's free transfers for the day when it has one.", false),
    ("pay-multi", "pay", "Pays several recipients in one atomic <code>BatchFastTransfer</code> (<code>--batch</code>).", false),
    ("batch-pay", "pay", "Same as <code>pay-multi</code>.", false),
    ("sponsor-voucher", "pay", "Signs a portable <code>xcrsponsor1:…</code> onboarding fee voucher so a new wallet (<code>--to</code>) can register its account or handle with its fee covered up to <code>--amount</code>.", false),
    ("sponsor-register-account", "pay", "Registers this wallet's account on-chain using an onboarding fee voucher (<code>--voucher</code>) so a new wallet needs zero initial XCR.", false),
    ("sponsor-register-handle", "pay", "Registers an <code>@name.xcr</code> handle (<code>--handle</code>) using an onboarding fee voucher (<code>--voucher</code>).", false),
    ("offline-set-aside", "pay", "Reserves a bounded amount (<code>--amount</code>) for in-person offline payments over <code>--days</code> (<code>1</code>, <code>3</code>, <code>7</code> or <code>30</code> days).", false),
    ("offline-pay", "pay", "Signs an offline payment code (<code>xcroffline1_…</code>) from an active offline allowance to <code>--to</code> with zero internet connection.", false),
    ("offline-accept", "pay", "Checks and stores an incoming offline payment code (<code>--code</code>) to be settled when back online.", false),
    ("offline-list", "pay", "Lists this wallet's local offline allowances, received offline payments and queued relay codes.", false),
    ("offline-refresh", "pay", "Syncs active offline allowances with a node, claims received offline payments and submits queued relay codes.", false),
    ("offline-relay-sign", "pay", "Signs a complete offline payment relay code (<code>xcrrelay1_…</code>) for another online device to broadcast on your behalf.", false),
    ("offline-relay-submit", "pay", "Verifies and forwards a signed <code>xcrrelay1_…</code> or <code>xcroffline1_…</code> code (<code>--code</code>) to the network.", false),
    ("send-cancellable", "pay", "Sends an amount to an address or <code>@handle</code> (<code>--to</code>) with a window in which only you can cancel it (<code>--window</code>: 10 minutes to 24 hours, e.g. <code>10m</code>, <code>1h</code>, <code>24h</code>). Prints the send ID to cancel it with; after the window it settles and is final.", false),
    ("cancel-send", "pay", "Cancels one of your cancellable sends (<code>--send-id</code>) while its window is still open, so the money comes back to you.", false),
    ("shield-set", "pay", "Turns on the new-recipient shield: payments of <code>--amount</code> or more to someone you have not paid before, and any payment to a look-alike of someone you know, go out as cancellable sends (<code>--window</code>, 4 hours unless you say otherwise).", false),
    ("shield-off", "pay", "Asks to turn the shield off. It takes effect one window later, so nobody can talk you into switching it off and paying at once.", false),
    ("shield-keep", "pay", "Withdraws a waiting change that would loosen the shield.", false),
    ("shield-status", "pay", "Shows the shield, changes that are waiting, your co-pilot, trusted recipients and open requests to undo.", false),
    ("shield-trust", "pay", "Marks a recipient as known. They count as known one window later.", false),
    ("shield-untrust", "pay", "Stops treating a recipient as known.", false),
    ("copilot-set", "pay", "Names a trusted person who is told about each shielded payment and can ask you to undo it. They can never spend.", false),
    ("copilot-clear", "pay", "Removes your co-pilot, one window later.", false),
    ("copilot-watch", "pay", "On the co-pilot's wallet: starts watching over someone's shielded payments.", false),
    ("copilot-check", "pay", "Collects new notes: shielded payments to look at (co-pilot) or requests to undo (owner).", false),
    ("copilot-ask-undo", "pay", "On the co-pilot's wallet: asks the owner to undo a shielded payment (<code>--send-id</code>).", false),
    ("copilot-key", "pay", "On the co-pilot's wallet: prints the code (<code>xcrcopilot1_…</code>) to give the person you watch over, so they can register you on the network.", false),
    ("copilot-register", "pay", "Registers a co-pilot on the network (<code>--code</code>). Unlike asking, a registered co-pilot can cancel your cancellable sends directly; the money only ever goes back to you. A new or changed co-pilot takes effect one full cancel window later.", false),
    ("copilot-unregister", "pay", "Removes your registered co-pilot, one full cancel window later.", false),
    ("copilot-status", "pay", "Shows the co-pilot the network holds for a wallet, and any change that is waiting.", false),
    ("copilot-cancel", "pay", "On the co-pilot's wallet: cancels a cancellable send of the person you watch over (<code>--send-id</code>), returning it to them.", false),
    ("copilot-undo-code", "pay", "Prints a code (<code>xcrundo1_…</code>) that lets whoever holds it cancel one shielded payment back to you, and nothing else.", false),
    ("sos-enrol", "pay", "From your real wallet: makes someone a guardian of your decoy (duress PIN) wallet. Writes a sealed pack for them, signs the cancellations they may use on the decoy vault's withdrawals, and fills the courier account that pays for alarms.", false),
    ("sos-fund", "pay", "Tops up the courier account that pays for each SOS, so the decoy's own balance never moves.", false),
    ("sos-sweep", "pay", "Brings back whatever is left in the courier account to your real wallet.", false),
    ("sos-status", "pay", "Shows your guardians, how many cancellations each still holds and how many alarms the courier can pay for.", false),
    ("sos-threshold", "pay", "Sets how large a payment made under the duress PIN must be before guardians are told (any payment, unless you say).", false),
    ("sos-remove", "pay", "Stops telling a guardian. The cancellations they already hold stay valid until the vault has passed those withdrawal numbers.", false),
    ("sos-drill", "pay", "Sends a test SOS: each guardian's next <code>sos-watch</code> reports a drill and cancels nothing.", false),
    ("sos-guard-add", "pay", "On the guardian's wallet: accepts a guardian pack (<code>--code</code>).", false),
    ("sos-guard-list", "pay", "On the guardian's wallet: shows who you guard and every SOS received.", false),
    ("sos-guard-remove", "pay", "On the guardian's wallet: stops guarding someone and forgets their pack.", false),
    ("sos-watch", "pay", "On the guardian's wallet: collects new SOS notes and cancels the withdrawal they name. <code>--delay-secs</code> holds the cancellation back so it is not seen to vanish at once.", false),
    ("copilot-undo", "pay", "Cancels a shielded payment with an undo code, returning the money to its sender.", false),
    ("pending-sends", "pay", "Lists the cancellable sends to or from this wallet that aren't final yet, and how this wallet's earlier ones ended.", false),
    ("split-bill", "pay", "Splits an amount into equal payment requests, one per person (<code>--ways</code>).", false),
    ("invoice", "pay", "Makes a payment request link and QR code for this wallet, with an optional amount, invoice reference and memo.", false),
    ("stealth-address", "pay", "Prints the wallet's address and its private receiving address (<code>address/private:…</code>, or century-hardened V4 with <code>--v4</code>).", false),
    ("scan", "pay", "Lists payments waiting for this wallet, with their memos, without claiming them.", false),
    ("claim-stealth", "pay", "Claims the payments waiting for this wallet into its spendable balance.", false),
    ("reannounce-stealth", "pay", "Re-announces a previously derived V3 stealth output (<code>--output-hex</code>, optional <code>--memo-hex</code>) to the network if its original announcement was missed.", false),
    ("watch", "pay", "Keeps checking for payments to this wallet every few seconds and claims them as they arrive. Stop it with Ctrl+C.", false),
    ("voucher-create", "pay", "Locks an amount into a claim link (<code>xcr://claim#…</code>). Whoever holds the link can redeem it, so share it like cash.", false),
    ("voucher-claim", "pay", "Redeems a claim link (<code>--voucher</code>) into this wallet, creating the wallet file if it doesn't exist yet.", false),
    ("alias-set", "pay", "Saves a contact name for a recipient in the wallet's local address book.", false),
    ("resolve", "pay", "Looks up a contact name, <code>@handle</code> or <code>name@host</code> address and prints where a payment to it would go.", false),
    ("history", "records", "Lists the wallet's payments from its encrypted history file. Reads only local files.", false),
    ("tax-export", "records", "Writes the wallet's payments to a CSV file, optionally for one UTC year (<code>--year</code>). Built on this computer; nothing is sent anywhere.", false),
    ("prove-address", "records", "Signs a proof (<code>xcrown1_…</code>) that this wallet controls its address, answering a challenge from an exchange.", false),
    ("verify-address-proof", "records", "Checks an address proof against the challenge it should answer.", false),
    ("inspect", "records", "Looks up an address or transaction on the node and checks the proof it returns.", false),
    ("light-verify", "records", "Checks the wallet's balance against a Merkle proof from the node, instead of trusting the number it reports.", false),
    ("light-sync", "records", "Verifies a Suite <code>0x04</code> recursive STARK epoch-checkpoint proof chain from a pinned anchor (<code>--checkpoint-file</code>, <code>--from-epoch</code>, <code>--to-epoch</code>, <code>--committee-root</code>, <code>--state-root</code>).", false),
    ("supply-check", "records", "Asks the node to account for every coin and token: balances, waiting payments, locked contracts and burns.", false),
    ("pool-keys", "private", "Prints the wallet's keys for the quantum-safe private pool.", false),
    ("pool-balance", "private", "Shows the wallet's balance in the quantum-safe private pool.", false),
    ("pool-status", "private", "Shows where a private payment stands (<code>--to</code>, its transaction id) and what it paid this wallet.", false),
    ("pool-audit", "private", "Shows the quantum-safe pool balance using only the read-only key, as an auditor would see it.", false),
    ("pool-shield", "private", "Moves XCR into the quantum-safe private pool.", false),
    ("pool-send", "private", "Sends XCR privately inside the quantum-safe pool.", false),
    ("pool-unshield", "private", "Moves XCR out of the quantum-safe pool to a public address.", false),
    ("set-birthday-epoch", "private", "Sets or displays the wallet's persisted birthday epoch (<code>--birthday-epoch</code>, optional <code>--start-index</code>) so stealth and shielded-pool scans skip history before the wallet existed.", false),
    ("birthday-epoch", "private", "Same as <code>set-birthday-epoch</code>.", false),
    ("consolidate-pool", "private", "Merges fragmented unspent shielded-pool notes in parallel <code>O(log2(N))</code> epoch waves down to <code>--target-notes</code> (using <code>--batch-size</code>).", false),
    ("pool-consolidate", "private", "Same as <code>consolidate-pool</code>.", false),
    ("revive-retired-note", "private", "Proves and revives an unspent shielded-pool note from a retired era into the active era (<code>--request-file</code>, <code>--position</code>, <code>--active-era</code>).", false),
    ("pool-revive", "private", "Same as <code>revive-retired-note</code>.", false),
    ("emergency-exit-pool", "private", "Proves and executes a Suite <code>0x03</code> (<code>M31/QM31</code> + <code>SHAKE256</code>) post-quantum emergency exit of a shielded note to a public address (<code>--request-file</code>, <code>--position</code>, <code>--to</code>).", false),
    ("pool-emergency-exit", "private", "Same as <code>emergency-exit-pool</code>.", false),
    ("pool-omr-hint", "private", "Derives this wallet's Oblivious Message Retrieval (PVW + RNS-BFV) detection hint so nodes can filter shielded-pool notes without learning which notes belong to you.", false),
    ("pool-omr-digest", "private", "Fetches a server-compressed RNS-BFV oblivious message digest (<code>--contract-id</code>, <code>--from-epoch</code>, <code>--to-epoch</code>) and decodes any matching shielded notes locally.", false),
    ("omr-register-chunked", "private", "Derives this wallet's production RNS-BFV Oblivious Message Retrieval detection key (<code>--profile</code>, <code>--max-matches</code>) and uploads its PRG-compressed <code>XOMRK2</code> hint in <code>&lt;= 512 KiB</code> chunks.", false),
    ("pool-omr-hint-chunked", "private", "Same as <code>omr-register-chunked</code>.", false),
    ("omr-fetch-chunked", "private", "Fetches and reassembles a chunked production RNS-BFV oblivious message digest (<code>--contract-id</code>, <code>--from-epoch</code>, <code>--profile</code>) and decodes any matching shielded notes locally.", false),
    ("pool-omr-digest-chunked", "private", "Same as <code>omr-fetch-chunked</code>.", false),
    ("order-place", "trade", "Places a limit order on the order book: <code>--sell</code> or <code>--buy</code> a token for XCR at <code>--price-bits</code> per unit, optionally immediate-or-cancel (<code>--ioc</code>).", false),
    ("order-cancel", "trade", "Cancels one of this wallet's open orders and returns what it held.", false),
    ("order-book", "trade", "Lists the open orders for a token.", false),
    ("swap", "trade", "Swaps at the best price across the order book and the liquidity pools, or not at all.", false),
    ("liquidity-add", "trade", "Adds XCR and a token to a liquidity pool.", false),
    ("liquidity-remove", "trade", "Takes liquidity back out of a pool.", false),
    ("liquidity-list", "trade", "Lists the liquidity pools and the network's reference prices.", false),
    ("price-list", "trade", "Same as <code>liquidity-list</code>.", false),
    ("price-report", "trade", "Submits a signed reference price for a feed such as <code>USD/XCR</code> (<code>--feed</code>). The network uses the middle of independent reporters' prices.", false),
    ("pay-converting", "trade", "Pays with one token while the recipient gets exact XCR or at least an amount of another token, converted through the order book in the same step, or nothing happens.", false),
    ("token-send-fee-in-token", "trade", "Sends a token and pays the network fee in that token.", false),
    ("bundle", "trade", "Runs several steps as one: either every step happens or none do.", false),
    ("lane-pay", "trade", "Pays on a separate payment lane (<code>--lane</code>), so several registers or scripts can pay from one wallet at once.", false),
    ("pay-local-currency", "pay", "Pays an amount priced in a local currency (<code>--cents</code> on <code>--feed</code>, e.g. <code>USD/XCR</code>) in XCR at the network's reference price, never more than <code>--amount</code>.", false),
    ("token-issue", "assets", "Issues a fixed-supply token (<code>--ticker</code>, <code>--supply</code>).", false),
    ("token-send", "assets", "Sends units of a token.", false),
    ("token-list", "assets", "Lists the tokens on the network and this wallet's balance of each.", false),
    ("handle-register", "assets", "Registers an <code>@name.xcr</code> handle for this wallet, so people can pay the name.", false),
    ("handle-transfer", "assets", "Hands an <code>@name.xcr</code> handle to another wallet.", false),
    ("handle-release", "assets", "Gives up an <code>@name.xcr</code> handle this wallet holds, so that anyone can register it again. It confirms at the next epoch seal.", false),
    ("handle-resolve", "assets", "Looks up who an <code>@name.xcr</code> handle belongs to.", false),
    ("handle-pins", "assets", "Lists trust-on-first-use (TOFU) pinned receiving keys for <code>@handle.xcr</code> handles stored locally for this wallet.", false),
    ("approve-handle-pin", "assets", "Explicitly approves a handle's newly rotated receiving stealth key (<code>--handle</code>) after out-of-band verification.", false),
    ("handle-approve-change", "assets", "Same as <code>approve-handle-pin</code>.", false),
    ("deed-issue", "assets", "Issues a deed: a one-of-a-kind item with a collection, a title and a fingerprint of the text it stands for.", false),
    ("deed-send", "assets", "Sends a deed this wallet holds to a new holder.", false),
    ("deed-list", "assets", "Lists the deeds and endorsements this wallet issued, holds or is the subject of.", false),
    ("deed-show", "assets", "Shows one deed, and this wallet's own record of it.", false),
    ("endorse", "assets", "Signs an endorsement about someone and prints the proof (<code>xcrclaim1_…</code>) to send them. Only a fingerprint goes on chain.", false),
    ("endorse-revoke", "assets", "Revokes an endorsement this wallet issued. Revoking is permanent.", false),
    ("endorse-verify", "assets", "Checks an endorsement proof: valid, revoked, expired, or not what the endorser signed.", false),
    ("held-payment-create", "together", "Holds a payment for someone who may not have a wallet yet, until they claim it or the deadline passes.", false),
    ("held-payment-claim", "together", "Claims a held payment sent to you, or takes back your own after its deadline (<code>--claim-id</code>).", false),
    ("group-tab-create", "together", "Starts a group tab for shared expenses and prints its invitation (<code>xcrgroup1_…</code>). No server keeps it.", false),
    ("group-tab-join", "together", "Joins a group tab from its invitation.", false),
    ("group-tab-invite", "together", "Prints a group tab's invitation again, with everyone who has joined so far.", false),
    ("group-tab-list", "together", "Lists the group tabs this wallet is in.", false),
    ("group-tab-add", "together", "Records an expense you paid and how it is split, and prints the entry for the others to sign.", false),
    ("group-tab-sign", "together", "Countersigns an expense someone else recorded. An entry counts once the payer and everyone who owes have signed.", false),
    ("group-tab-import", "together", "Takes in entries and signatures other members sent you.", false),
    ("group-tab-export", "together", "Prints everything this wallet knows about a group tab, to bring another device up to date.", false),
    ("group-tab-balances", "together", "Shows who owes what, and the fewest payments that would settle it.", false),
    ("group-tab-settle", "together", "Pays everything this wallet owes on a group tab in one all-or-nothing bundle.", false),
    ("drop-create", "together", "Makes a drop (<code>xcrdrop1_…</code>) for someone who doesn't have Credits yet.", false),
    ("drop-reclaim", "together", "As the creator: takes back an expired drop's unclaimed shares.", false),
    ("drop-claim", "together", "Claims a drop, or takes back your own unclaimed one.", false),
    ("group-pledge-create", "together", "Starts a group pledge towards a goal and a deadline. It pays out only if the goal is reached; otherwise every backer is refunded.", false),
    ("group-pledge-join", "together", "Backs a group pledge with an amount, held until it closes.", false),
    ("milestone-pledge-create", "together", "Starts a pledge whose pot is paid to the beneficiary in 2 to 4 stages (<code>--tranche 2500@funded --tranche 3500@+30d …</code>, shares in hundredths of a percent). Back it with <code>group-pledge-join</code>.", false),
    ("milestone-pledge-show", "together", "Shows a milestone pledge: its stages, what has been paid, how much of the pot has voted to stop, and what a stop would refund.", false),
    ("milestone-pledge-list", "together", "Lists the milestone pledges this wallet created, receives or backs, as the node holds them.", false),
    ("milestone-pledge-veto", "together", "As a backer: votes to stop the remaining stages. When backers holding more than half the pot have voted, everything not yet paid is refunded to all backers in proportion.", false),
    ("milestone-pledge-unveto", "together", "Withdraws your vote to stop, until the vote has passed.", false),
    ("group-pledge-finalize", "together", "Closes a group pledge once its goal is met or its deadline has passed.", false),
    ("burn-xcr", "together", "Destroys XCR for good with a public memo and prints a burn receipt. It can't be undone.", false),
    ("burn-token", "together", "Destroys units of a token for good, with a burn receipt. It can't be undone.", false),
    ("poll-create", "together", "Opens an advisory poll. A poll changes no rule and its result is never applied.", true),
    ("poll-vote", "together", "Votes yes, no or abstain on a poll, weighted by balance (<code>--choice</code>).", true),
    ("poll-delegate", "together", "Lets someone you trust vote for you. They can't touch your money.", true),
    ("poll-list", "together", "Lists polls and their tallies.", true),
    ("deposit-filter", "together", "Turns away payments below a minimum (<code>--amount</code>), optionally accepting approved senders only (<code>--strict</code>, <code>--allowlist</code>).", false),
    ("deposit-filter-show", "together", "Shows a wallet's deposit filter, or another account's (<code>--to</code>).", false),
    ("deposit-filter-clear", "together", "Turns the deposit filter off.", false),
    ("limited-key-issue", "keys", "Issues a limited key (<code>xcrlimitkey1_…</code>) for an app or script: a spending limit, one allowed recipient or anyone, and an expiry. It's shown once.", false),
    ("limited-key-pay", "keys", "Pays with a limited key (<code>--session-key</code>) instead of the wallet's own key.", false),
    ("limited-key-revoke", "keys", "Stops a limited key immediately.", false),
    ("restricted-key-bind", "keys", "Binds or revokes a restricted key that can trade or vote but never withdraw (<code>--role</code>). A trade key must be given its limits: <code>--asset</code>, <code>--min-sell-bits</code>, <code>--max-buy-bits</code> and <code>--max-units-day</code>, so it can never sell your tokens cheaply or buy them dear.", false),
    ("restricted-key-show", "keys", "Shows the restricted key this wallet holds for an owner (<code>--owner</code>) as the network has it in force: its role, its limits, what it has used today and the bind its orders and votes must be signed under.", false),
    ("restricted-key-trade", "keys", "With a trade key: places a buy or sell order for its owner, inside the limits the owner set.", false),
    ("restricted-key-poll-vote", "keys", "Votes on a poll with a restricted key.", true),
    ("presigned-prepare", "keys", "Prepares a transfer to be signed elsewhere, on its own payment lane so it stays valid while the wallet keeps paying. <code>--not-before</code> sets the earliest time the network will accept it.", false),
    ("lane-advance", "keys", "Moves a payment lane forward (<code>--lane</code>, <code>--to</code>), cancelling every pre-signed payment below that number in one transaction.", false),
    ("presigned-sign", "keys", "Signs a prepared transfer (<code>--unsigned</code>) on the device that holds the key, which can be offline.", false),
    ("presigned-broadcast", "keys", "Sends a signed pre-signed transfer (<code>--signed</code>) from any online device.", false),
    ("cold-prepare", "keys", "On an online, watch-only device: prepares an unsigned transfer (<code>xcrunsigned2_</code>, three QR codes) using only the cold wallet's public key. The request carries the recipient's private address, so the offline device can check who it pays.", false),
    ("cold-sign", "keys", "On the offline device: checks and signs any prepared request, a transfer or a claim. For an <code>xcrunsigned2_</code> transfer it works out the payment again and refuses it if the recipient or amount differs; its review names the recipient, amount, fee and total.", false),
    ("cold-broadcast", "keys", "Back online: sends the signed cold transfer.", false),
    ("export-view-key", "wallet", "Prints the wallet's view key (<code>xcrview1_</code>) for its own watch-only device. It finds the wallet's private payments and can't spend or claim, but it shows which payments are the wallet's.", false),
    ("cold-claim-prepare", "keys", "On the watch-only device: finds the cold wallet's private payments with <code>--viewing-key</code> and <code>--pubkey</code>, and saves a claim request (<code>xcrclaimreq1_</code>) to <code>--bundle</code> as QR codes for <code>cold-sign</code>.", false),
    ("cold-claim-broadcast", "keys", "Back online: sends the signed claims (<code>--signed</code>, <code>xcrclaimsig1_</code>) for the saved <code>--bundle</code>.", false),
    ("multisig-create", "keys", "Creates a k-of-n multisig policy from members' public keys (<code>--threshold</code>, <code>--members</code>).", false),
    ("multisig-sign", "keys", "Adds one member's signature to a multisig transfer.", false),
    ("multisig-combine", "keys", "Combines enough members' signatures and sends the transfer.", false),
    ("check-issue", "keys", "Signs a check (<code>xcrcheck1_…</code>) that lets a payee take up to an amount, for deposits and pre-authorisations.", false),
    ("check-cash", "keys", "Cashes a check for the amount actually owed, up to its maximum.", false),
    ("check-status", "keys", "Shows whether a plain or metered check was cashed or cancelled.", false),
    ("check-cancel", "keys", "Cancels a check you issued before it's cashed.", false),
    ("metered-check-issue", "keys", "Writes a metered cheque (<code>xcrmeter1_…</code>): the payee may take up to <code>--amount</code>, but only as much as your device has signed off in readings. Nothing is locked.", false),
    ("metered-check-reading", "keys", "Signs the next running total for a metered cheque (<code>xcrreading1_…</code>), offline. A total can only go up.", false),
    ("metered-check-cash", "keys", "On the payee's wallet: cashes a metered cheque with the latest reading, once.", false),
    ("metered-check-cancel", "keys", "Cancels a metered cheque you wrote, at no cost.", false),
    ("sub-add", "keys", "Adds a recurring payment this wallet makes (<code>--label</code>, <code>--interval-secs</code>). Nothing can pull money from it.", false),
    ("sub-list", "keys", "Lists this wallet's recurring payments.", false),
    ("sub-cancel", "keys", "Cancels a recurring payment (<code>--id</code>).", false),
    ("sub-run", "keys", "Pays every recurring payment that is due now.", false),
    ("channel-open", "keys", "Opens a payment channel: locks an amount for many tiny payments to one recipient off chain.", false),
    ("channel-reclaim", "keys", "As the payer: takes back what an expired payment channel still holds.", false),
    ("channel-tick", "keys", "Signs the next payment in a channel offline, as a voucher for the recipient. <code>--pico</code> signs a running total finer than the smallest unit, for very small payments.", false),
    ("channel-close", "keys", "Closes a channel, paying the recipient the latest voucher of either kind (rounded down to whole units) and returning the rest.", false),
    ("channel-list", "keys", "Lists the payment channels this wallet is part of.", false),
    ("script-inheritance", "keys", "Builds an inheritance script: the owner can spend at any time, an heir only after a waiting period.", false),
    ("script-lock", "keys", "Locks XCR under a script (<code>--script</code>).", false),
    ("script-spend", "keys", "Spends from a script-locked vault, as the owner or, with <code>--heir</code>, as the heir.", false),
    ("vault-deposit", "wallet", "Moves XCR from the wallet's spending pocket into its on-chain 24-hour Safety Vault.", false),
    ("vault-withdraw", "wallet", "Queues a time-locked withdrawal from the wallet's Safety Vault (24 hours by default before it settles).", false),
    ("vault-cancel", "wallet", "Cancels a queued Safety Vault withdrawal immediately with zero fee (<code>--id</code>), signed by the account key or the device's WOTS+ guardian key (<code>--guardian</code>).", false),
    ("vault-status", "wallet", "Shows the wallet's on-chain Safety Vault balance, cooling window, guardian status and any queued withdrawals.", false),
    ("legacy-set", "wallet", "Saves a stealth-blinded Heartbeat Legacy Split plan across up to 32 beneficiaries (family, friends, charities or foundations) with exact percentages summing to 100% and optional 512-byte encrypted personal messages (<code>--to &lt;recipient&gt;:&lt;percent&gt;[:&lt;note&gt;]</code>). Beneficiaries cannot see or detect the plan while you are alive.", false),
    ("legacy-clear", "wallet", "Clears the wallet's Heartbeat Legacy Split plan while you are alive.", false),
    ("legacy-ping", "wallet", "Sends a zero-fee signed heartbeat check-in that resets your inactivity timer and cancels any pending legacy claim.", false),
    ("heartbeat-schedule", "wallet", "Pre-signs an offline watch-only <code>XCRHBS01</code> schedule of 1 to 120 future <code>ProofOfLife</code> check-ins (<code>--first-epoch</code>, <code>--interval-epochs</code>, <code>--count</code>, <code>--out</code>) so a watch-only device can submit heartbeats without holding the spend key.", false),
    ("heartbeat-submit", "wallet", "Submits whichever pre-signed <code>ProofOfLife</code> heartbeat in an <code>XCRHBS01</code> schedule (<code>--schedule</code>) is due for the node's current epoch, without needing the wallet's spend key.", false),
    ("legacy-cancel-claim", "wallet", "Vetoes and cancels a pending legacy claim in one step with zero fee, signed by your account key or WOTS+ guardian key (<code>--guardian</code>).", false),
    ("legacy-status", "wallet", "Shows metadata-only status for this wallet's Heartbeat Legacy Split plan (recipient count, timers and whether a claim is in grace).", false),
    ("legacy-export-executor-card", "private", "Exports a restricted <code>xcrlegacy1_…</code> executor card. While you are alive it cannot spend, but whoever holds it can see your shielded notes; after legacy finalization it sweeps private shielded pool notes strictly into your on-chain beneficiary percentages.", false),
    ("estate-seal-split", "private", "Splits what your heirs need into guardian cards (<code>xcrestate1_…</code>), any K of N of which open it. Fewer than K reveal nothing.", false),
    ("estate-seal-inspect", "private", "Shows what estate cards say about themselves, without opening anything.", false),
    ("estate-seal-combine", "private", "Opens an estate offline from K guardian cards and prints the account, the key and the letter.", false),
    ("estate-seal-claim", "private", "Opens an estate from K guardian cards and takes the next step the network allows: begin the claim, finalise it, sweep.", false),
    ("legacy-sweep-pool", "private", "Uses an <code>xcrlegacy1_…</code> executor card (<code>--executor-key</code>) to sweep a finalized account's private shielded pool notes (<code>--owner</code>) into its on-chain beneficiary split.", false),
    ("legacy-scan", "wallet", "Scans finalized legacy distributions for stealth shares addressed to this wallet, decrypts any personal message left for you and claims your share.", false),
    ("htlc-secret", "chains", "Makes a secret and its hash for an atomic swap.", false),
    ("htlc-lock", "chains", "Locks XCR that the other side can claim with the secret before the time limit, or that comes back to you after it.", false),
    ("htlc-claim", "chains", "Claims locked XCR by revealing the secret (<code>--preimage</code>).", false),
    ("htlc-refund", "chains", "Takes back locked XCR after the time limit.", false),
    ("htlc-list", "chains", "Lists swap locks on the network.", false),
    ("offer-post", "chains", "Posts a swap offer: XCR for another coin (<code>--asset</code>, <code>--counter-amount</code>).", false),
    ("offer-list", "chains", "Lists open swap offers.", false),
    ("accept-swap-offer", "chains", "Accepts an open atomic swap offer (<code>--contract-id</code>) on the network.", false),
    ("cancel-swap-offer", "chains", "Cancels one of your open atomic swap offers (<code>--contract-id</code>).", false),
    ("fiat-escrow-lock", "chains", "Locks XCR and an optional seller bond (<code>--amount</code>, <code>--bond</code>) in a mediated peer-to-peer fiat escrow for buyer <code>--pubkey</code> with terms <code>--fiat-label</code> and optional <code>--mediator-pubkey</code>.", false),
    ("fiat-escrow-inspect", "chains", "Inspects an <code>xcrfiat1_…</code> fiat escrow ticket (<code>--ticket</code>) offline and prints its amounts, parties and terms.", false),
    ("fiat-escrow-buyer-sign", "chains", "On the buyer's wallet: signs approval for an <code>xcrfiat1_…</code> fiat escrow ticket (<code>--ticket</code>) offline.", false),
    ("fiat-escrow-release", "chains", "Releases a mediated fiat escrow (<code>--ticket</code>, <code>--signatures</code>) once the fiat transfer is confirmed.", false),
    ("btc-htlc-script", "chains", "Builds the Bitcoin side of a swap: a P2WSH address locked to the same secret.", false),
    ("ln-gen-invoice", "chains", "Makes a Lightning invoice for the Lightning side of a swap.", false),
    ("ln-decode", "chains", "Decodes a Lightning invoice and shows its amount and payment hash.", false),
    ("ln-swap-lock", "chains", "Locks XCR against a Lightning invoice's payment hash.", false),
    ("raw-lane-hex", "node", "Signs a payment and prints it as hex, for <code>xcr_sendRawTransaction</code> on the gateway's JSON-RPC.", false),
    ("fee-market", "node", "Shows the node's live elastic fee-market lane floors across fast-pay, shielded-pool and contract lanes.", false),
    ("work-credit-rate", "node", "Queries the node's sealed work-per-credit EMA rate from the network.", false),
    ("state-commitment", "node", "Queries the node's versioned cryptographic state commitment envelope.", false),
    ("transport-locators", "node", "Lists signed transport locator records published by nodes (optional <code>--address</code> filter).", false),
    ("submit-locality-bridge", "node", "Submits a cross-zone locality bridge burn-and-claim proof (<code>--source-zone</code>, <code>--target-zone</code>, <code>--from-epoch</code>, <code>--amount</code>, <code>--state-root</code>).", false),
    ("locality-bridge-status", "node", "Checks the settlement status of a cross-zone locality bridge nullifier (<code>--contract-id</code> or <code>--hashlock</code>).", false),
    ("build-holder-signal", "node", "Builds an offline sealed constitutional holder-consent signal (<code>--protocol-version</code>, <code>--choice</code>, optional <code>--position</code>, <code>--out</code>) for an upgrade proposal (<code>UPGRADES.md</code> §12).", false),
    ("submit-holder-signal", "node", "Submits a sealed constitutional holder-consent signal (<code>--signal-file</code> or <code>--signal-hex</code>) to the network.", false),
    ("holder-signal", "node", "Same as <code>submit-holder-signal</code>.", false),
    ("holder-tally", "node", "Shows the live constitutional holder-consent tally for a proposal (<code>--proposal-id</code> or <code>--protocol-version</code>).", false),
    ("node-update-status", "node", "Shows a node's running build, protocol version, <code>--auto-update</code> mode, canary wave, staged self-checked release, peers on newer builds and live 85% compute-signalling tallies.", false),
    ("shutdown", "node", "Asks a node to shut down cleanly. Only for a node you run.", false),
    ("unlock-genesis", "node", "Retired: a bare Bitcoin block hash (<code>--beacon</code>) no longer unlocks mainnet epoch 0. Use <code>unlock-genesis-headers</code>.", false),
    ("unlock-genesis-headers", "node", "Unlocks mainnet epoch 0 on a node you run with a Bitcoin header chain (<code>--headers</code> or <code>--headers-file</code>): 7 to 576 consecutive 80-byte headers from the release's pinned checkpoint to the sixth confirmation of the first block mined at or after the release's genesis time (<code>MAINNET_GENESIS_UNIX</code>). The node checks every header's proof of work and difficulty itself, so no server is trusted.", false),
    ("agent-key", "keys", "Issues a scoped limited key (<code>xcrlimitkey1_…</code>) for an AI agent or MCP tool server, capped to <code>--amount</code> (default 5.00 XCR) and an optional single recipient (<code>--to</code>).", false),
    ("release-keygen", "maint", "Makes a release-signing key in the wallet file. For maintainers.", false),
    ("release-sign", "maint", "Signs a desktop update manifest. For maintainers.", false),
    ("release-archives-sign", "maint", "Signs the archive manifest (<code>XCR_ARCHIVES_V1</code>) of a node and CLI release: each archive's name and SHA-256, the tag and the channel (<code>--tag</code>, <code>--channel</code>, one <code>--archive &lt;target&gt; &lt;file&gt;</code> per archive). The install scripts check it before they unpack anything. With <code>--policy</code> it adds only the classical signature, for <code>release-cosign</code>. For maintainers.", false),
    ("release-authority", "maint", "Prints the release-signing key and the quantum-safe release key this build accepts updates from.", false),
    ("release-policy", "maint", "Makes the <code>xcrmsig1_…</code> policy of a <code>k</code>-of-<code>n</code> release authority (<code>--threshold</code>, <code>--members</code>) and prints the quantum-safe key to pin for it. For maintainers.", false),
    ("release-key-create", "maint", "Prepares a one-seat addition (<code>--key</code>) to a release policy's custodian list (<code>--replaces</code>, <code>--members</code>) for key custodians to co-sign with <code>release-cosign</code> and <code>release-combine</code>. For maintainers.", false),
    ("release-key-update", "maint", "Prepares a one-seat custodian key replacement (<code>--key</code> to <code>--new-key</code>) in a release policy (<code>--replaces</code>, <code>--members</code>) for key custodians to co-sign. For maintainers.", false),
    ("release-key-remove", "maint", "Prepares a one-seat removal (<code>--key</code>) from a release policy's custodian list (<code>--replaces</code>, <code>--members</code>) for key custodians to co-sign. For maintainers.", false),
    ("release-cosign", "maint", "Adds one member's quantum-safe signature share to a release manifest signed under a <code>k</code>-of-<code>n</code> policy (<code>--policy</code>, <code>--manifest</code>). For maintainers.", false),
    ("release-combine", "maint", "Joins <code>k</code> members' signature shares (<code>--signatures</code>) and attaches the policy's signature to the release manifest. For maintainers.", false),
    ("node-release-sign", "maint", "Signs a multi-platform post-quantum <code>XCR_NODE_RELEASE_V1</code> manifest with <code>32 KiB</code> binary Merkle roots for P2P swarm self-updates. Runs <code>xcr-console --release-suite</code> on each binary first, including an accept and a refuse for each internal component and every decision the kernel makes, and signs nothing if it fails. For maintainers.", false),
    ("node-release-signal", "maint", "As a miner: signals that you rebuilt an updated version of the node from its source (<code>--manifest</code>, <code>--source-tree-root</code>, <code>--toolchain-digest</code>) and got the same binaries, signed with your node's share key (<code>--data-dir</code>). While the compute a node has seen is too small or too concentrated, compute cannot veto a signed update. Once the window is full and broad, an update installs only when 85% of compute has signalled for one rebuilt source. Pass the signal to your node with <code>node-release-seed --manifest</code>.", false),
    ("node-release-seed", "maint", "Verifies a local <code>xcr-console</code> node binary against a signed <code>XCR_NODE_RELEASE_V1</code> manifest (<code>--manifest</code>, <code>--bundle</code>) and seeds its <code>32 KiB</code> Merkle-proved chunks into one or more nodes so the P2P swarm distributes the update without a central server.", false),
    ("bench", "maint", "Measures payment throughput against your own test nodes (<code>--nodes</code>, <code>--txs</code>, <code>--streams</code>). Don't point it at public nodes.", false),
    ("attack-audit", "maint", "Sends deliberately invalid transactions to your own test nodes and checks every one is refused. Don't point it at public nodes.", false),
    ("export-watch-key", "wallet", "Exports a read-only <code>xcrwatch1:…</code> watch-only audit descriptor (optional <code>--handle</code>, <code>--out</code>) so an auditor or treasury monitor can verify public and private stealth balances and memos with zero spending keys on disk.", false),
    ("import-watch-key", "wallet", "Saves a <code>xcrwatch1:…</code> watch-only audit descriptor (read from stdin <code>-</code>, an owner-only file, or hidden prompt) into a local watch file with zero spending keys.", false),
    ("watch-balance", "records", "Queries a watch-only descriptor file's public account balance and unspent stealth outputs with memos (pass <code>--certified</code> with <code>--checkpoint-file</code> or <code>--committee-root</code> to verify against Suite <code>0x04</code> recursive checkpoints).", false),
    ("watch-tax-export", "records", "Exports a watch-only treasury audit CSV from an <code>xcrwatch1:</code> watch file without any spending keys on disk (supports <code>--certified</code> checkpoint verification).", false),
    ("guardian", "wallet", "Manages the wallet's Safety Vault guardian via subcommands: <code>status</code> (generation, remaining WOTS+ leaves and rotation readiness), <code>register</code> (stateless <code>SLH-DSA-256s</code> by default, or <code>--legacy-wots</code>), <code>rotate</code> (zero-gap proactive upgrade), and <code>authorize</code> (signs a vault recovery or cancel authorization).", false),
    ("guardian-status", "wallet", "Same as <code>guardian status</code>: shows on-chain Safety Vault guardian status, generation, remaining one-time signatures and zero-gap rotation guidance.", false),
    ("guardian-register", "wallet", "Same as <code>guardian register</code>: registers a stateless post-quantum Safety Vault guardian (<code>--stateless</code>, <code>--scheme</code>) or a legacy stateful WOTS+ guardian (<code>--legacy-wots</code>).", false),
    ("guardian-rotate", "wallet", "Same as <code>guardian rotate</code>: proactively rotates the Safety Vault guardian to stateless <code>SLH-DSA-256s</code> with zero unprotected gap.", false),
    ("guardian-authorize", "wallet", "Same as <code>guardian authorize</code>: signs a Safety Vault recovery or cancellation authorization (<code>--memo</code>) with the active guardian key.", false),
    ("revive-account", "wallet", "Revives an archived <code>RootOnly</code> account on chain by presenting its archived account leaf (<code>--leaf-hex</code> or <code>--leaf-file</code>) and Merkle inclusion proof (<code>--proof-hex</code> or <code>--proof-file</code>) against <code>--archive-root</code>.", false),
    ("multisig-escape", "wallet", "Registers or executes a threshold post-quantum multisig escape policy via <code>register</code> (<code>--policy</code>, <code>--signer-wallets</code>, <code>--escape-policy-file</code>) and <code>rotate</code> (<code>--account</code>, <code>--previous-pubkey</code>, <code>--generation</code>, <code>--effective-epoch</code>, <code>--escape-shares-file</code>).", false),
    ("reserves-build", "records", "Builds a private Proof of Reserves report from a customer liabilities CSV (<code>--liabilities</code>, <code>--label</code>, one or more <code>--wallet</code> files, optional <code>--pad</code>), writing a publishable report (<code>--out</code>) and per-customer inclusion proofs (<code>--entries-out</code>).", false),
    ("reserves-verify", "records", "Verifies a published Proof of Reserves report (<code>--report</code> file or URL) against live on-chain balances, and optionally checks your own customer inclusion entry (<code>--entry</code>, <code>--customer-id</code>, <code>--balance</code>).", false),
    ("pay-with-receipt", "pay", "Pays a recipient (<code>--to</code>, <code>--amount</code>) and creates an off-chain payment receipt, optionally embedding Travel Rule / IVMS101 details (<code>--travel-rule</code>) and a private return address (<code>--return-address</code>) for refunds.", false),
    ("receipt-accept", "pay", "Verifies an incoming payment receipt (<code>--receipt</code> code or file) against the node and saves it to the wallet's encrypted receipt book.", false),
    ("receipts", "records", "Lists saved payment receipts from this wallet's encrypted local receipt book, with optional IVMS101 Travel Rule JSON (<code>--ivms101</code>). Reads only local files.", false),
    ("refund", "pay", "Sends a private refund (<code>--amount</code>) back to the payer's return address recorded on an accepted receipt (<code>--receipt</code> 64-hex ID).", false),
    ("cash-link-create", "pay", "Locks <code>--amount</code> into a shareable PIN cash link (<code>https://…/claim#k=…</code> and <code>xcrcash1_…</code>, optionally protected with <code>--pin -</code> or <code>--pin-file</code> and <code>--expires-in</code>) for someone who may not have a wallet yet.", false),
    ("cash-link-show", "pay", "Inspects a cash link (<code>--link -</code> or owner-only file, optional <code>--pin</code>/<code>--pin-file</code>) and checks its live funding and claim state on chain.", false),
    ("cash-link-claim", "pay", "Claims a PIN cash link (<code>--link -</code> or owner-only file, plus <code>--pin</code>/<code>--pin-file</code> if protected) into this wallet.", false),
    ("cash-link-list", "pay", "Lists cash links created by this wallet and whether each is waiting, claimed or expired.", false),
    ("cash-link-take-back", "pay", "Reclaims expired, unclaimed cash links back into this wallet (a specific <code>--claim-id</code>, or every expired link this wallet created).", false),
    ("dtn-voucher", "pay", "Signs or claims delay-tolerant networking (DTN) offline vouchers for intermittent-connectivity relays: <code>sign</code> works offline (<code>--to</code>, <code>--amount</code>, <code>--from-epoch</code>, <code>--until-epoch</code>, <code>--max-hops</code>) and <code>claim</code> settles a voucher on chain (<code>--voucher-file</code>, <code>--hop-count</code>).", false),
    ("pool-pay-clean", "private", "Builds an unbroadcast shielded-pool payment (<code>--to</code>, <code>--amount</code>, <code>--out</code>) spending only notes proven to belong to a clean association set (<code>--clean-set</code>) with zero-knowledge Proofs of Innocence.", false),
    ("pool-accept-clean", "private", "Verifies every Proof of Innocence on a clean shielded payment (<code>--payment</code>) against your accepted clean sets or roots (<code>--clean-set</code>, <code>--clean-root</code>) and submits it to the network.", false),
    ("pool-carry-forward", "private", "For clean-set publishers: verifies an accepted clean payment (<code>--payment</code>), adds its outputs to <code>--clean-set</code> so recipients and change can prove clean again, and prints the new root. Needs no wallet.", false),
    ("legacy-revive", "private", "Sweeps a finalized account's shielded pool notes with an <code>xcrlegacy1_…</code> executor card (<code>--owner</code>, <code>--executor-key -|@file</code>), or revives a retired-era shielded note into the active era from a request file (<code>--request-file</code>).", false),
    ("stableswap-pool", "trade", "Adds or removes liquidity on a curve-aware AMM pool (<code>add</code> or <code>remove</code>, <code>--asset-id</code>, <code>--units</code>, <code>--amount</code>) using either a StableSwap amplification curve (<code>--amp</code>) or <code>--constant-product</code>.", false),
    ("pool-liquidity-curve", "trade", "Same as <code>stableswap-pool</code>.", false),
    ("stableswap", "trade", "Swaps against a StableSwap liquidity pool (<code>--pool-key</code>, <code>--buy</code> or <code>--sell</code>, <code>--amount-in</code> or <code>--amount</code>) with a mandatory slippage floor (<code>--min-units</code>).", false),
    ("batch-auction", "trade", "Participates in MEV-resistant commit–reveal uniform-price batch auctions via <code>commit</code>, <code>reveal</code>, <code>sign-order</code> (offline order signing) and <code>clear</code> (clears signed orders for <code>--asset-id</code> and <code>--auction-id</code>).", false),
    ("atomic-bundle", "trade", "Submits a single-signature atomic multi-operation bundle (1 to 8 <code>--op &lt;opcode&gt;:&lt;payload_hex&gt;</code> steps with <code>--nonce</code>, <code>--expiry-epoch</code> and <code>--max-fee-bits</code>) where every step succeeds together or none apply.", false),
    ("mandate-create", "keys", "Creates a bounded on-chain recurring pull mandate (<code>&lt;payee&gt; &lt;max_xcr&gt; &lt;period_secs&gt; &lt;expires_unix&gt;</code> or <code>--to</code>, <code>--amount</code>, <code>--period-secs</code>, <code>--expires-unix</code>, optional <code>--undo-secs</code>) that lets a payee pull at most the per-period ceiling with an undo escrow window.", false),
    ("mandate-pull", "keys", "As the payee: pulls up to the period ceiling from an active recurring mandate (<code>&lt;mandate_id_hex&gt; &lt;amount_xcr&gt;</code>, or <code>0</code> to release a matured escrowed pull).", false),
    ("mandate-undo", "keys", "As the payer: reverses a recent recurring mandate pull while it is still inside its undo escrow window (<code>&lt;mandate_id_hex&gt;</code>).", false),
    ("mandate-cancel", "keys", "Cancels an active recurring mandate on chain immediately (<code>&lt;mandate_id_hex&gt;</code>) so no further pulls can occur.", false),
    ("mandate-list", "keys", "Lists on-chain recurring mandates for this wallet or a given address/<code>@handle</code>, showing ceilings, periods, undo windows and escrowed pulls.", false),
    ("agent-quota", "keys", "Manages consensus-enforced AI-agent spending quota policies via <code>set</code> (<code>--agent-pubkey</code>, <code>--max-epoch-bits</code>, <code>--max-tx-bits</code>, optional <code>--allowlist</code> and <code>--expiry-epoch</code>), <code>revoke</code>, and <code>spend</code> (<code>--owner</code>, <code>--to</code>, <code>--amount</code>, <code>--epoch</code>).", false),
    ("swap-maker", "chains", "Runs an automated non-custodial HTTP RFQ quote and atomic-swap responder between XCR and Bitcoin Lightning (<code>--bind</code>, <code>--sats-per-xcr</code>, <code>--max-per-swap-xcr</code>, <code>--min-spread-bps</code>, <code>--lnd-rest</code> + <code>--macaroon-file</code>; <code>--simulate-ln</code> on devnet/testnet only).", false),
    ("htlc-claim-spv", "chains", "Claims a cross-chain XCR HTLC (<code>--escrow-id</code>, <code>--preimage -|@file</code>) by supplying a Bitcoin SPV header-and-merkle claim witness (<code>--witness-file</code>) and raw Bitcoin transaction (<code>--raw-btc-tx-file</code>).", false),
    ("fee-market-4d", "node", "Queries the node's live 4-dimensional resource fee market (compute, bandwidth, state-growth and verification prices plus state bond per byte, with optional <code>--account</code> or <code>--object-id</code> bond lookup).", false),
    ("claim-cross-shard-receipt", "node", "Claims a finalized cross-shard transfer receipt on <code>--dest-shard</code> by presenting its canonical receipt bytes (<code>--receipt-file</code>), inclusion proof (<code>--proof-file</code>) and <code>--source-root</code>.", false),
    ("register-extension-rollup", "node", "Registers a ZK extension rollup on chain (<code>--extension-id</code>, <code>--state-root</code>, <code>--verifier-suite</code>, optional <code>--bond</code>, or canonical <code>--entry-file</code>).", false),
    ("submit-extension-batch-da", "node", "Submits an extension rollup state-transition batch with validity proof (<code>--proof-file</code>), 2D data-availability commitment (<code>--da-blob-root</code>, <code>--da-shred-count</code>) and cell samples (<code>--matrix-k</code>, <code>--da-samples-file</code>), plus optional <code>--withdrawal</code> payouts.", false),
    ("release-verify", "maint", "Verifies a signed desktop or archive release manifest (<code>--manifest</code> or positional file, optional binary/archive file, <code>--pubkey</code>, <code>--authority</code>, <code>--target</code>) offline against the pinned or specified release authority.", false),
    ("node-release-verify", "maint", "Verifies a signed post-quantum <code>XCR_NODE_RELEASE_V1</code> node release manifest and optional binary/chunk Merkle root (<code>--manifest</code>, <code>--binary</code>, <code>--target</code>, <code>--pubkey</code>, <code>--authority</code>) offline.", false),
];

/// Where several flags set the same value, the ones each command actually means.
const CLI_FLAG_HINTS: &[(&str, &[&str])] = &[
    ("htlc-lock", &["--hashlock"]),
    ("btc-htlc-script", &["--hashlock"]),
    ("unlock-genesis", &["--beacon"]),
    ("htlc-claim", &["--escrow-id"]),
    ("htlc-refund", &["--escrow-id"]),
    ("channel-tick", &["--channel-id"]),
    ("script-spend", &["--vault-id"]),
    ("token-send", &["--asset-id"]),
    ("token-send-fee-in-token", &["--asset-id"]),
    ("order-place", &["--asset-id"]),
    ("order-book", &["--asset-id"]),
    ("order-cancel", &["--order-id"]),
    ("swap", &["--asset-id"]),
    ("liquidity-add", &["--asset-id"]),
    ("liquidity-remove", &["--asset-id"]),
    ("pay-converting", &["--asset-id"]),
    ("burn-token", &["--asset-id"]),
    ("group-pledge-join", &["--group-pledge-id"]),
    ("group-pledge-finalize", &["--group-pledge-id"]),
    ("deed-send", &["--deed-id"]),
    ("deed-show", &["--deed-id"]),
    ("endorse-revoke", &["--endorsement-id"]),
    ("poll-vote", &["--poll-id"]),
    ("restricted-key-poll-vote", &["--poll-id"]),
    ("held-payment-claim", &["--claim-id"]),
    ("endorse-verify", &["--proof"]),
    ("check-cash", &["--check"]),
    ("check-cancel", &["--check"]),
    ("limited-key-revoke", &["--session-key"]),
    ("limited-key-pay", &["--session-key"]),
];

/// Flags a shared handler reads only for its sibling command.
const CLI_FLAG_SKIP: &[(&str, &[&str])] = &[("burn-xcr", &["--escrow-id", "--supply"])];

/// Plain summaries of the SDK modules: the `pub mod` files of `xcr-sdk/src/`, the modules of
/// other crates that `xcr-sdk/src/lib.rs` re-exports whole (`pub use xcr_contracts::{tokens, …};`,
/// `pub use xcr_secrets::admin_cookie;`), and its inline `pub mod … { pub use … }` modules.
const SDK_MODULES: &[(&str, &str)] = &[
    ("account_registration", "Opening an Account: only an account's own key may open it, signing over the address, configurable daily limit (<code>250 XCR/day</code> default instant-tap protection; raises or <code>No limit</code> later wait a 24-hour cooling-down period), test-network starting grant and <code>ChainDomain</code>."),
    ("address_check", "Look-alike address protection: is a recipient known, new, or made to look like one the wallet knows?"),
    ("admin_cookie", "Owner-only 256-bit loopback authentication cookie (<code>admin.cookie</code>) for local daemon lifecycle and release-seeding RPCs."),
    ("bolt11_swap", "Lightning invoices and Bitcoin/Litecoin P2WSH scripts for cross-chain swaps with XCR."),
    ("bundle_plans", "Plans a bundle (up to 16 steps that all happen or none do) in the wallet, before anything is signed."),
    ("bundles", "Atomic multi-step transaction bundles: every step settles together or none do."),
    ("burn_receipts", "Provable XCR and token burns with a public memo and verifiable receipt."),
    ("cancellable_sends", "Payments with a short cancel window, during which only the sender can take them back."),
    ("reed_solomon_backup", "Language-neutral Reed–Solomon <code>RS(44, 36)</code> numeric seed plate that self-heals corroded or misread groups over multi-century storage."),
    ("merchant_checkout", "What a shop hands a wallet: covered-fee requests, pay buttons and invoices priced in a local currency."),
    ("http_client", "A small plain-HTTP/1.1 client and flat JSON field helpers, for wallets talking to a shop or gateway on a local network."),
    ("cash_links", "PIN cash links (<code>xcrcash1_</code>): send XCR by a link in a message, built on held payments."),
    ("group_tabs", "Group tabs (<code>xcrgroup1_</code>): shared expenses as co-signed IOUs, settled with bundles."),
    ("estate_seal", "Estate seal (<code>xcrestate1_</code>): the inheritance kit split into K-of-N guardian cards."),
    ("recipient_shield", "New-recipient shield and co-pilot: large first-time payments go out cancellable, and a trusted person is told."),
    ("metered_cheques", "Metered cheques (<code>xcrmeter1_</code>): a ceiling for a pump, charger or hotel that the payee can cash only up to the running total the payer's device signed."),
    ("milestone_pledges", "Milestone pledges: a pot released in stages, which backers holding more than half of it can stop and have refunded."),
    ("cosigner_cancel", "A registered co-pilot who may cancel a cancellable send back to its sender, and never spend."),
    ("key_rotation", "The rule for changing an account's key without changing its address (active from Mainnet genesis under <code>KeyRotationRules::DEPLOYMENT</code>, with durable FORS escape keys and <code>ReplaceEscapeKey</code>)."),
    ("silent_sos", "Silent guardian SOS: a wallet opened with the duress PIN quietly tells chosen guardians, who can cancel the decoy vault's withdrawals with cancellations signed in advance."),
    ("cheques", "Cheques (<code>xcrcheck1_</code>): the payee takes up to a signed maximum."),
    ("cold_sign", "Cold signing for a key kept on an offline device: transfer requests (<code>xcrunsigned2_</code>, checked against the real recipient on the offline device; <code>xcrunsigned1_</code> still signs, unchecked), signed replies (<code>xcrsigned2_</code>, quantum-safe only, shown as several QR codes), and claims of private payments (<code>xcrview1_</code>, <code>xcrclaimreq1_</code>, <code>xcrclaimsig1_</code>). The seed signs in software, so the device is only as safe as it is kept offline. Public <code>address:</code> recipients and multisig claims are not supported yet, and the note is not covered by the signature."),
    ("credscript", "Scripts that lock XCR under simple, bounded conditions, such as an inheritance with a waiting period."),
    ("deeds", "One-of-a-kind deeds with an on-chain content fingerprint and an encrypted local wallet journal."),
    ("deposit_filter", "Per-account minimum deposit filters and optional approved-sender allowlists."),
    ("device_pairing", "Post-quantum ML-KEM-768 peer-to-peer device pairing (mutually-authenticated V2 <code>xcrpair2:</code> / <code>xcrpaired2:</code> and legacy V1 <code>xcrpair1_</code> / <code>xcrpairbundle1_</code>) with short spoken verification words."),
    ("drops", "Claimable multi-recipient XCR drops (<code>xcrdrop1_</code>) and creator reclaim after expiry."),
    ("duress_policy", "The duress PIN: the second slot of a wallet file holds random bytes or a decoy wallet sealed under the duress PIN, and older files migrate to <code>XCRENC06</code>."),
    ("desktop_update", "The signed update manifest Credits Desktop checks before installing an update."),
    ("endorsements", "Signed, revocable endorsements (<code>xcrclaim1_</code>) with only a commitment stored on chain."),
    ("family_accounts", "Family Accounts (shown as Family Pockets in the apps): a young person's wallet spends within a cap and end date a parent sets, and asks the parent for anything larger."),
    ("fors_leaf_store", "Crash-safe on-disk usage counter (<code>XCR_FORS_USED_SIGS_V1</code>) for hash-based FORS few-time escape keys, persisting reservations before signing so lifetime limits are never exceeded."),
    ("free_transfers", "The free daily transfers every funded wallet gets."),
    ("group_pledges", "Group pledges: all-or-nothing funding towards a goal."),
    ("guardian_keys", "Registering a fresh Safety Vault guardian key, a quantum-safe key whose one-time signatures can each be used once."),
    ("handles", "Paying a readable name: <code>.well-known/xcr-pay.json</code> lookups and the local address book."),
    ("held_payments", "Time-bound held payments that a recipient can claim or the sender can reclaim after the deadline."),
    ("hex", "Hex encoding and decoding."),
    ("history", "The wallet's encrypted activity log, and the tax CSV built from it."),
    ("htlc", "Hash-locked contracts for atomic swaps with Bitcoin, Litecoin and Lightning: secrets, preimage checks and lock signatures."),
    ("atomic_swap_offers", "Swap offers for atomic swaps with Bitcoin, Litecoin and Lightning, and when each counter-asset opens on mainnet."),
    ("keystore_v6", "Two-slot Argon2id password-encrypted wallet files (<code>XCRENC06</code>) and seeds that wipe themselves from memory."),
    ("keystore_legacy", "Wallet files written by earlier builds (<code>XCRSEED1</code>, <code>XCRENC01</code>–<code>XCRENC04</code>), kept readable so they open and move to <code>XCRENC06</code>."),
    ("key_file", "Versioned key-file headers: refusing a file from a newer version, and migrating an older one only after keeping a backup."),
    ("lanes", "Parallel payment lanes (several registers or scripts paying from one account at once), time-gated lane payments and lane advances."),
    ("inheritance", "Multi-recipient stealth-blinded Heartbeat Legacy Splits, proof-of-life check-ins and ML-KEM-768 512-byte encrypted personal messages."),
    ("light_client", "A light client that follows the network's certified state with very little memory."),
    ("session_keys", "Limited keys (<code>xcrlimitkey1_</code>) for apps and scripts: a key that can spend only up to a cap, to chosen recipients, until it expires."),
    ("fee_sponsorship", "Covered fees: someone else, such as a shop, pays a payment's network fee."),
    ("amm_pools", "Liquidity pools: adding and removing liquidity and constant-product swaps."),
    ("smart_order_router", "Best-price swaps across liquidity pools and the order book."),
    ("mnemonic", "The 24 recovery words."),
    ("multisig", "k-of-n multisig wallets over the cold-transfer flow."),
    ("release_authority", "The pinned keys every app, node and installer accepts a signed release from: the classical signature and a quantum-safe signature (one key, or a <code>k</code>-of-<code>n</code> policy) must both verify."),
    ("node_update", "Post-quantum signed multi-platform node release manifests (<code>XCR_NODE_RELEASE_V1</code>), <code>32 KiB</code> binary Merkle chunk proofs for P2P swarm distribution and deterministic canary rollout schedules."),
    ("order_book", "The order book, converting payments and fees paid in tokens."),
    ("token_payments", "Converting payments (pay in one token, the recipient gets another) and fees paid in tokens."),
    ("offline_allowance", "Offline allowances: a small amount set aside while online that a phone can spend in person with no internet."),
    ("owner_only", "Files and folders only the current OS user can open, for any secret a program keeps in a file."),
    ("ownership", "Proof that a wallet controls an address (<code>xcrown1_</code>), for exchanges."),
    ("paychan", "Payment channels for many tiny payments to one recipient."),
    ("payment_plans", "Plans a converting payment in the wallet, before anything is signed."),
    ("payment_receipts", "Receipts that travel from wallet to shop, never on chain: what a payment was for, with optional invoice details."),
    ("payment_uri", "<code>xcr:</code> payment requests and <code>xcr://claim#</code> claim links."),
    ("polls", "Advisory balance-weighted polls and delegation (practice network only; Mainnet has no polls)."),
    ("presigned_transfers", "Offline pre-signed lane transfers (<code>xcrpresigned1_</code> / <code>xcrpresigned2_</code>) that stay valid while the account keeps spending on other lanes."),
    ("subscription_schedules", "Bounded subscription schedules of pre-signed payments, cancellable at any time, and pay button JSON."),
    ("oracle_feeds", "Reference prices: signed price reports and their trimmed median."),
    ("fiat_indexed_pay", "Converting a local-currency amount to XCR and signing a payment priced in a local currency."),
    ("qr", "A QR code encoder, with SVG and terminal output."),
    ("recipient", "Strict parsing of whatever someone pastes as a recipient."),
    ("recurring_mandates", "Capped recurring pull mandates with per-period ceilings, total caps, and instant payer cancellation."),
    ("reserves", "Private proof of reserves: show you hold at least what you owe customers, without showing any customer's balance."),
    ("restricted_keys", "Consensus-enforced poll-only and price-banded trade-only keys that can never withdraw funds."),
    ("seed_version", "Telling current seeds from guessable ones made by earlier builds."),
    ("segmented_store", "Crash-safe, owner-only, rolling-segment append log with optional per-record ChaCha20-Poly1305 AEAD encryption for long-lived wallet and merchant logs."),
    ("shamir", "Splitting a seed into guardian shares, any k of n of which restore it."),
    ("multipart_qr", "Long codes, such as quantum-safe signed payments, in numbered parts that fit QR codes and text messages."),
    ("subscriptions", "Recurring payments the payer runs; nothing can pull money."),
    ("terminal_sanitize", "Strips ANSI/OSC escape sequences, C0/C1 control characters, and Unicode BiDi overrides before displaying untrusted text in a terminal."),
    ("tokens", "Fixed-supply tokens anyone can issue."),
    ("vault", "On-chain 24-hour Safety Vault deposit, queued withdrawal and zero-fee guardian/owner cancellation digests."),
    ("vault_ledger", "The on-device Safety Vault ledger shared by Credits Desktop and Credits Mobile."),
    ("wallet_keys", "How a wallet's keys are derived from its seed."),
    ("wallet_notebook", "The wallet's private notebook on the device: contacts, paid addresses, envelopes and alert settings."),
    ("watch_only", "Watch-only audit descriptors (<code>xcrwatch1:</code>): balance verification and stealth memo scanning with zero spend keys on disk."),
    ("wots_leaf_store", "Crash-safe storage for one-time signature keys, so none is ever used twice."),
];

/// Gateway JSON-RPC methods.
const JSONRPC_DOCS: &[(&str, &str)] = &[
    ("xcr_chainInfo", "Live figures from the gateway's node: epoch, supply, burned fees, finalized transactions, active nodes and peers."),
    ("xcr_getBalance", "An account's balance and nonce, with the Merkle proof the gateway checked them against."),
    ("xcr_getMerkleProof", "The same answer as <code>xcr_getBalance</code>, for when you want the raw proof."),
    ("xcr_supplyCheck", "Accounts for every coin: balances, waiting payments, locked contracts and burns, and lists group pledges."),
    ("xcr_getTokens", "The tokens issued on the network."),
    ("xcr_simulateScript", "Evaluates a script against a witness without sending anything or paying a fee."),
    ("xcr_resolveName", "Looks up an <code>@name.xcr</code> handle."),
    ("xcr_getOrderbook", "The open orders on the order book."),
    ("xcr_getDeeds", "Deeds and endorsements."),
    ("xcr_getPolls", "Advisory polls and their tallies. Practice network only: mainnet has no polls."),
    ("xcr_getLiquidityPools", "Liquidity pools and reference prices."),
    ("xcr_getPrices", "The same answer as <code>xcr_getLiquidityPools</code>."),
    ("xcr_sendRawTransaction", "Submits a signed transaction given as hex, for example from <code>xcr-cli raw-lane-hex</code>."),
];

/// Query parameters an endpoint reads outside its own match arm (in a helper it calls), so the
/// arm scrape cannot see them. Each name must still be read, as `query_param(query, "name"` or
/// `"name"`, in the first of the files named here that exists, so a hint cannot outlive the code.
const HTTP_PARAM_HINTS: &[(&str, &str, &[&str], &[&str])] = &[
    // A shop's signed checkout intent (`CheckoutIntent::from_query`), and the operator's own
    // amount on the admin listener (`parse_amount_or_chips`).
    (
        "GET",
        "/api/invoice-uri",
        &["crates/xcr-contracts/src/gateway_interop.rs"],
        &["invoice", "amount_bits", "expires", "sig"],
    ),
    (
        "GET",
        "/api/invoice-uri",
        &["crates/xcr-gateway/src/headless_session.rs"],
        &["amount"],
    ),
    (
        "GET",
        "/api/checkout-status",
        &["crates/xcr-contracts/src/gateway_interop.rs"],
        &["invoice", "amount_bits", "expires", "sig"],
    ),
];

/// Gateway HTTP endpoints (live wallet mode). Public integration endpoints get a row in the
/// reference table; internal operator/desk endpoints are listed beneath it.
const HTTP_DOCS: &[(&str, &str, &str)] = &[
    ("GET", "/embed/xcr-checkout.js", "The pay button script. Put it on a page with a <code>.xcr-pay-button</code> element."),
    ("GET", "/embed/xcr-micropass.js", "The <code>&lt;xcr-micropass&gt;</code> web component script. Embed it on a page so visitors' wallets can pay tiny <code>HTTP 402</code> challenges within a per-site budget with no login or cookies."),
    ("GET", "/api/invoice-uri", "A payment request to this wallet: <code>{\"uri\",\"invoice\"}</code>. An invoice on the public address needs the shop's signed checkout intent (<code>invoice</code>, <code>amount_bits</code>, <code>expires</code>, <code>sig</code>; <a href=\"../accept-payments/#pay-buttons\">pay buttons</a>): <code>403</code> if it is missing, altered or expired, <code>409</code> if the invoice is already open at another price. The operator address takes <code>amount</code> instead. <code>cover=1</code> offers to pay the customer's network fee."),
    ("GET", "/api/qr.svg", "A QR code (SVG) for <code>data</code>, or for this wallet's receiving code if it's left out."),
    ("GET", "/api/checkout-status", "Whether a payment for the reference <code>inv</code> has arrived (its memo is the reference, or starts with it and <code>: </code>): <code>{\"paid\":true,\"amount\",\"invoice\"}</code> or <code>{\"paid\":false}</code>. It is paid only once what arrived reaches the invoice's signed price; the page passes the same checkout intent, so an invoice is still known after the gateway restarts."),
    ("GET", "/api/pay-button", "A pay button (<code>xcr-pay-button-v1</code> JSON) that pays <code>amount</code> to this shop's wallet with <code>label</code> as the note, plus a 1.00 XCR tip choice. On the public <code>--http</code> address <code>?to=</code> is refused with <code>403</code> so nobody can rewrite where your pay button sends money; the loopback operator address accepts <code>to</code>."),
    ("GET", "/.well-known/xcr-pay.json", "This wallet's receiving address, so wallets can pay <code>user@your-host</code>."),
    ("POST", "/rpc", "JSON-RPC 2.0, on the loopback operator address (<code>--admin-http</code>, alias <code>--wallet-http</code>) only, authenticated with <code>Authorization: Bearer &lt;operator-token&gt;</code>. See the methods above."),
    ("POST", "/api/cover-fee", "Takes a customer's <code>xcrfeecover1_…</code> request (the request body), adds the shop's fee and submits the payment. Only payments to this wallet are covered."),
    ("POST", "/mcp", "Model Context Protocol (<code>MCP 2025-03-26</code> JSON-RPC 2.0) server for AI agents: <code>initialize</code>, <code>ping</code>, <code>tools/list</code> and <code>tools/call</code> over a scoped agent budget. On the loopback operator address (<code>--admin-http</code>, alias <code>--wallet-http</code>) only, authenticated with the operator token or the MCP-only <code>&lt;wallet&gt;.agent-token</code>."),
    ("GET", "/api/402/challenge", "Issues a single-use <code>HTTP 402 Payment Required</code> challenge (<code>WWW-Authenticate: XCR-402 …</code>) for <code>resource</code> at <code>amount</code> or <code>chips</code>."),
    ("GET", "/api/402/verify", "Verifies and redeems a single-use <code>Authorization: XCR-402 …</code> (or <code>X-XCR-Payment</code>) receipt once the matching payment has settled."),
    ("GET", "/api/402/stream/challenge", "Issues a metered payment-channel <code>HTTP 402</code> stream challenge (<code>WWW-Authenticate: XCR-402-Stream …</code>) describing the per-unit price, voucher interval, credit window and upstream terms for <code>resource</code> (configured with <code>--stream</code>)."),
    ("POST", "/api/402/stream/open", "Opens a metered payment-channel stream session from a JSON open request (channel ID, resource name and opening voucher) and returns the <code>session</code> ID."),
    ("GET", "/api/402/stream", "Streams the paid upstream response over HTTP/1.1 chunked transfer encoding for an open <code>session</code> (also accepts <code>POST /api/402/stream</code> to forward a request body such as an AI inference prompt), pausing if voucher credit runs out."),
    ("POST", "/api/402/stream/voucher", "Advances a running stream <code>session</code> by submitting the next signed cumulative payment-channel voucher (<code>xcrchan1_…</code>) in the request body."),
    ("GET", "/api/402/stream/status", "Returns live metered accounting for a stream <code>session</code>: delivered units, paid bits, remaining credit and settlement state."),
    ("POST", "/api/402/stream/close", "Closes a metered stream <code>session</code> cleanly and settles the highest accepted payment-channel voucher on chain."),
];

// ---------------------------------------------------------------------------------------------
// Small text helpers
// ---------------------------------------------------------------------------------------------

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

/// Doc-comment Markdown to inline HTML: `code`, **bold** (dropped), [links](…) (text kept),
/// [`Item`] intra-doc links (kept as code).
fn md_inline(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '`' {
            if let Some(end) = chars[i + 1..].iter().position(|&x| x == '`') {
                let code: String = chars[i + 1..i + 1 + end].iter().collect();
                out.push_str("<code>");
                out.push_str(&esc(&code));
                out.push_str("</code>");
                i += end + 2;
                continue;
            }
        }
        if c == '*' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            continue;
        }
        if c == '[' {
            // [text](url) or [text]
            if let Some(close) = chars[i + 1..].iter().position(|&x| x == ']') {
                let inner: String = chars[i + 1..i + 1 + close].iter().collect();
                let after = i + 1 + close + 1;
                let mut next = after;
                if chars.get(after) == Some(&'(') {
                    if let Some(pc) = chars[after..].iter().position(|&x| x == ')') {
                        next = after + pc + 1;
                    }
                }
                out.push_str(&md_inline(&inner));
                i = next;
                continue;
            }
        }
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

/// The first paragraph of a doc comment, joined into one line.
fn first_paragraph(doc: &[String]) -> String {
    let mut parts = Vec::new();
    for l in doc {
        let t = l.trim();
        if t.is_empty() {
            if parts.is_empty() {
                continue;
            }
            break;
        }
        if t.starts_with("```") || t.starts_with('#') {
            break;
        }
        parts.push(t.to_owned());
    }
    parts.join(" ")
}

/// Strips HTML tags (for the search index, meta text and the sidebar's contents). The result is
/// plain text: entities are turned back into the characters they stand for, so whatever writes it
/// into a page must escape it again (`esc`).
fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn slug(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            o.push(c.to_ascii_lowercase());
        } else if !o.ends_with('-') && !o.is_empty() {
            o.push('-');
        }
    }
    o.trim_end_matches('-').to_owned()
}

/// Active crate-name alias (`xcr-keys` repo houses `crates/xcr-operator-keys`).
const CRATE_RENAMES: &[(&str, &str)] = &[
    ("xcr-operator-keys", "xcr-keys"),
];

/// The 5 workspace crates of the xcr-gateway repository.
const GATEWAY_CRATES: &[&str] = &["xcr-gateway", "xcr-http-kit", "xcr-http402", "xcr-merchant-pos", "xcr-tx-broadcaster"];

/// The workspace crates of the xcr-ui repository.
const UI_CRATES: &[&str] = &["xcr-ui", "xcr-multichain"];

/// The 6 workspace crates of the xcr-console repository.
const CONSOLE_CRATES: &[&str] = &["xcr-console", "xcr-console-sys", "xcr-console-render", "xcr-console-node", "xcr-console-wallet", "xcr-console-ui"];

/// The folders xcr-protocol groups its 14 crates in.
const PROTOCOL_GROUPS: &[&str] = &["primitives", "messages", "crypto", "proofs", "consensus", "ledger", "contracts", "sys"];

fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var(name).ok().filter(|p| !p.is_empty()).map(PathBuf::from)
}

fn core_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_CORE_DIR") {
        return p;
    }
    for cand in ["../credits/core", ".", "../xcr-core"] {
        let p = PathBuf::from(cand);
        if p.join("crates/xcr-cli/src/main.rs").exists() {
            return p;
        }
    }
    PathBuf::from("../credits/core")
}

fn gateway_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_GATEWAY_DIR") {
        return p;
    }
    for cand in [
        "../credits/services/services/gateway",
        "../xcr-services/services/gateway",
        ".",
        "../xcr-gateway",
    ] {
        let p = PathBuf::from(cand);
        if p.join("crates/xcr-http-kit/src/jsonrpc.rs").exists() {
            return p;
        }
    }
    PathBuf::from("../credits/services/services/gateway")
}

/// Whether `p` holds the protocol crates.
fn is_protocol_root(p: &Path) -> bool {
    p.join("crates/messages/xcr-wire-protocol/src/rpc.rs").exists()
}

/// The protocol checkout: `XCR_PROTOCOL_DIR`, else `../credits-protocol`, `../xcr-protocol`, or `.`.
fn protocol_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_PROTOCOL_DIR") {
        return p;
    }
    for cand in ["../credits-protocol", "../xcr-protocol", "."] {
        let p = PathBuf::from(cand);
        if is_protocol_root(&p) {
            return p;
        }
    }
    PathBuf::from("../credits-protocol")
}

/// The xcr-ui checkout (inside `credits/apps` or `xcr-apps`).
fn ui_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_UI_DIR") {
        return p;
    }
    for cand in ["../credits/apps/crates/xcr-ui", "../xcr-apps/crates/xcr-ui"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("../credits/apps/crates/xcr-ui")
}

/// The xcr-mobile checkout (inside `credits/apps` or `xcr-apps`).
fn mobile_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_MOBILE_DIR") {
        return p;
    }
    for cand in ["../credits/apps/apps/mobile", "../xcr-apps/apps/mobile"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("../credits/apps/apps/mobile")
}

/// The xcr-keys checkout (inside `credits/core` or `xcr-core`).
fn operator_keys_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_KEYS_DIR") {
        return p;
    }
    for cand in ["../credits/core/crates/xcr-keys", "../xcr-core/crates/xcr-keys"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("../credits/core/crates/xcr-keys")
}

/// The xcr-console checkout (inside `credits/core` or `xcr-core`).
fn console_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_CONSOLE_DIR") {
        return p;
    }
    for cand in ["../credits/core/crates/xcr-console", "../xcr-core/crates/xcr-console"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("../credits/core/crates/xcr-console")
}

/// The xcr-web-wallet checkout (inside `credits/apps` or `xcr-apps`).
fn web_wallet_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_WEB_WALLET_DIR") {
        return p;
    }
    for cand in ["../credits/apps/apps/web-wallet", "../xcr-apps/apps/web-wallet"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("../credits/apps/apps/web-wallet")
}

/// The xcr-explorer checkout (inside `credits/services` or `xcr-services`).
fn explorer_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_EXPLORER_DIR") {
        return p;
    }
    for cand in ["../credits/services/services/explorer", "../xcr-services/services/explorer"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("../credits/services/services/explorer")
}

/// The names to look a crate up under (`CRATE_RENAMES`).
fn crate_candidates(name: &str) -> Vec<&str> {
    if let Some((new, old)) = CRATE_RENAMES.iter().find(|(new, old)| name == *new || name == *old) {
        return vec![*new, *old];
    }
    vec![name]
}

/// Finds a source file given as `crates/<crate>/<tail>` (or `crates/<group>/<crate>/<tail>` for
/// a protocol crate) in whichever checkout holds that crate: xcr-gateway's crates in the gateway
/// checkout, `xcr-web-wallet`, `xcr-explorer`, `xcr-ui`, `xcr-mobile`, `xcr-console`, and
/// `xcr-keys` in their checkouts, and the rest in xcr-core or, under any group folder,
/// xcr-protocol. If nothing exists, returns the first place tried, so the error names where the
/// file was expected.
fn resolve_source_path(path: &str) -> PathBuf {
    let Some(rest) = path.strip_prefix("crates/") else {
        return PathBuf::from(path);
    };
    let Some((first, tail)) = rest.split_once('/') else {
        return core_root().join(path);
    };
    // A protocol path written with its group folder: the crate is looked up in every group.
    let (krate, tail) = match tail.split_once('/') {
        Some((k, t)) if PROTOCOL_GROUPS.contains(&first) && k.starts_with("xcr-") => (k, t),
        _ => (first, tail),
    };
    let mut first_tried: Option<PathBuf> = None;
    for name in crate_candidates(krate) {
        let mut places = Vec::new();
        if name == "xcr-web-wallet" {
            let ww = web_wallet_root();
            places.push(ww.join("crates/xcr-web-wallet").join(tail));
            places.push(ww.join(tail));
        } else if name == "xcr-explorer" {
            let ex = explorer_root();
            places.push(ex.join("crates/xcr-explorer").join(tail));
            places.push(ex.join(tail));
        } else if GATEWAY_CRATES.contains(&name) {
            places.push(gateway_root().join("crates").join(name).join(tail));
        } else if name == "xcr-mobile" {
            let mob = mobile_root();
            places.push(mob.join("crates/xcr-mobile").join(tail));
            places.push(mob.join(tail));
        } else if UI_CRATES.contains(&name) {
            places.push(ui_root().join("crates").join(name).join(tail));
        } else if CONSOLE_CRATES.contains(&name) {
            places.push(console_root().join("crates").join(name).join(tail));
        } else if name == "xcr-operator-keys" || name == "xcr-keys" {
            let ok = operator_keys_root();
            places.push(ok.join("crates").join(name).join(tail));
            places.push(ok.join(tail));
        } else {
            places.push(core_root().join("crates").join(name).join(tail));
            let proto = protocol_root().join("crates");
            places.extend(PROTOCOL_GROUPS.iter().map(|g| proto.join(g).join(name).join(tail)));
        }
        for p in places {
            if p.exists() {
                return p;
            }
            first_tried.get_or_insert(p);
        }
    }
    first_tried.unwrap_or_else(|| core_root().join(path))
}

/// Reads the first of `candidates` (current path first, legacy paths after) that exists and
/// contains `marker`, returning its path and text.
fn read_first(candidates: &[&str], marker: &str) -> (String, String) {
    for c in candidates {
        let p = resolve_source_path(c);
        if let Ok(text) = fs::read_to_string(&p)
            && text.contains(marker)
        {
            return ((*c).to_owned(), text);
        }
    }
    die(&format!("none of {candidates:?} contains `{marker}`"))
}

/// Counts workspace member entries in `<dir>/Cargo.toml`, if present.
fn workspace_member_count(dir: &Path) -> Option<usize> {
    let manifest = fs::read_to_string(dir.join("Cargo.toml")).ok()?;
    let start = manifest.find("members = [")?;
    let end = start + manifest[start..].find(']')?;
    Some(
        manifest[start..end]
            .lines()
            .filter(|l| l.trim().starts_with('"'))
            .count(),
    )
}

/// Counts the `"crates/…"` workspace members in `<dir>/Cargo.toml`, if present.
fn workspace_crate_count(dir: &Path) -> Option<usize> {
    let manifest = fs::read_to_string(dir.join("Cargo.toml")).ok()?;
    let start = manifest.find("members = [")?;
    let end = start + manifest[start..].find(']')?;
    Some(
        manifest[start..end]
            .lines()
            .filter(|l| l.trim().starts_with("\"crates/"))
            .count(),
    )
}

fn services_root() -> PathBuf {
    if let Some(p) = env_dir("XCR_SERVICES_DIR") {
        return p;
    }
    for cand in ["../credits/services", "../xcr-services"] {
        let p = PathBuf::from(cand);
        if p.join("Cargo.toml").exists() {
            return p;
        }
    }
    PathBuf::from("../credits/services")
}

/// The crates of xcr-core's workspace, from the `members` list of its `Cargo.toml`.
fn core_crates() -> Vec<String> {
    let path = core_root().join("Cargo.toml");
    let manifest = fs::read_to_string(&path).unwrap_or_else(|e| die(&format!("{}: {e}", path.display())));
    let start = manifest.find("members = [").unwrap_or_else(|| die("xcr-core Cargo.toml: no workspace members"));
    let end = start + manifest[start..].find(']').unwrap_or_else(|| die("xcr-core Cargo.toml: unterminated members"));
    manifest[start..end]
        .lines()
        .filter_map(|l| l.trim().strip_prefix("\"crates/"))
        .map(|l| l.trim_end_matches(',').trim_end_matches('"').to_owned())
        .collect()
}

/// Every "<number> crates" (also "<number> Rust/workspace/protocol/rules/gateway/console crates"
/// and "<number> crates in <repo>") in this repository's README, docs and site files must give the
/// true crate count of the workspace it names (defaulting to xcr-core when unnamed), so a page
/// can't keep an old number after a workspace gains or splits a crate.
fn crate_count_errors(core_members: &[String]) -> Vec<String> {
    let core_total_n = core_members.len();
    let core_direct_n = core_members.iter().filter(|m| !m.contains('/')).count();
    let folded_console_n = core_members.iter().filter(|m| m.starts_with("xcr-console/")).count();
    let proto_n = workspace_crate_count(&protocol_root());
    let gw_n = workspace_crate_count(&gateway_root());
    let console_n = workspace_crate_count(&console_root())
        .or_else(|| (folded_console_n > 0).then_some(folded_console_n));
    let ui_n = workspace_crate_count(&ui_root());
    let services_n = workspace_member_count(&services_root());

    let mut errs = Vec::new();
    let mut files = vec![PathBuf::from("README.md")];
    let mut dirs = vec![PathBuf::from("docs"), PathBuf::from("web")];
    let rustdoc_crates_dir = PathBuf::from(format!("{SITE}/rustdoc/crates"));
    while let Some(d) = dirs.pop() {
        for ent in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = ent.path();
            if p.is_dir() {
                if p != rustdoc_crates_dir {
                    dirs.push(p);
                }
            } else if p.extension().is_some_and(|x| x == "md" || x == "html") {
                files.push(p);
            }
        }
    }
    files.sort();
    for f in files {
        let Ok(text) = fs::read_to_string(&f) else { continue };
        let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == '>' || c == '(').filter(|w| !w.is_empty()).collect();
        for (i, w) in words.iter().enumerate() {
            if !(w.starts_with("crates") && w[6..].chars().all(|c| !c.is_alphanumeric())) || i == 0 {
                continue;
            }
            let mut j = i - 1;
            let qualifier = words[j];
            if matches!(qualifier, "Rust" | "workspace" | "protocol" | "rules" | "gateway" | "console") && j > 0 {
                j -= 1;
            }
            let num = words[j].trim_start_matches("**");
            let Ok(found) = num.parse::<usize>() else { continue };

            // Determine which repository the count describes, from the adjective or `in <repo>`.
            let after_repo = if matches!(words.get(i + 1), Some(&"in" | &"of")) {
                words[i + 2..words.len().min(i + 5)].join(" ")
            } else {
                String::new()
            };
            let (repo_label, expected) = if matches!(qualifier, "protocol" | "rules")
                || after_repo.contains("xcr-protocol")
                || after_repo.contains("credits-protocol")
            {
                ("xcr-protocol", proto_n)
            } else if qualifier == "gateway" || after_repo.contains("xcr-gateway") {
                ("xcr-gateway", gw_n)
            } else if qualifier == "console" || after_repo.contains("xcr-console") {
                ("xcr-console", console_n)
            } else if after_repo.contains("xcr-ui") {
                ("xcr-ui", ui_n)
            } else if after_repo.contains("xcr-services") {
                ("xcr-services", services_n)
            } else if matches!(words.get(i + 1), Some(&"across")) {
                continue;
            } else if found == core_direct_n || found == core_total_n {
                continue;
            } else {
                ("xcr-core", Some(core_total_n))
            };
            if let Some(exp) = expected
                && found != exp
            {
                errs.push(format!("{}: says \"{found} {}\", but {repo_label} has {exp} crates", f.display(), words[j + 1..=i].join(" ")));
            }
        }
    }
    errs
}

fn read(path: &str) -> String {
    let resolved = resolve_source_path(path);
    fs::read_to_string(&resolved)
        .unwrap_or_else(|e| die(&format!("can't read {} ({path}): {e}", resolved.display())))
}

fn die(msg: &str) -> ! {
    eprintln!("dev-site: {msg}");
    process::exit(1);
}

fn is_ident_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Whole-word search for an identifier.
fn has_ident(text: &str, ident: &str) -> bool {
    let b = text.as_bytes();
    let mut start = 0;
    while let Some(pos) = text[start..].find(ident) {
        let i = start + pos;
        let j = i + ident.len();
        let before_ok = i == 0 || !is_ident_char(b[i - 1]);
        let after_ok = j >= b.len() || !is_ident_char(b[j]);
        if before_ok && after_ok {
            return true;
        }
        start = i + 1;
    }
    false
}

/// All quoted strings matching `prefix…` in `text`, in order.
fn quoted_with_prefix(text: &str, prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let pat = format!("\"{prefix}");
    let mut start = 0;
    while let Some(pos) = text[start..].find(&pat) {
        let i = start + pos + 1;
        if let Some(end) = text[i..].find('"') {
            out.push(text[i..i + end].to_owned());
            start = i + end + 1;
        } else {
            break;
        }
    }
    out
}

/// Index of the `}` matching the `{` at `open`, skipping strings, chars and comments.
fn block_end(src: &str, open: usize) -> usize {
    let b = src.as_bytes();
    assert_eq!(b[open], b'{');
    let mut depth = 0i32;
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'r' if (b.get(i + 1) == Some(&b'#') || b.get(i + 1) == Some(&b'"'))
                && (i == 0 || !is_ident_char(b[i - 1])) =>
            {
                let mut hashes = 0;
                let mut j = i + 1;
                while b.get(j) == Some(&b'#') {
                    hashes += 1;
                    j += 1;
                }
                if b.get(j) == Some(&b'"') {
                    let closing: String = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
                    let rest = &src[j + 1..];
                    i = j + 1 + rest.find(&closing).unwrap_or(rest.len()) + closing.len() - 1;
                }
            }
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'\'' => {
                // char literal ('x', '\n', '{') or a lifetime ('a)
                if b.get(i + 1) == Some(&b'\\') {
                    i += 2;
                    while i < b.len() && b[i] != b'\'' {
                        i += 1;
                    }
                } else if b.get(i + 2) == Some(&b'\'') {
                    i += 2;
                }
            }
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
        i += 1;
    }
    die("unbalanced braces");
}

/// The body of `fn name(` (from `{` to the matching `}`).
fn fn_body<'a>(src: &'a str, header: &str) -> Option<&'a str> {
    let at = src.find(header)?;
    let open = at + src[at..].find('{')?;
    Some(&src[open..=block_end(src, open)])
}

// ---------------------------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------------------------

struct CliOpt {
    flags: Vec<String>,
    var: String,
    takes_value: bool,
}

struct CliCmd {
    name: String,
    vars: BTreeSet<String>,
    /// Text of the handler (for flag hints that appear in messages).
    text: String,
    /// Dedicated flags parsed by early-dispatched commands outside `main`'s shared `CliOpts` loop.
    extra_flags: Vec<(String, String)>,
}

struct Cli {
    opts: Vec<CliOpt>,
    defaults: BTreeMap<String, String>,
    cmds: Vec<CliCmd>,
}

fn simplify_default(raw: &str) -> Option<String> {
    let r = raw.trim();
    for (pre, post) in [("PathBuf::from(\"", "\")"), ("String::from(\"", "\")"), ("\"", "\".parse().unwrap()")] {
        if let Some(x) = r.strip_prefix(pre).and_then(|x| x.strip_suffix(post)) {
            return Some(x.to_owned());
        }
    }
    if r == "String::new()" || r == "None" || r == "Vec::new()" || r == "false" {
        return None;
    }
    if r.chars().all(|c| c.is_ascii_digit() || c == '_') {
        return Some(r.replace('_', ""));
    }
    None
}

fn parse_cli() -> Cli {
    let src = read("crates/xcr-cli/src/main.rs");
    let main_at = src.find("fn main()").unwrap_or_else(|| die("xcr-cli: no fn main"));
    let opts_at = main_at + src[main_at..].find("let opts = CliOpts {").unwrap_or_else(|| die("xcr-cli: no CliOpts"));
    let pre = &src[main_at..opts_at];

    let mut defaults = BTreeMap::new();
    let mut known = BTreeSet::new();
    for line in pre.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("let mut ") {
            let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if let Some(eq) = rest.find(" = ") {
                let val = rest[eq + 3..].trim_end_matches(';');
                known.insert(name.clone());
                if let Some(d) = simplify_default(val) {
                    defaults.insert(name, d);
                }
            }
        }
    }

    // The option loop.
    let loop_at = pre.find("while i < args.len() {").unwrap_or_else(|| die("xcr-cli: no option loop"));
    let loop_open = loop_at + pre[loop_at..].find('{').unwrap();
    let loop_body = &pre[loop_open..=block_end(pre, loop_open)];
    let lines: Vec<&str> = loop_body.lines().collect();
    let mut opts: Vec<CliOpt> = Vec::new();
    let mut k = 0;
    let is_arm_start = |raw: &str| {
        let ind = raw.len() - raw.trim_start().len();
        let t = raw.trim_start();
        ind == 12 && (t.starts_with("\"--") || t.starts_with("flag @"))
    };
    while k < lines.len() {
        if is_arm_start(lines[k]) {
            let mut header = String::new();
            while k < lines.len() {
                let l = lines[k].trim();
                header.push(' ');
                header.push_str(l);
                k += 1;
                if l.contains("=>") {
                    break;
                }
            }
            let flags = quoted_with_prefix(&header, "--");
            let mut takes_value = header.contains("args.len()");
            let mut var = String::new();
            let mut arm_refuses = header.contains("=> fail(");
            while k < lines.len() {
                let raw = lines[k];
                let l = raw.trim();
                if is_arm_start(raw) || (raw.len() - raw.trim_start().len() == 12 && l.starts_with("other =>")) {
                    break;
                }
                if l.contains("args.get(i + 1)") {
                    takes_value = true;
                }
                if l.contains("process::exit(2)") || l.starts_with("fail(") {
                    arm_refuses = true;
                }
                if var.is_empty() {
                    // The first known variable this arm assigns or pushes to, anywhere on the line
                    // (`x = …`, `Ok(y) => x = Some(y)`, `x.push(…)`), including an assignment
                    // rustfmt has split after the `=` (`x =` at the end of the line).
                    let b = l.as_bytes();
                    let mut j = 0;
                    while j < b.len() && var.is_empty() {
                        if is_ident_char(b[j]) && (j == 0 || !is_ident_char(b[j - 1])) {
                            let ident: String = l[j..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                            let rest = &l[j + ident.len()..];
                            if known.contains(&ident)
                                && !ident.ends_with("_given")
                                && (rest.starts_with(" = ") || rest == " =" || rest.starts_with(".push("))
                            {
                                var = ident.clone();
                            }
                            j += ident.len().max(1);
                        } else {
                            j += 1;
                        }
                    }
                }
                k += 1;
            }
            // Network flags (`--testnet`, `--practice`, `--devnet`, `--mainnet`, `--network`) are
            // parsed before the loop (`network_from_args`), which only steps over them here.
            if var.is_empty()
                && flags
                    .iter()
                    .all(|f| matches!(f.as_str(), "--testnet" | "--practice" | "--devnet" | "--mainnet" | "--network"))
            {
                var = "use_testnet".into();
            }
            // A flag the CLI refuses on purpose (`"--words" => fail(...)` or removed flags) sets
            // nothing and is left off the pages.
            if var.is_empty() && arm_refuses {
                continue;
            }
            if var.is_empty() {
                die(&format!("xcr-cli: can't tell what {flags:?} sets"));
            }
            opts.push(CliOpt { flags, var, takes_value });
        } else {
            k += 1;
        }
    }

    // The command dispatch.
    let rest = &src[opts_at..];
    let m_at = rest.find("match cmd {").unwrap_or_else(|| die("xcr-cli: no dispatch"));
    let m_open = m_at + rest[m_at..].find('{').unwrap();
    let dispatch = &rest[m_open..=block_end(rest, m_open)];
    let dl: Vec<&str> = dispatch.lines().collect();
    let mut arms: Vec<(Vec<String>, String)> = Vec::new();
    for line in &dl[1..] {
        let indent = line.len() - line.trim_start().len();
        let t = line.trim();
        if indent == 8 && t.starts_with('"') {
            let head = t.split("=>").next().unwrap_or("");
            let names: Vec<String> = quoted_with_prefix(head, "").into_iter().collect();
            arms.push((names, format!("{t}\n")));
        } else if indent == 8 && t.starts_with("_ =>") {
            break;
        } else if let Some(last) = arms.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }

    // Command functions can also live in the modules main.rs declares (`mod x;` → src/x.rs
    // and its child modules src/x/*.rs, recursively), and the dispatch may name them by path.
    fn append_cli_module(out: &mut String, dir: &str, name: &str) {
        let file = format!("{dir}/{name}.rs");
        if !resolve_source_path(&file).exists() {
            return;
        }
        let mod_src = read(&file);
        out.push('\n');
        out.push_str(&mod_src);
        let subdir = format!("{dir}/{name}");
        for sub in mod_src.lines() {
            let t = sub.trim();
            let child = t
                .strip_prefix("pub mod ")
                .or_else(|| t.strip_prefix("mod "))
                .and_then(|r| r.strip_suffix(';'));
            if let Some(s) = child
                && s != "tests"
            {
                append_cli_module(out, &subdir, s);
            }
        }
    }
    let mut all_src = src.clone();
    for line in src.lines() {
        if let Some(m) = line.trim().strip_prefix("mod ").and_then(|r| r.strip_suffix(';')) {
            append_cli_module(&mut all_src, "crates/xcr-cli/src", m);
        }
    }

    let mut cmds = Vec::new();
    let mut seen_cmds: BTreeSet<String> = BTreeSet::new();
    for (names, text) in arms {
        let (body, vars) = if let Some(i) = text.find("cmd_") {
            let fname: String = text[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            let body = fn_body(&all_src, &format!("fn {fname}("))
                .unwrap_or_else(|| die(&format!("xcr-cli: no {fname}")))
                .to_owned();
            let mut vars = BTreeSet::new();
            if let Some(d) = body.find("let CliOpts {") {
                let end = d + body[d..].find('}').unwrap();
                for tok in body[d + 13..end].split(',') {
                    let f = tok.trim().split(':').next().unwrap_or("").trim();
                    if !f.is_empty() && f != ".." {
                        vars.insert(f.to_owned());
                    }
                }
            }
            let mut s = 0;
            while let Some(p) = body[s..].find("opts.") {
                let f: String = body[s + p + 5..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                vars.insert(f);
                s += p + 5;
            }
            (body, vars)
        } else {
            let vars = known.iter().filter(|v| has_ident(&text, v)).cloned().collect();
            (text.clone(), vars)
        };
        let mut vars: BTreeSet<String> = vars;
        if vars.contains("call_rpc") || vars.contains("call_with_failover") || vars.contains("explicit_node") {
            vars.insert("node_addr".into());
        }
        if vars.contains("require_amount") {
            vars.insert("amount_override".into());
            vars.insert("chips".into());
        }
        if vars.contains("require_recipient") {
            vars.insert("recipient".into());
        }
        if vars.contains("unlock_wallet") || vars.contains("wallet_session") {
            vars.insert("wallet_path".into());
        }
        if vars.contains("node_addr") {
            vars.insert("use_testnet".into());
        }
        if vars.contains("node_list") {
            vars.insert("use_testnet".into());
        }
        for n in names {
            if seen_cmds.insert(n.clone()) {
                cmds.push(CliCmd { name: n, vars: vars.clone(), text: body.clone(), extra_flags: Vec::new() });
            }
        }
    }

    // Early-dispatched subcommands intercepted before `CliOpts` in `run_cli_main`:
    // `merchant_cli`, `cash_link_cli`, `innocence_cli`, `commands::main_command`
    // (`wallet`, `bolt11_swaps`, `subscriptions`, `guardian`, `stage2`), and
    // `release-verify` / `node-release-verify`.
    parse_early_cli_commands(pre, &opts, &mut seen_cmds, &mut cmds);

    Cli { opts, defaults, cmds }
}

fn parse_const_str_array(src: &str, name: &str) -> Vec<String> {
    let pat = format!("const {name}:");
    let at = src.find(&pat).unwrap_or_else(|| die(&format!("xcr-cli: no {pat}")));
    let open = at + src[at..].find("= [").unwrap_or_else(|| die(&format!("xcr-cli: no array for {name}")));
    let close = open + src[open..].find("];").unwrap_or_else(|| die(&format!("xcr-cli: unterminated {name}")));
    quoted_with_prefix(&src[open..close], "")
}

fn is_network_or_help_flag(f: &str) -> bool {
    matches!(f, "--help" | "-h" | "--testnet" | "--practice" | "--devnet" | "--mainnet" | "--network")
}

fn is_flag_pattern_line(t: &str) -> bool {
    let rest = if let Some(r) = t.strip_prefix("flag @ (\"--") {
        r
    } else if let Some(r) = t.strip_prefix("flag @(\"--") {
        r
    } else if let Some(r) = t.strip_prefix("\"--") {
        r
    } else {
        return false;
    };
    let Some(q) = rest.find('"') else { return false };
    let flag_tail = &rest[..q];
    if flag_tail.is_empty() || !flag_tail.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
        return false;
    }
    let after = rest[q + 1..].trim_start();
    after.starts_with("=>") || after.starts_with('|') || after.starts_with("if ") || after.is_empty()
}

/// Extracts `(primary_flag, takes_value)` pairs from a subcommand option parser body.
fn parse_flag_arms(body: &str) -> Vec<(String, bool)> {
    let lines: Vec<&str> = body.lines().collect();
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut k = 0;
    let mut in_value_dispatch = false;
    let mut value_dispatch_indent = 0usize;
    while k < lines.len() {
        let raw = lines[k];
        let ind = raw.len() - raw.trim_start().len();
        let t = raw.trim();
        if in_value_dispatch && ind <= value_dispatch_indent && t.starts_with('}') {
            in_value_dispatch = false;
            k += 1;
            continue;
        }
        if is_flag_pattern_line(t) {
            let start_ind = ind;
            let mut header = String::new();
            while k < lines.len() {
                let l = lines[k].trim();
                header.push(' ');
                header.push_str(l);
                k += 1;
                if l.contains("=>") {
                    break;
                }
            }
            let head_part = header.split("=>").next().unwrap_or("");
            let flags = quoted_with_prefix(head_part, "--");
            if flags.is_empty() {
                continue;
            }
            let body_start = k;
            let mut arm_body = header.split_once("=>").map_or("", |(_, b)| b).to_owned();
            if !arm_body.trim().ends_with(',') {
                while k < lines.len() {
                    let lr = lines[k];
                    let li = lr.len() - lr.trim_start().len();
                    let lt = lr.trim();
                    if li == start_ind
                        && (is_flag_pattern_line(lt)
                            || lt.starts_with("other")
                            || lt.starts_with("_ =>")
                            || lt.starts_with("arg "))
                    {
                        break;
                    }
                    if li < start_ind && lt.starts_with('}') {
                        break;
                    }
                    arm_body.push('\n');
                    arm_body.push_str(lr);
                    k += 1;
                }
            }
            if head_part.contains("flag @") && arm_body.contains("match flag {") {
                in_value_dispatch = true;
                value_dispatch_indent = start_ind;
                k = body_start;
                continue;
            }
            let primary = if flags.iter().any(|f| f == "--signed-order-hex") {
                "--signed-order-hex".to_owned()
            } else {
                flags[0].clone()
            };
            if is_network_or_help_flag(&primary) {
                continue;
            }
            let takes_val = in_value_dispatch
                || header.contains("args.len()")
                || header.contains("rest.len()")
                || arm_body.contains("req_val(")
                || arm_body.contains("i += 2")
                || arm_body.contains(".get(i + 1)");
            if !out.iter().any(|(f, _)| f == &primary) {
                out.push((primary, takes_val));
            }
        } else {
            k += 1;
        }
    }
    out
}

fn early_flag_hint(flag: &str) -> &'static str {
    match flag {
        "--bind" => "ip:port",
        "--lnd-rest" => "host:port",
        "--report" => "file|url",
        "--liabilities" | "--entries-out" | "--travel-rule" | "--pin-file"
        | "--clean-set" | "--payment" | "--macaroon-file" | "--shutdown-file"
        | "--orders-file" | "--binary" => "file",
        f if f.ends_with("-file") => "file",
        "--balance" | "--max-per-swap-xcr" | "--max-total-inventory-xcr" => "XCR",
        "--account" => "address",
        "--link" | "--entry" | "--receipt" | "--pin" | "--salt" => "code",
        "--expires-in" => "duration",
        "--host" => "host",
        "--customer-id" => "id",
        "--op" => "opcode:hex",
        "--signer-wallets" => "file,…",
        "--verifier-suite" | "--proof-suite" => "suite",
        "--withdrawal" => "addr:asset:XCR",
        "--archive-root" | "--pool-key" | "--commit-id" | "--auction-id"
        | "--clean-root" | "--source-root" | "--expected-prev-block"
        | "--agent-pubkey" | "--previous-pubkey" | "--extension-id"
        | "--prev-state-root" | "--new-state-root" | "--da-blob-root"
        | "--object-id" | "--authority" | "--mandate-id" => "hex",
        f if f.ends_with("-hex") => "hex",
        "--pad" | "--rounds" | "--sats-per-xcr" | "--min-spread-bps"
        | "--htlc-timelock-secs" | "--max-requests" | "--undo-secs"
        | "--period-secs" | "--expires-unix" | "--fee-bits" | "--bond-bits"
        | "--amp" | "--amount-in" | "--wave" | "--nonce" | "--expiry-epoch"
        | "--max-epoch-bits" | "--max-tx-bits" | "--until-epoch" | "--max-hops"
        | "--hop-count" | "--generation" | "--effective-epoch" | "--dest-shard"
        | "--batch-nonce" | "--da-shred-count" | "--matrix-k" => "number",
        _ => "text",
    }
}

fn push_early_cmd(
    name: String,
    flags: &[(String, bool)],
    needs_node: bool,
    needs_wallet: bool,
    uses_password_stdin: bool,
    opts: &[CliOpt],
    seen_cmds: &mut BTreeSet<String>,
    cmds: &mut Vec<CliCmd>,
) {
    if !seen_cmds.insert(name.clone()) {
        return;
    }
    let mut vars = BTreeSet::new();
    let mut text = String::new();
    let mut extra_flags: Vec<(String, String)> = Vec::new();
    vars.insert("use_testnet".into());
    if needs_node {
        vars.insert("node_addr".into());
    }
    if needs_wallet {
        vars.insert("wallet_path".into());
    }
    if uses_password_stdin {
        vars.insert("password_stdin".into());
    }
    for (flag, takes_val) in flags {
        if is_network_or_help_flag(flag) {
            continue;
        }
        if let Some(opt) = opts.iter().find(|o| o.flags.iter().any(|f| f == flag)) {
            if opt.var == "node_addr" && !needs_node {
                continue;
            }
            if opt.var == "wallet_path" && !needs_wallet {
                continue;
            }
            vars.insert(opt.var.clone());
            text.push_str(flag);
            text.push(' ');
        } else if !extra_flags.iter().any(|(f, _)| f == flag) {
            let hint = if *takes_val { early_flag_hint(flag).to_owned() } else { String::new() };
            extra_flags.push((flag.clone(), hint));
        }
    }
    cmds.push(CliCmd { name, vars, text, extra_flags });
}

fn collapse_dot_whitespace(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut chars = src.char_indices().peekable();
    while let Some((idx, ch)) = chars.next() {
        if ch.is_ascii_whitespace() {
            let mut look = chars.clone();
            let mut next_non_ws = None;
            while let Some((nidx, nch)) = look.next() {
                if !nch.is_ascii_whitespace() {
                    next_non_ws = Some((nidx, nch));
                    break;
                }
            }
            if let Some((dot_idx, '.')) = next_non_ws {
                while chars.peek().is_some_and(|&(p, _)| p < dot_idx) {
                    chars.next();
                }
                continue;
            }
            let _ = idx;
        }
        out.push(ch);
    }
    out
}

/// Parses early-dispatched modules (`merchant_cli.rs`, `cash_link_cli.rs`, `innocence_cli.rs`)
/// that declare `const COMMANDS`, parse options into `struct Opts`, and dispatch `match cmd` to
/// per-command handler functions.
fn parse_standalone_early_module(
    path: &str,
    opts: &[CliOpt],
    seen_cmds: &mut BTreeSet<String>,
    cmds: &mut Vec<CliCmd>,
) {
    let src = read(path);
    let expected = parse_const_str_array(&src, "COMMANDS");
    let parse_body = fn_body(&src, "fn parse(").unwrap_or_else(|| die(&format!("{path}: no fn parse")));
    let val_split = parse_body.find("let v = args").unwrap_or(parse_body.len());

    // Map each flag in `Opts::parse` to `(flag, takes_val, field_name)`.
    let mut flag_fields: Vec<(String, bool, String)> = Vec::new();
    let lines: Vec<&str> = parse_body.lines().collect();
    let mut offset = 0usize;
    let mut k = 0usize;
    while k < lines.len() {
        let line = lines[k];
        let line_off = offset;
        offset += line.len() + 1;
        let t = line.trim();
        if is_flag_pattern_line(t) {
            let start_ind = line.len() - line.trim_start().len();
            let head = t.split("=>").next().unwrap_or("");
            let flags = quoted_with_prefix(head, "--");
            let mut arm = t.split_once("=>").map_or("", |(_, b)| b).to_owned();
            if !arm.trim().ends_with(',') {
                let mut j = k + 1;
                while j < lines.len() {
                    let lr = lines[j];
                    let li = lr.len() - lr.trim_start().len();
                    let lt = lr.trim();
                    if li == start_ind && (is_flag_pattern_line(lt) || lt.starts_with("other") || lt.starts_with("_ =>")) {
                        break;
                    }
                    if li < start_ind && lt.starts_with('}') {
                        break;
                    }
                    arm.push('\n');
                    arm.push_str(lr);
                    j += 1;
                }
            }
            let takes_val = line_off >= val_split;
            let compact_arm = collapse_dot_whitespace(&arm);
            for f in flags {
                if is_network_or_help_flag(&f) || matches!(f.as_str(), "--node" | "--wallet" | "--password-stdin") {
                    continue;
                }
                let field = if f == "--pin-file" {
                    "pin".to_owned()
                } else if let Some(p) = compact_arm.find("o.") {
                    compact_arm[p + 2..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect()
                } else {
                    String::new()
                };
                if !field.is_empty() && !flag_fields.iter().any(|(x, _, _)| x == &f) {
                    flag_fields.push((f, takes_val, field));
                }
            }
        }
        k += 1;
    }

    let main_body = fn_body(&src, "pub fn main_command(")
        .unwrap_or_else(|| die(&format!("{path}: no pub fn main_command")));
    let m_at = main_body.find("match cmd {").unwrap_or_else(|| die(&format!("{path}: no match cmd")));
    let m_open = m_at + main_body[m_at..].find('{').unwrap();
    let m_block = &main_body[m_open..=block_end(main_body, m_open)];
    let arms = match_arms(m_block, arm_indent(m_block, "\"", 8), "\"");

    let mut found = BTreeSet::new();
    for (head, arm) in arms {
        let names = quoted_with_prefix(&head, "");
        let rhs = arm.split_once("=>").map_or("", |(_, r)| r).trim();
        let fname: String = rhs.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        let body = fn_body(&src, &format!("fn {fname}("))
            .unwrap_or_else(|| die(&format!("{path}: no fn {fname}")));
        let compact_body = collapse_dot_whitespace(body);
        let needs_node = compact_body.contains("resolved_node(")
            || compact_body.contains("o.node(")
            || compact_body.contains("views(");
        let needs_wallet = compact_body.contains("o.unlock(")
            || compact_body.contains("o.wallet(")
            || compact_body.contains("wallet_files");
        let mut cmd_flags: Vec<(String, bool)> = Vec::new();
        for (f, takes_val, field) in &flag_fields {
            let used = compact_body.contains(&format!("o.{field}"))
                || (field == "clean_sets" && compact_body.contains("o.clean_set("));
            if used {
                cmd_flags.push((f.clone(), *takes_val));
            }
        }
        for name in names {
            found.insert(name.clone());
            push_early_cmd(name, &cmd_flags, needs_node, needs_wallet, needs_wallet, opts, seen_cmds, cmds);
        }
    }
    for exp in expected {
        if !found.contains(&exp) {
            die(&format!("{path}: COMMANDS entry `{exp}` missing from match cmd"));
        }
    }
}

fn parse_early_cli_commands(
    main_pre: &str,
    opts: &[CliOpt],
    seen_cmds: &mut BTreeSet<String>,
    cmds: &mut Vec<CliCmd>,
) {
    // 1–3. Standalone early modules: `merchant_cli`, `cash_link_cli`, `innocence_cli`.
    for path in [
        "crates/xcr-cli/src/merchant_cli.rs",
        "crates/xcr-cli/src/cash_link_cli.rs",
        "crates/xcr-cli/src/innocence_cli.rs",
    ] {
        parse_standalone_early_module(path, opts, seen_cmds, cmds);
    }

    // 4a. Watch-only audit commands (`commands/wallet.rs::WATCH_COMMANDS`).
    {
        let src = read("crates/xcr-cli/src/commands/wallet.rs");
        let expected = parse_const_str_array(&src, "WATCH_COMMANDS");
        let run_body = fn_body(&src, "fn run_watch_cli(")
            .unwrap_or_else(|| die("commands/wallet.rs: no fn run_watch_cli"));
        let m_at = run_body.find("match cmd {").unwrap_or_else(|| die("commands/wallet.rs: no match cmd"));
        let m_open = m_at + run_body[m_at..].find('{').unwrap();
        let m_block = &run_body[m_open..=block_end(run_body, m_open)];
        let arms = match_arms(m_block, arm_indent(m_block, "\"", 8), "\"");
        let mut found = BTreeSet::new();
        for (head, arm) in arms {
            for name in quoted_with_prefix(&head, "") {
                found.insert(name.clone());
                let needs_node = has_ident(&arm, "call_with_peer_failover");
                let needs_wallet = has_ident(&arm, "wallet_path");
                let uses_stdin = arm.contains("&input") || arm.contains("input.wallet(");
                let mut f: Vec<(String, bool)> = Vec::new();
                if has_ident(&arm, "node_list") {
                    f.push(("--nodes".into(), true));
                }
                if has_ident(&arm, "handle_hint") {
                    f.push(("--handle".into(), true));
                }
                if has_ident(&arm, "out_path") {
                    f.push(("--out".into(), true));
                }
                if has_ident(&arm, "viewing_uri") {
                    f.push(("--viewing-key".into(), true));
                }
                if has_ident(&arm, "rotated_account") {
                    f.push(("--account".into(), true));
                }
                if has_ident(&arm, "certified") {
                    f.push(("--certified".into(), false));
                    f.push(("--checkpoint-file".into(), true));
                    f.push(("--committee-root".into(), true));
                    f.push(("--state-root".into(), true));
                    f.push(("--from-epoch".into(), true));
                    f.push(("--min-quorum".into(), true));
                }
                push_early_cmd(name, &f, needs_node, needs_wallet, uses_stdin, opts, seen_cmds, cmds);
            }
        }
        for exp in expected {
            if !found.contains(&exp) {
                die(&format!("commands/wallet.rs: WATCH_COMMANDS entry `{exp}` missing"));
            }
        }
    }

    // 4b. Automated non-custodial swap-maker (`commands/bolt11_swaps.rs`).
    {
        let src = read("crates/xcr-cli/src/commands/bolt11_swaps.rs");
        let main_body = fn_body(&src, "fn main_command(")
            .unwrap_or_else(|| die("commands/bolt11_swaps.rs: no fn main_command"));
        let names = quoted_with_prefix(main_body.lines().find(|l| l.contains("!=")).unwrap_or(""), "");
        let parse_body = fn_body(&src, "pub(crate) fn parse(")
            .unwrap_or_else(|| die("commands/bolt11_swaps.rs: no SwapMakerCliArgs::parse"));
        let flags = parse_flag_arms(parse_body);
        for name in names {
            push_early_cmd(name, &flags, true, true, true, opts, seen_cmds, cmds);
        }
    }

    // 4c. Bounded on-chain recurring mandates (`commands/subscriptions.rs::MANDATE_COMMANDS`).
    {
        let src = read("crates/xcr-cli/src/commands/subscriptions.rs");
        let expected = parse_const_str_array(&src, "MANDATE_COMMANDS");
        let parse_body = fn_body(&src, "pub(crate) fn parse(")
            .unwrap_or_else(|| die("commands/subscriptions.rs: no MandateCliCommand::parse"));
        let m_at = parse_body
            .find("let action = match cmd {")
            .unwrap_or_else(|| die("commands/subscriptions.rs: no action match"));
        let m_open = m_at + parse_body[m_at..].find('{').unwrap();
        let m_block = &parse_body[m_open..=block_end(parse_body, m_open)];
        let arms = match_arms(m_block, arm_indent(m_block, "\"", 12), "\"");
        let mut found = BTreeSet::new();
        for (head, arm) in arms {
            for name in quoted_with_prefix(&head, "") {
                found.insert(name.clone());
                let mut f = vec![("--nodes".to_owned(), true)];
                if arm.contains("flag_payee") {
                    f.push(("--to".into(), true));
                }
                if arm.contains("flag_amount") {
                    f.push(("--amount".into(), true));
                }
                if arm.contains("flag_period_secs") {
                    f.push(("--period-secs".into(), true));
                }
                if arm.contains("flag_expires_unix") {
                    f.push(("--expires-unix".into(), true));
                }
                if arm.contains("undo_secs_opt") {
                    f.push(("--undo-secs".into(), true));
                }
                if arm.contains("flag_mandate_id") {
                    f.push(("--mandate-id".into(), true));
                }
                if arm.contains("flag_address") {
                    f.push(("--address".into(), true));
                    f.push(("--handle".into(), true));
                }
                push_early_cmd(name, &f, true, true, true, opts, seen_cmds, cmds);
            }
        }
        for exp in expected {
            if !found.contains(&exp) {
                die(&format!("commands/subscriptions.rs: MANDATE_COMMANDS entry `{exp}` missing"));
            }
        }
    }

    // 4d. Vault guardian commands (`commands/guardian.rs`).
    {
        let src = read("crates/xcr-cli/src/commands/guardian.rs");
        let parse_body = fn_body(&src, "pub(crate) fn parse(")
            .unwrap_or_else(|| die("commands/guardian.rs: no GuardianCliArgs::parse"));
        let all_flags = parse_flag_arms(parse_body);
        let m_at = parse_body.find("match first {").unwrap_or_else(|| die("commands/guardian.rs: no match first"));
        let m_open = m_at + parse_body[m_at..].find('{').unwrap();
        let m_block = &parse_body[m_open..=block_end(parse_body, m_open)];
        let arms = match_arms(m_block, arm_indent(m_block, "\"", 12), "\"");
        for (head, _) in arms {
            for name in quoted_with_prefix(&head, "") {
                let flags: Vec<(String, bool)> = all_flags
                    .iter()
                    .filter(|(fl, _)| match name.as_str() {
                        "guardian" => true,
                        "guardian-status" => !matches!(fl.as_str(), "--stateless" | "--legacy-wots" | "--scheme" | "--memo"),
                        "guardian-register" => fl != "--memo",
                        "guardian-rotate" => !matches!(fl.as_str(), "--stateless" | "--legacy-wots" | "--memo"),
                        "guardian-authorize" => !matches!(fl.as_str(), "--legacy-wots" | "--scheme"),
                        _ => true,
                    })
                    .cloned()
                    .collect();
                push_early_cmd(name, &flags, true, true, true, opts, seen_cmds, cmds);
            }
        }
    }

    // 4e. Stage-2 protocol, archival revival & 4D fee-market commands (`commands/stage2.rs`).
    {
        let src = read("crates/xcr-cli/src/commands/stage2.rs");
        let expected = parse_const_str_array(&src, "STAGE2_COMMANDS");
        let parse_dispatch = fn_body(&src, "pub(crate) fn parse(")
            .unwrap_or_else(|| die("commands/stage2.rs: no Stage2CliArgs::parse"));
        let exec_body = fn_body(&src, "fn execute_stage2_cli(")
            .unwrap_or_else(|| die("commands/stage2.rs: no execute_stage2_cli"));
        let exec_m_at = exec_body
            .find("match parsed.action {")
            .unwrap_or_else(|| die("commands/stage2.rs: no action dispatch"));
        let exec_open = exec_m_at + exec_body[exec_m_at..].find('{').unwrap();
        let exec_block = &exec_body[exec_open..=block_end(exec_body, exec_open)];
        let exec_arms = match_arms(exec_block, arm_indent(exec_block, "Stage2Action::", 8), "Stage2Action::");

        let m_at = parse_dispatch.find("match cmd {").unwrap_or_else(|| die("commands/stage2.rs: no match cmd"));
        let m_open = m_at + parse_dispatch[m_at..].find('{').unwrap();
        let m_block = &parse_dispatch[m_open..=block_end(parse_dispatch, m_open)];
        let arms = match_arms(m_block, arm_indent(m_block, "\"", 12), "\"");
        let mut found = BTreeSet::new();
        for (head, arm) in arms {
            let names = quoted_with_prefix(&head, "");
            let rhs = arm.split_once("=>").map_or("", |(_, r)| r).trim();
            let fname: String = rhs.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            let pbody = fn_body(&src, &format!("fn {fname}("))
                .unwrap_or_else(|| die(&format!("commands/stage2.rs: no fn {fname}")));
            let mut flags = parse_flag_arms(pbody);
            // Collect all `Stage2Action::Variant` names built by this parser to determine wallet/RPC use.
            let mut variants = BTreeSet::new();
            let mut s = 0;
            while let Some(p) = pbody[s..].find("Stage2Action::") {
                let start = s + p + "Stage2Action::".len();
                let v: String = pbody[start..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if !v.is_empty() && v != "Help" {
                    variants.insert(v);
                }
                s = start;
            }
            let mut needs_node = false;
            let mut needs_wallet = false;
            let mut uses_stdin = false;
            for v in &variants {
                let prefix = format!("Stage2Action::{v}");
                for (eh, eb) in &exec_arms {
                    if eh.trim().starts_with(&prefix) {
                        if eb.contains("call_rpc") || eb.contains("call_with_peer_failover") {
                            needs_node = true;
                        }
                        if eb.contains("open_wallet(") {
                            needs_wallet = true;
                        }
                        if eb.contains("open_wallet(") || eb.contains("&input") {
                            uses_stdin = true;
                        }
                    }
                }
            }
            if needs_node {
                flags.push(("--nodes".into(), true));
            }
            for name in names {
                found.insert(name.clone());
                push_early_cmd(name, &flags, needs_node, needs_wallet, uses_stdin, opts, seen_cmds, cmds);
            }
        }
        for exp in expected {
            if !found.contains(&exp) {
                die(&format!("commands/stage2.rs: STAGE2_COMMANDS entry `{exp}` missing"));
            }
        }
    }

    // 5. Offline release manifest verifiers (`release-verify`, `node-release-verify`).
    {
        let call_at = main_pre
            .find("run_release_verify_cli(")
            .unwrap_or_else(|| die("xcr-cli: no run_release_verify_cli dispatch"));
        let m_at = main_pre[..call_at]
            .rfind("matches!(cmd,")
            .unwrap_or_else(|| die("xcr-cli: no matches!(cmd, ...) for release verify"));
        let m_end = m_at + main_pre[m_at..].find(')').unwrap_or_else(|| die("xcr-cli: unterminated release verify matches!"));
        let names = quoted_with_prefix(&main_pre[m_at..m_end], "");
        let rel_src = read("crates/xcr-cli/src/commands/release.rs");
        let rel_body = fn_body(&rel_src, "fn run_release_verify_cli(")
            .unwrap_or_else(|| die("commands/release.rs: no fn run_release_verify_cli"));
        let flags = parse_flag_arms(rel_body);
        for name in names {
            push_early_cmd(name, &flags, false, false, false, opts, seen_cmds, cmds);
        }
    }
}

fn value_hint(flag: &str, var: &str) -> &'static str {
    match var {
        "use_testnet" => "network",
        "node_addr" => "ip:port",
        "node_list" => "ip:port,…",
        "wallet_path" | "bundle_path" | "out_path" | "new_wallet_path" | "sponsor_wallet"
        | "manifest_path" | "admin_cookie_path" | "built_binary" | "genesis_headers_file"
        | "checkpoint_file" | "request_file" | "schedule_path" | "signal_file"
        | "spent_nullifiers_file" => "file",
        "node_data_dir" => "folder",
        "amount_override" | "bond_amount" | "claimable_amount" => "XCR",
        "recipient" => "recipient",
        "tax_year" => "year",
        "words_phrase" | "words_sas" => "words",
        "hashlock_hex" | "preimage_hex" | "pubkey_hex" | "source_tree_root_hex"
        | "toolchain_digest_hex" | "genesis_headers_hex" | "committee_root_hex"
        | "state_root_hex" | "output_hex" | "memo_hex" | "signal_hex" | "proposal_id_hex"
        | "mediator_pubkey_hex" | "sender_address_hex" | "locator_hex" => "hex",
        "custodian_key" | "new_custodian_key" => "key",
        "unsigned_uri" | "signed_uri" | "multisig_policy_uri" | "check_uri" | "voucher_uri"
        | "script_uri" | "limited_key_uri" | "view_key_uri" | "executor_key_uri"
        | "reading_uri" | "ticket_arg" | "pair_request" | "pair_bundle" => "code",
        "url_arg" => "url",
        "scheme_arg" => "scheme",
        "omr_profile" => "profile",
        _ if flag.ends_with("-id") => "id",
        _ if flag.ends_with("-secs") => "seconds",
        _ if flag.ends_with("-days") || var == "days_arg" => "days",
        "chips" | "threshold" | "total_shares" | "split_ways" | "sub_id" | "bench_txs"
        | "bench_streams" | "asset_supply" | "price_bits" | "fee_token_units" | "min_out_units"
        | "lane_id" | "param_value" | "fiat_cents" | "inactivity_epochs" | "grace_epochs"
        | "deeds_recipient_index" | "protocol_version_arg" | "required_by_epoch_arg"
        | "pico_total" | "sos_tickets" | "sos_first_id" | "not_before_unix" | "units_arg"
        | "pool_fee_bps" | "birthday_epoch" | "start_index" | "from_epoch" | "to_epoch"
        | "min_quorum" | "view_tag_filter" | "pq_view_tag_filter" | "target_notes"
        | "batch_size" | "note_position" | "active_era" | "omr_max_matches" | "locktime_unix"
        | "first_epoch" | "interval_epochs" | "count_arg" | "source_zone_id"
        | "target_zone_id" | "band_min_sell_bits" | "band_max_buy_bits" | "band_max_units_day"
        | "band_max_units_order" | "band_max_fee_bits" | "band_max_fee_bits_day" => "number",
        "target_arg" => "platform",
        "release_tag" => "tag",
        "release_channel" => "channel",
        "release_archives" => "target> <file",
        "release_artifacts" => "target> <url> <file",
        _ => "text",
    }
}

fn cli_flags_for(cli: &Cli, cmd: &CliCmd) -> Vec<(String, String)> {
    let hints: &[&str] = CLI_FLAG_HINTS.iter().find(|(c, _)| *c == cmd.name).map(|(_, h)| *h).unwrap_or(&[]);
    let mut out: Vec<(String, String)> = Vec::new();
    let mut done: BTreeSet<&str> = BTreeSet::new();
    for o in &cli.opts {
        if !cmd.vars.contains(&o.var) || !done.insert(o.var.as_str()) {
            continue;
        }
        // Every flag that sets this value, across all option arms.
        let all: Vec<(&String, bool)> = cli
            .opts
            .iter()
            .filter(|x| x.var == o.var)
            .flat_map(|x| x.flags.iter().map(move |f| (f, x.takes_value)))
            .collect();
        let chosen: Vec<(&String, bool)> = if all.len() == 1 || o.var == "dex_sell" {
            all.clone()
        } else {
            let hinted: Vec<_> = all.iter().copied().filter(|(f, _)| hints.contains(&f.as_str())).collect();
            let mentioned: Vec<_> = all.iter().copied().filter(|(f, _)| cmd.text.contains(&format!("{f} ")) || cmd.text.contains(&format!("{f}`"))).collect();
            if !hinted.is_empty() {
                hinted
            } else if !mentioned.is_empty() {
                mentioned
            } else {
                vec![all[0]]
            }
        };
        for (f, takes) in chosen {
            if CLI_FLAG_SKIP.iter().any(|(c, s)| *c == cmd.name && s.contains(&f.as_str())) {
                continue;
            }
            let v = if takes { value_hint(f, &o.var).to_owned() } else { String::new() };
            if !out.iter().any(|(x, _)| x == f) {
                out.push((f.clone(), v));
            }
        }
    }
    for (f, v) in &cmd.extra_flags {
        if !out.iter().any(|(x, _)| x == f) {
            out.push((f.clone(), v.clone()));
        }
    }
    out
}

fn gen_cli(cli: &Cli, search: &mut Vec<SearchEntry>) -> (String, String) {
    let names: BTreeSet<&str> = cli.cmds.iter().map(|c| c.name.as_str()).collect();
    let documented: BTreeSet<&str> = CLI_DOCS.iter().map(|d| d.0).collect();
    let missing: Vec<_> = names.difference(&documented).collect();
    let extra: Vec<_> = documented.difference(&names).collect();
    if !missing.is_empty() || !extra.is_empty() {
        die(&format!("CLI_DOCS out of date: undocumented {missing:?}, no longer in xcr-cli {extra:?}"));
    }
    for (c, hs) in CLI_FLAG_HINTS {
        let cmd = cli.cmds.iter().find(|x| x.name == *c).unwrap_or_else(|| die(&format!("flag hint for unknown command {c}")));
        for h in *hs {
            let ok = cli.opts.iter().any(|o| o.flags.iter().any(|f| f == h) && cmd.vars.contains(&o.var));
            if !ok {
                die(&format!("flag hint {h} doesn't apply to {c}"));
            }
        }
    }

    let mut html = String::new();
    let _ = writeln!(html, "<p class=\"ref-count\">{} commands, {} shared options. Generated from <code>crates/xcr-cli/src/main.rs</code> and its subcommand modules.</p>", cli.cmds.len(), cli.opts.iter().map(|o| o.flags.len()).sum::<usize>());
    for (gid, gtitle, gdesc) in CLI_GROUPS {
        let _ = writeln!(html, "<h2 id=\"{gid}\">{}</h2>\n<p>{}</p>", esc(gtitle), esc(gdesc));
        search.push(SearchEntry::new(gtitle, &format!("cli/#{gid}"), "CLI reference", gdesc));
        for (name, group, desc, practice) in CLI_DOCS {
            if group != gid {
                continue;
            }
            let cmd = cli.cmds.iter().find(|c| c.name == *name).unwrap();
            let flags = cli_flags_for(cli, cmd);
            let needs_node = cmd.vars.contains("node_addr") || cmd.vars.contains("node_list");
            let _ = writeln!(html, "<article class=\"ref-item\" id=\"cmd-{name}\">");
            let _ = write!(html, "<h3><code>{name}</code></h3>");
            html.push_str("<p class=\"ref-meta\">");
            if needs_node {
                html.push_str("<span class=\"chip\">Talks to a node</span>");
            } else {
                html.push_str("<span class=\"chip\">Works offline</span>");
            }
            if *practice {
                html.push_str(" <span class=\"chip warning\">Practice network only</span>");
            }
            html.push_str("</p>\n");
            let _ = writeln!(html, "<p>{desc}</p>");
            if !flags.is_empty() {
                html.push_str("<p class=\"ref-opts\"><span class=\"label\">Options</span> ");
                let parts: Vec<String> = flags
                    .iter()
                    .map(|(f, v)| if v.is_empty() { format!("<code>{f}</code>") } else { format!("<code>{f} &lt;{}&gt;</code>", esc(v)) })
                    .collect();
                html.push_str(&parts.join(" "));
                html.push_str("</p>\n");
            }
            html.push_str("</article>\n");
            search.push(SearchEntry::new(&format!("xcr-cli {name}"), &format!("cli/#cmd-{name}"), "CLI command", &strip_tags(desc)));
        }
    }

    // All options with their defaults.
    let mut t = String::new();
    t.push_str("<div class=\"table-scroll\"><table>\n<thead><tr><th scope=\"col\">Option</th><th scope=\"col\">Takes</th><th scope=\"col\">Default</th><th scope=\"col\">Used by</th></tr></thead>\n<tbody>\n");
    for o in &cli.opts {
        let users = cli.cmds.iter().filter(|c| c.vars.contains(&o.var)).count();
        let takes = if o.takes_value { value_hint(&o.flags[0], &o.var) } else { "nothing (a switch)" };
        let default = match o.var.as_str() {
            "use_testnet" => "mainnet; <code>--testnet</code>, <code>--devnet</code> or <code>--network</code> picks another network and its keys. On a public network, peers come from zero-seed autonomous discovery (LAN broadcast, BitTorrent Mainline DHT and the persisted <code>peers.txt</code> saved beside the wallet), with optional <code>--nodes</code> or <code>XCR_SEED_PEERS</code> overrides".to_owned(),
            "node_list" => "the <code>--node</code> address, or on a public network peers discovered autonomously via LAN broadcast, BitTorrent Mainline DHT and persisted <code>peers.txt</code> (optionally overridden with <code>--nodes</code> or <code>XCR_SEED_PEERS</code>)".to_owned(),
            "amount_override" => "the value of <code>--chips</code>".to_owned(),
            "dex_sell" => if o.flags[0] == "--sell" { "on".to_owned() } else { "off".to_owned() },
            v => cli.defaults.get(v).map(|d| format!("<code>{}</code>", esc(d))).unwrap_or_else(|| "none".into()),
        };
        let flags: Vec<String> = o.flags.iter().map(|f| format!("<code>{f}</code>")).collect();
        let _ = writeln!(t, "<tr><td>{}</td><td>{}</td><td>{default}</td><td class=\"num\">{users}</td></tr>", flags.join("<br>"), esc(&takes.replace("> <", " and ")));
    }
    t.push_str("</tbody>\n</table></div>\n");
    (html, t)
}

// ---------------------------------------------------------------------------------------------
// Gateway JSON-RPC and HTTP, node RPC
// ---------------------------------------------------------------------------------------------

/// Arms of a `match` at the given indentation whose pattern starts with `start`.
fn match_arms(block: &str, indent: usize, start: &str) -> Vec<(String, String)> {
    let mut arms: Vec<(String, String)> = Vec::new();
    for line in block.lines() {
        let ind = line.len() - line.trim_start().len();
        let t = line.trim();
        if ind == indent && t.starts_with(start) {
            arms.push((t.split("=>").next().unwrap_or("").to_owned(), String::new()));
        } else if ind == indent && t.starts_with("_ =>") {
            break;
        }
        if let Some(a) = arms.last_mut() {
            a.1.push_str(line);
            a.1.push('\n');
        }
    }
    arms
}

/// JSON keys written by raw-string format templates in `text`.
fn json_keys(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut s = 0;
    while let Some(p) = text[s..].find("r#\"") {
        let i = s + p + 3;
        let end = i + text[i..].find("\"#").unwrap_or(0);
        let tpl = &text[i..end];
        let b = tpl.as_bytes();
        let mut j = 0;
        while j < b.len() {
            if b[j] == b'"' {
                if let Some(e) = tpl[j + 1..].find('"') {
                    let key = &tpl[j + 1..j + 1 + e];
                    let after = j + 1 + e + 1;
                    if b.get(after) == Some(&b':') && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !key.is_empty() {
                        if !out.iter().any(|k| k == key) {
                            out.push(key.to_owned());
                        }
                    }
                    j = after;
                    continue;
                }
            }
            j += 1;
        }
        s = end + 2;
    }
    out
}

/// Indentation of the first arm in a `match` block whose pattern starts with `start` (so the
/// scrape keeps working if the match moves into a deeper or shallower function), or `default`.
fn arm_indent(block: &str, start: &str, default: usize) -> usize {
    block
        .lines()
        .skip(1)
        .find(|l| l.trim_start().starts_with(start))
        .map_or(default, |l| l.len() - l.trim_start().len())
}

fn gen_jsonrpc(search: &mut Vec<SearchEntry>) -> String {
    let src = read("crates/xcr-http-kit/src/jsonrpc.rs");
    let at = src.find("match method.as_str() {").unwrap_or_else(|| die("jsonrpc: no method match"));
    let open = at + src[at..].find('{').unwrap();
    let block = &src[open..=block_end(&src, open)];
    let arms = match_arms(block, arm_indent(block, "\"xcr_", 8), "\"xcr_");
    let mut methods: Vec<(String, Vec<String>, Vec<String>)> = Vec::new();
    for (head, body) in &arms {
        let mut params: Vec<String> = Vec::new();
        for f in ["extract_json_str(body, \"", "extract_json_u64(body, \"", "extract_rpc_str(body, \"", "extract_rpc_u64(body, \""] {
            let mut s = 0;
            while let Some(p) = body[s..].find(f) {
                let i = s + p + f.len();
                let e = i + body[i..].find('"').unwrap();
                let k = body[i..e].to_owned();
                if !params.contains(&k) {
                    params.push(k);
                }
                s = e;
            }
        }
        let results = json_keys(body);
        for name in quoted_with_prefix(head, "xcr_") {
            methods.push((name, params.clone(), results.clone()));
        }
    }
    let names: BTreeSet<&str> = methods.iter().map(|m| m.0.as_str()).collect();
    let documented: BTreeSet<&str> = JSONRPC_DOCS.iter().map(|d| d.0).collect();
    if names != documented {
        die(&format!(
            "JSONRPC_DOCS out of date: undocumented {:?}, gone {:?}",
            names.difference(&documented).collect::<Vec<_>>(),
            documented.difference(&names).collect::<Vec<_>>()
        ));
    }
    let mut html = String::new();
    for (name, params, results) in &methods {
        let desc = JSONRPC_DOCS.iter().find(|d| d.0 == name).unwrap().1;
        let _ = writeln!(html, "<article class=\"ref-item\" id=\"m-{name}\">\n<h3><code>{name}</code></h3>\n<p>{desc}</p>");
        if !params.is_empty() {
            let p: Vec<String> = params.iter().map(|p| format!("<code>{p}</code>")).collect();
            let _ = writeln!(html, "<p class=\"ref-opts\"><span class=\"label\">Params</span> {}</p>", p.join(" "));
        }
        if !results.is_empty() {
            let r: Vec<String> = results.iter().map(|p| format!("<code>{p}</code>")).collect();
            let _ = writeln!(html, "<p class=\"ref-opts\"><span class=\"label\">Result</span> {}</p>", r.join(" "));
        }
        html.push_str("</article>\n");
        search.push(SearchEntry::new(name, &format!("rpc/#m-{name}"), "JSON-RPC method", &strip_tags(desc)));
    }
    html
}

fn gen_http(search: &mut Vec<SearchEntry>) -> String {
    // Headless `xcr-gateway`'s route table (used both locally and in CI).
    let (route_file, src) = read_first(
        &["crates/xcr-gateway/src/headless_gateway.rs"],
        "match (method, path) {",
    );
    let at = src.find("match (method, path) {").unwrap_or_else(|| die(&format!("{route_file}: no route match")));
    let open = at + src[at..].find('{').unwrap();
    let block = &src[open..=block_end(&src, open)];
    let arms = match_arms(block, arm_indent(block, "(\"", 12), "(\"");
    let mut routes: Vec<(String, String, Vec<String>, Vec<String>)> = Vec::new();
    for (head, body) in &arms {
        let q = quoted_with_prefix(head, "");
        if q.len() < 2 {
            continue;
        }
        let mut params = Vec::new();
        let f = "query_param(query, \"";
        let mut s = 0;
        while let Some(p) = body[s..].find(f) {
            let i = s + p + f.len();
            let e = i + body[i..].find('"').unwrap();
            let k = body[i..e].to_owned();
            if !params.contains(&k) {
                params.push(k);
            }
            s = e;
        }
        for (hm, hp, files, names) in HTTP_PARAM_HINTS {
            if *hm != q[0] || *hp != q[1] {
                continue;
            }
            let file = files
                .iter()
                .find(|f| resolve_source_path(f).exists())
                .unwrap_or_else(|| die(&format!("HTTP_PARAM_HINTS: {hm} {hp}: none of {files:?} exists")));
            let helper = read(file);
            for name in *names {
                if !helper.contains(&format!("\"{name}\"")) {
                    die(&format!("HTTP_PARAM_HINTS: {hm} {hp}: {file} no longer reads `{name}`"));
                }
                if !params.iter().any(|k| k == name) {
                    params.push((*name).to_owned());
                }
            }
        }
        let mut extra_methods = Vec::new();
        for pair in q[2..].chunks_exact(2) {
            if pair[1] == q[1] && !extra_methods.contains(&pair[0]) {
                extra_methods.push(pair[0].clone());
            }
        }
        routes.push((q[0].clone(), q[1].clone(), params, extra_methods));
    }
    for (m, p, _, _) in HTTP_PARAM_HINTS {
        if !routes.iter().any(|r| r.0 == *m && r.1 == *p) {
            die(&format!("HTTP_PARAM_HINTS: {m} {p} is no longer served by the gateway"));
        }
    }
    for (m, p, _) in HTTP_DOCS {
        if !routes.iter().any(|r| r.0 == *m && r.1 == *p) {
            die(&format!("HTTP_DOCS: {m} {p} is no longer served by the gateway"));
        }
    }

    // Verify dynamic pre-match routes dispatched before `match (method, path)` in `headless_gateway.rs`:
    // 1. Keyless store-and-forward transaction relay (`/api/relay` & `/api/relay-status` in `xcr-tx-broadcaster`).
    if !src.contains("path.starts_with(\"/api/relay\")") {
        die(&format!("{route_file}: pre-match `/api/relay` dispatch no longer present"));
    }
    let relay_src = read("crates/xcr-tx-broadcaster/src/tx_broadcaster.rs");
    for (rm, rp) in [("POST", "/api/relay"), ("GET", "/api/relay-status")] {
        if !relay_src.contains(&format!("(\"{rm}\", \"{rp}\")")) {
            die(&format!("tx_broadcaster.rs: `{rm} {rp}` is no longer served"));
        }
    }
    // 2. Paid HTTP-402 reverse proxy (`--proxy-upstream`, `--proxy-prefix`, default `/proxy/*` in `xcr-http402`).
    if !src.contains("is_paid_proxy_route") || !src.contains("handle_paid_proxy_request") {
        die(&format!("{route_file}: pre-match paid reverse-proxy dispatch no longer present"));
    }
    let proxy_src = read("crates/xcr-http402/src/reverse_proxy.rs");
    for hdr in ["X-Credits-Stream-Voucher", "X-Credits-Paid-Bits", "X-Credits-Payment-Id", "X-Credits-Payment-Mode"] {
        if !proxy_src.contains(&format!("\"{hdr}\"")) {
            die(&format!("reverse_proxy.rs: header `{hdr}` no longer defined"));
        }
    }

    let mut html = String::new();
    html.push_str("<div class=\"table-scroll\"><table>\n<thead><tr><th scope=\"col\">Endpoint</th><th scope=\"col\">Query</th><th scope=\"col\">What it's for</th></tr></thead>\n<tbody>\n");
    for (m, p, desc) in HTTP_DOCS {
        let r = routes.iter().find(|r| r.0 == *m && r.1 == *p).unwrap();
        let q: Vec<String> = r.2.iter().map(|x| format!("<code>{x}</code>")).collect();
        let id = format!("http-{}", slug(&format!("{m} {p}")));
        let mut endpoint_cell = format!("<code>{m}&nbsp;{p}</code>");
        for em in &r.3 {
            let _ = write!(endpoint_cell, "<br><code>{em}&nbsp;{p}</code>");
        }
        let _ = writeln!(html, "<tr id=\"{id}\"><td>{endpoint_cell}</td><td>{}</td><td>{desc}</td></tr>", if q.is_empty() { "–".into() } else { q.join(" ") });
        search.push(SearchEntry::new(&format!("{m} {p}"), &format!("rpc/#{id}"), "Gateway endpoint", &strip_tags(desc)));
    }
    // Dynamic pre-match routes: keyless transaction relay and paid HTTP-402 reverse proxy.
    let pre_match_rows: &[(&str, &str, &str, &str, &str)] = &[
        (
            "http-post-api-relay",
            "POST",
            "/api/relay",
            "–",
            "Keyless store-and-forward transaction broadcaster (also served standalone via <code>xcr-gateway --relay</code>). Accepts up to 16 whitespace-separated signed <code>xcrrelay1_…</code> or <code>xcroffline1_…</code> codes or multipart QR/SMS parts (raw body or URL-encoded <code>Body=</code> form field, up to 256 KiB), verifies every signature locally before forwarding to the node, and queues retries on transient node errors.",
        ),
        (
            "http-get-api-relay-status",
            "GET",
            "/api/relay-status",
            "<code>id</code>",
            "Checks whether a 64-hex relayed transaction or offline payment ID is settled, held (conflicting offline allowance spend), or still queued for retry: <code>{\"id\",\"settled\",\"held\",\"queued\"}</code>.",
        ),
        (
            "http-any-proxy",
            "ANY",
            "/proxy/*",
            "forwarded",
            "Dynamic paid <code>HTTP 402</code> reverse proxy on the public <code>--http</code> listener when started with <code>--proxy-upstream http://HOST:PORT[/BASE]</code> (mount prefix configurable via <code>--proxy-prefix</code>, default <code>/proxy</code>; pricing via <code>--price-bits</code> and repeatable <code>--proxy-route /PATH=BITS</code>). Unpaid calls receive <code>402 Payment Required</code> (<code>WWW-Authenticate: XCR-402 …</code>). Clients pay per request with <code>Authorization: XCR-402 …</code> / <code>X-XCR-Payment</code> or over a payment channel with <code>X-Credits-Stream-Voucher: xcrchan1_…</code>. Incoming <code>Authorization</code> and <code>X-Credits-*</code> headers are stripped before forwarding and replaced with trusted <code>X-Credits-Paid-Bits</code>, <code>X-Credits-Payment-Id</code> and <code>X-Credits-Payment-Mode</code> (<code>fast-transfer</code> or <code>payment-channel</code>) headers.",
        ),
    ];
    for (id, m, p, query_cell, desc) in pre_match_rows {
        let _ = writeln!(html, "<tr id=\"{id}\"><td><code>{m}&nbsp;{p}</code></td><td>{query_cell}</td><td>{desc}</td></tr>");
        search.push(SearchEntry::new(&format!("{m} {p}"), &format!("rpc/#{id}"), "Gateway endpoint", &strip_tags(desc)));
    }
    html.push_str("</tbody>\n</table></div>\n");
    let others: Vec<String> = routes
        .iter()
        .filter(|r| !HTTP_DOCS.iter().any(|d| d.0 == r.0 && d.1 == r.1) && r.0 != "OPTIONS")
        .map(|r| format!("<code>{}&nbsp;{}</code>", r.0, r.1))
        .collect();
    let _ = writeln!(
        html,
        "<p>Paid reverse-proxy routes mounted under <code>--proxy-prefix</code> (default <code>/proxy/*</code>) and relay routes (<code>/api/relay</code>, <code>/api/relay-status</code>) are dispatched ahead of the static route table; reserved gateway paths (<code>/rpc</code>, <code>/mcp</code>, <code>/api/*</code>, <code>/embed/*</code>, <code>/.well-known/*</code>) are never hijacked by the proxy.</p>"
    );
    let _ = writeln!(
        html,
        "<p>Headless <code>xcr-gateway</code> also serves these internal and operator endpoints (not a stable integration API; they may change): {}. Loopback browser wallet UI routes (<code>GET /</code>, <code>/micropass</code>) live in <code>xcr-web-wallet</code>.</p>",
        others.join(", ")
    );
    html
}

struct Variant {
    name: String,
    doc: String,
    fields: Vec<(String, String)>,
    opcode: Option<u32>,
}

/// Reads `(tag, variant)` pairs from a `wire_table!` body. A line is either
/// `tag => Variant ...` or `tags => [VariantA, VariantB] via module`, where the
/// tags (numbers, `a..=b` ranges, joined by `|`) pair with the variants in order.
fn parse_wire_table(src: &str) -> Vec<(u32, String)> {
    let body = &src[src.find("wire_table! {").unwrap_or_else(|| die("no wire_table!"))..];
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(at) = rest.find(" => ") {
        let line_start = rest[..at].rfind('\n').map_or(0, |i| i + 1);
        let left = rest[line_start..at].trim();
        let right = &rest[at + 4..];
        rest = right;
        let mut tags = Vec::new();
        let mut ok = !left.is_empty();
        for part in left.split('|') {
            let part = part.trim();
            if let Some((lo, hi)) = part.split_once("..=") {
                match (lo.trim().parse::<u32>(), hi.trim().parse::<u32>()) {
                    (Ok(lo), Ok(hi)) => tags.extend(lo..=hi),
                    _ => ok = false,
                }
            } else if let Ok(n) = part.parse::<u32>() {
                tags.push(n);
            } else {
                ok = false;
            }
        }
        if !ok {
            continue;
        }
        let ident = |t: &str| t.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>();
        let names: Vec<String> = if let Some(list) = right.strip_prefix('[') {
            let end = list.find(']').unwrap_or_else(|| die("unclosed variant list in wire table"));
            list[..end].split(',').map(|n| ident(n.trim())).filter(|n| !n.is_empty()).collect()
        } else {
            vec![ident(right)]
        };
        if names.len() != tags.len() {
            die(&format!("wire table line `{left}` names {} variants for {} tags", names.len(), tags.len()));
        }
        out.extend(tags.into_iter().zip(names));
    }
    out
}

fn parse_enum(src: &str, name: &str, table: &str) -> Vec<Variant> {
    let at = src.find(&format!("pub enum {name} {{")).unwrap_or_else(|| die(&format!("no enum {name}")));
    let open = at + src[at..].find('{').unwrap();
    let body = &src[open + 1..block_end(src, open)];
    let mut out: Vec<Variant> = Vec::new();
    let mut doc: Vec<String> = Vec::new();
    let mut in_fields = false;
    let mut fdoc_skip = false;
    let mut pending = String::new();
    for line in body.lines() {
        let ind = line.len() - line.trim_start().len();
        let t = line.trim();
        if ind == 4 {
            if let Some(d) = t.strip_prefix("///") {
                doc.push(d.trim().to_owned());
                continue;
            }
            if t.starts_with("#[") {
                continue;
            }
            if t.starts_with('}') {
                in_fields = false;
                continue;
            }
            if t.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                let vname: String = t.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                let mut fields = Vec::new();
                if t.contains('(') && !t.contains('{') {
                    let inner = t[t.find('(').unwrap() + 1..t.rfind(')').unwrap_or(t.len())].trim();
                    fields.push((String::from("0"), inner.to_owned()));
                }
                out.push(Variant { name: vname, doc: first_paragraph(&doc), fields, opcode: None });
                doc.clear();
                in_fields = t.ends_with('{');
                continue;
            }
        } else if in_fields && ind >= 8 {
            if t.starts_with("///") || t.starts_with("#[") {
                fdoc_skip = true;
                continue;
            }
            let _ = fdoc_skip;
            pending.push_str(t);
            if t.ends_with(',') {
                let p = pending.trim_end_matches(',').to_owned();
                if let Some((n, ty)) = p.split_once(':') {
                    out.last_mut().unwrap().fields.push((n.trim().to_owned(), ty.trim().to_owned()));
                }
                pending.clear();
            }
        }
    }
    // Tag numbers come from the message table (`tag => Variant ...`).
    for (tag, variant) in parse_wire_table(table) {
        if let Some(v) = out.iter_mut().find(|v| v.name == variant) {
            v.opcode = Some(tag);
        }
    }
    out
}

fn gen_node_rpc(search: &mut Vec<SearchEntry>) -> (String, String) {
    // The enums live in `rpc.rs`; the tag numbers live in the message tables.
    let src = read("crates/xcr-wire-protocol/src/rpc.rs");
    let link = "xcr_p2p";
    let mut tables = Vec::new();
    for (name, label) in [("NodeRpcRequest", "request"), ("NodeRpcResponse", "response")] {
        let table = read(&format!("crates/xcr-wire-protocol/src/rpc/{label}_table.rs"));
        let vs = parse_enum(&src, name, &table);
        let mut html = String::new();
        let _ = writeln!(html, "<p class=\"ref-count\">{} {label} types in <code>{link}::{name}</code>.</p>", vs.len());
        html.push_str("<div class=\"table-scroll\"><table class=\"ref-table\">\n<thead><tr><th scope=\"col\">Tag</th><th scope=\"col\">Message</th><th scope=\"col\">Fields</th></tr></thead>\n<tbody>\n");
        for v in &vs {
            let fields: Vec<String> = v
                .fields
                .iter()
                .map(|(n, t)| if n == "0" { format!("<code>{}</code>", esc(t)) } else { format!("<code>{}: {}</code>", esc(n), esc(t)) })
                .collect();
            let id = format!("{}-{}", if label == "request" { "req" } else { "resp" }, v.name);
            let doc = if v.doc.is_empty() { String::new() } else { format!("<br><span class=\"muted\">{}</span>", md_inline(&v.doc)) };
            let _ = writeln!(
                html,
                "<tr id=\"{id}\"><td class=\"num\">{}</td><td><code>{}</code>{doc}</td><td>{}</td></tr>",
                v.opcode.map(|o| o.to_string()).unwrap_or_else(|| "–".into()),
                v.name,
                if fields.is_empty() { "–".to_owned() } else { fields.join(" ") }
            );
            search.push(SearchEntry::new(&v.name, &format!("rpc/#{id}"), &format!("Node RPC {label}"), &v.doc));
        }
        html.push_str("</tbody>\n</table></div>\n");
        tables.push(html);
    }
    let resp = tables.pop().unwrap();
    (tables.pop().unwrap(), resp)
}

// ---------------------------------------------------------------------------------------------
// SDK
// ---------------------------------------------------------------------------------------------

struct SdkItem {
    kind: &'static str,
    name: String,
    sig: String,
    doc: String,
    /// Public fields or variants (structs and enums), methods (impl blocks).
    members: Vec<(String, String)>,
}

struct SdkModule {
    name: String,
    summary: String,
    items: Vec<SdkItem>,
    reexported: BTreeSet<String>,
    /// The file the module's items were read from, as shown on its page.
    source: String,
}

fn normalise_sig(s: &str) -> String {
    let mut out = String::new();
    let mut last_space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !last_space {
                out.push(' ');
            }
            last_space = true;
        } else {
            out.push(c);
            last_space = false;
        }
    }
    out.replace("( ", "(").replace(", )", ")").replace(" )", ")").replace("< ", "<").replace(", >", ">").trim().to_owned()
}

fn item_kind(t: &str) -> Option<&'static str> {
    for (p, k) in [
        ("pub fn ", "fn"),
        ("pub const fn ", "fn"),
        ("pub struct ", "struct"),
        ("pub enum ", "enum"),
        ("pub const ", "const"),
        ("pub static ", "const"),
        ("pub trait ", "trait"),
        ("pub type ", "type"),
    ] {
        if t.starts_with(p) {
            return Some(k);
        }
    }
    None
}

fn item_name(t: &str) -> String {
    let after = ["fn ", "struct ", "enum ", "const ", "static ", "trait ", "type "]
        .iter()
        .filter_map(|k| t.find(k).map(|i| &t[i + k.len()..]))
        .next()
        .unwrap_or("");
    after.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect()
}

/// Signature from `lines[k]` up to the opening `{` or the `;`.
fn take_sig(lines: &[&str], k: &mut usize) -> String {
    let mut sig = String::new();
    while *k < lines.len() {
        let l = lines[*k];
        sig.push_str(l.trim());
        sig.push(' ');
        let t = l.trim_end();
        if t.ends_with('{') || t.ends_with(';') || t.ends_with('}') {
            break;
        }
        *k += 1;
    }
    let s = sig.trim();
    let s = if let Some(i) = s.find(" = ") {
        if s.starts_with("pub const") || s.starts_with("pub static") { &s[..i] } else { s }
    } else {
        s
    };
    normalise_sig(s.trim_end_matches('{').trim_end_matches(';').trim_end_matches('}').trim())
}

/// Advances past a single Rust item starting at `start` (skipping strings, chars and comments).
/// For `use` statements, scans to the terminating `;`; for other items, stops after the first
/// top-level `;` or the matching `}` of the first `{`.
fn skip_item(src: &str, start: usize, is_use: bool) -> usize {
    let b = src.as_bytes();
    let mut i = start;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                let mut depth = 1usize;
                while i + 1 < b.len() && depth > 0 {
                    if b[i] == b'/' && b[i + 1] == b'*' {
                        depth += 1;
                        i += 2;
                    } else if b[i] == b'*' && b[i + 1] == b'/' {
                        depth -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            b'r' if (b.get(i + 1) == Some(&b'#') || b.get(i + 1) == Some(&b'"'))
                && (i == 0 || !is_ident_char(b[i - 1])) =>
            {
                let mut hashes = 0;
                let mut j = i + 1;
                while b.get(j) == Some(&b'#') {
                    hashes += 1;
                    j += 1;
                }
                if b.get(j) == Some(&b'"') {
                    let closing: String = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
                    let rest = &src[j + 1..];
                    i = j + 1 + rest.find(&closing).unwrap_or(rest.len()) + closing.len();
                    continue;
                }
            }
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'\'' => {
                if b.get(i + 1) == Some(&b'\\') {
                    i += 2;
                    while i < b.len() && b[i] != b'\'' {
                        i += 1;
                    }
                } else if b.get(i + 2) == Some(&b'\'') {
                    i += 2;
                }
            }
            b';' => return i + 1,
            b'{' if !is_use => return block_end(src, i) + 1,
            _ => {}
        }
        i += 1;
    }
    b.len()
}

/// Drops `#[cfg(test)]` items (test imports, helper functions, and `mod tests` blocks) and
/// deprecated compatibility shims (`// xcr-rename: keep-begin` .. `// xcr-rename: keep-end`)
/// so generated docs show only active production APIs.
fn strip_tests_and_deprecated(src: &str) -> String {
    let mut no_dep = String::with_capacity(src.len());
    let mut skipping_deprecated = false;
    for line in src.lines() {
        let t = line.trim();
        if t.starts_with("// xcr-rename: keep-begin") {
            skipping_deprecated = true;
            continue;
        }
        if t.starts_with("// xcr-rename: keep-end") {
            skipping_deprecated = false;
            continue;
        }
        if !skipping_deprecated {
            no_dep.push_str(line);
            no_dep.push('\n');
        }
    }

    let mut out = String::with_capacity(no_dep.len());
    let bytes = no_dep.as_bytes();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let line_end = no_dep[pos..].find('\n').map_or(bytes.len(), |x| pos + x + 1);
        let t = no_dep[pos..line_end].trim();
        if t.starts_with("#[cfg(test)]") || t.starts_with("#[cfg(all(test,") {
            // Skip any stacked attributes, comments, or blank lines attached to the test item.
            let mut cur = line_end;
            while cur < bytes.len() {
                let next_end = no_dep[cur..].find('\n').map_or(bytes.len(), |x| cur + x + 1);
                let ct = no_dep[cur..next_end].trim();
                if ct.is_empty() || ct.starts_with("//") || ct.starts_with("#[") {
                    cur = next_end;
                } else {
                    break;
                }
            }
            if cur >= bytes.len() {
                break;
            }
            let item_head = no_dep[cur..].trim_start();
            let is_use = item_head.starts_with("use ")
                || item_head.starts_with("pub use ")
                || item_head.starts_with("pub(crate) use ")
                || item_head.starts_with("pub(super) use ");
            let end = skip_item(&no_dep, cur, is_use);
            pos = no_dep[end..].find('\n').map_or(bytes.len(), |x| end + x + 1);
            continue;
        }
        out.push_str(&no_dep[pos..line_end]);
        pos = line_end;
    }
    out
}

/// The source file of module `module` of crate `xcr_{krate}`, as a `crates/…` path, if it exists.
fn external_module_path(krate: &str, module: &str) -> Option<String> {
    let krate = krate.replace('_', "-");
    let direct = format!("crates/xcr-{krate}/src/{module}.rs");
    if resolve_source_path(&direct).exists() {
        return Some(direct);
    }
    None
}

/// Reads `crates/xcr-{krate}/src/{module}.rs` plus any child modules declared in
/// `crates/xcr-{krate}/src/{module}/*.rs`. `krate` is the crate name after `xcr_` as written in
/// a `use` path (`wire_protocol` for `crates/xcr-wire-protocol`).
fn read_external_crate_module(krate: &str, module: &str) -> String {
    let path = external_module_path(krate, module).unwrap_or_else(|| {
        let k = krate.replace('_', "-");
        format!("crates/xcr-{k}/src/{module}.rs")
    });
    let stem_dir = path.trim_end_matches(".rs");
    let main_part = strip_tests_and_deprecated(&read(&path));
    let mut out = main_part.clone();
    for sub in main_part.lines() {
        let t = sub.trim();
        let child = t
            .strip_prefix("pub mod ")
            .or_else(|| t.strip_prefix("mod "))
            .and_then(|r| r.strip_suffix(';'));
        if let Some(c) = child
            && c != "tests"
            && (main_part.contains(&format!("pub use {c}::"))
                || main_part.contains(&format!("pub use self::{c}::")))
        {
            let child_file = format!("{stem_dir}/{c}.rs");
            if resolve_source_path(&child_file).exists() {
                let child_src = strip_tests_and_deprecated(&read(&child_file));
                for l in child_src.lines() {
                    if !l.trim_start().starts_with("//!") {
                        out.push_str(l);
                        out.push('\n');
                    }
                }
            }
        }
    }
    out
}

/// An SDK module may hand its whole contents on from another crate
/// (`pub use xcr_contracts::tokens::*;` or a braced `pub use xcr_contracts::restricted_keys::{…};`),
/// or keep them in files of its own (`mod plans; pub use plans::*;`, with the code in
/// `<module>/plans.rs`). The reference documents what the module offers, so this returns the
/// source it re-exports, in the order of the `pub use` lines, then any of its files that only add
/// methods, along with an optional allowlist when items were re-exported via braces `{…}`.
fn follow_glob_reexports(name: &str, own: &str, allow_local_children: bool) -> (String, Option<BTreeSet<String>>) {
    let mut seen_ext = BTreeSet::new();
    follow_glob_reexports_inner(name, own, 0, allow_local_children, &mut seen_ext)
}

fn collect_declared_item_names(src: &str, set: &mut BTreeSet<String>) {
    for l in src.lines() {
        let t = l.trim();
        if item_kind(t).is_some() {
            set.insert(item_name(t));
        }
    }
}

fn follow_glob_reexports_inner(
    name: &str,
    own: &str,
    depth: usize,
    allow_local_children: bool,
    seen_ext: &mut BTreeSet<(String, String)>,
) -> (String, Option<BTreeSet<String>>) {
    let mut followed = String::new();
    let mut local_children_src = String::new();
    let mut from_other_crate = false;
    let mut allowed: Option<BTreeSet<String>> = None;
    let mut children: Vec<&str> = if allow_local_children && depth == 0 {
        own.lines()
            .filter_map(|l| l.trim().strip_prefix("mod ")?.strip_suffix(';'))
            .filter(|c| *c != "tests")
            .collect()
    } else {
        Vec::new()
    };
    for line in own.lines() {
        let Some(path) = line.trim().strip_prefix("pub use ").and_then(|r| r.strip_suffix("::*;")) else {
            continue;
        };
        if let Some(path) = path.strip_prefix("xcr_") {
            let Some((krate, module)) = path.split_once("::") else { continue };
            if module.contains("::") {
                continue;
            }
            let ext_src = read_external_crate_module(krate, module);
            if depth < 2 && ext_src.contains("pub use xcr_") {
                let (nested, nested_allowed) = follow_glob_reexports_inner(name, &ext_src, depth + 1, false, seen_ext);
                followed.push_str(&nested);
                followed.push('\n');
                if let Some(na) = nested_allowed {
                    allowed.get_or_insert_with(BTreeSet::new).extend(na);
                }
            } else if seen_ext.insert((krate.to_owned(), module.to_owned())) {
                followed.push_str(&ext_src);
                followed.push('\n');
            }
            from_other_crate = true;
        } else if !path.contains("::") && children.iter().any(|c| *c == path) {
            push_child(&mut local_children_src, name, path);
            children.retain(|c| *c != path);
        }
    }
    // Braced re-exports from another crate (`pub use xcr_contracts::restricted_keys::{ ... };`).
    let mut s = 0;
    while let Some(p) = own[s..].find("pub use xcr_") {
        let i = s + p + 12;
        let Some(semi) = own[i..].find(';') else { break };
        let stmt = &own[i..i + semi];
        s = i + semi + 1;
        if let Some((path, braced)) = stmt.split_once("::{")
            && let Some((krate, module)) = path.trim().split_once("::")
            && !module.contains("::")
        {
            if seen_ext.insert((krate.to_owned(), module.to_owned())) {
                followed.push_str(&read_external_crate_module(krate, module));
                followed.push('\n');
            }
            from_other_crate = true;
            let set = allowed.get_or_insert_with(BTreeSet::new);
            for tok in braced.trim_end_matches('}').split(',') {
                let item = tok.split(" as ").last().unwrap_or(tok).trim();
                if !item.is_empty() {
                    set.insert(item.to_owned());
                }
            }
            collect_declared_item_names(own, set);
        } else if !stmt.contains('{') && !stmt.contains('*') {
            // Single-item re-export (`pub use xcr_state_transition::fast_pay::fast_transfer_commit_tag;`).
            let parts: Vec<&str> = stmt.trim().split("::").collect();
            if parts.len() == 3 {
                let (krate, module, item_raw) = (parts[0], parts[1], parts[2]);
                let item = item_raw.split(" as ").last().unwrap_or(item_raw).trim();
                if !item.is_empty() && external_module_path(krate, module).is_some() {
                    if seen_ext.insert((krate.to_owned(), module.to_owned())) {
                        followed.push_str(&read_external_crate_module(krate, module));
                        followed.push('\n');
                    }
                    from_other_crate = true;
                    let set = allowed.get_or_insert_with(BTreeSet::new);
                    set.insert(item.to_owned());
                    collect_declared_item_names(own, set);
                }
            }
        }
    }
    // A file with only methods of types declared elsewhere has nothing to re-export.
    for child in children {
        push_child(&mut local_children_src, name, child);
    }
    if !local_children_src.is_empty() {
        if let Some(set) = allowed.as_mut() {
            collect_declared_item_names(&local_children_src, set);
        }
        followed.push_str(&local_children_src);
    }
    if followed.is_empty() && !from_other_crate {
        return (own.to_owned(), None);
    }
    if !from_other_crate {
        // The module's own items come first in its file, ahead of the `mod` lines.
        return (format!("{own}\n{followed}"), None);
    }
    for line in own.lines() {
        if !line.trim_start().starts_with("//!") {
            followed.push_str(line);
            followed.push('\n');
        }
    }
    (followed, allowed)
}

/// Appends the source of `<module>/<child>.rs`, without its tests and its module comment.
fn push_child(out: &mut String, module: &str, child: &str) {
    let src = strip_tests_and_deprecated(&read(&format!("crates/xcr-sdk/src/{module}/{child}.rs")));
    for l in src.lines() {
        if !l.trim_start().starts_with("//!") {
            out.push_str(l);
            out.push('\n');
        }
    }
}

/// Removes up to `n` leading spaces from every line (the body of an inline `pub mod`).
fn dedent(src: &str, n: usize) -> String {
    let mut out = String::with_capacity(src.len());
    for l in src.lines() {
        let cut = l.len() - l.trim_start_matches(' ').len();
        out.push_str(&l[cut.min(n)..]);
        out.push('\n');
    }
    out
}

/// Modules of other crates that `xcr-sdk/src/lib.rs` re-exports whole, as `(name in the SDK,
/// crate, source path)`: `pub use xcr_secrets::admin_cookie;`, or the modules among a braced
/// list (`pub use xcr_contracts::{bundles, checks as cheques, …};`). A name in a list is a module
/// if the crate has a file for it; under `orig as alias` the crate's file may carry either name
/// (the original first, so a crate that has since renamed the module is still found). Lines that
/// reach into a module (`pub use xcr_release::archive_manifest::*;`) re-export items, not modules.
fn sdk_external_modules(lib: &str) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    let mut s = 0;
    while let Some(p) = lib[s..].find("pub use xcr_") {
        let i = s + p + "pub use xcr_".len();
        let Some(semi) = lib[i..].find(';') else { break };
        let stmt = &lib[i..i + semi];
        s = i + semi + 1;
        let Some((krate, rest)) = stmt.split_once("::") else { continue };
        let rest = rest.trim();
        let entries: Vec<&str> = match rest.strip_prefix('{') {
            Some(list) => list.trim_end_matches('}').split(',').collect(),
            None => vec![rest],
        };
        for e in entries {
            let e = e.trim();
            if e.is_empty() || e.contains("::") || e.contains('*') {
                continue;
            }
            let (orig, alias) = match e.split_once(" as ") {
                Some((o, a)) => (o.trim(), a.trim()),
                None => (e, e),
            };
            if !alias.starts_with(|c: char| c.is_ascii_lowercase()) || out.iter().any(|m| m.0 == alias) {
                continue;
            }
            if let Some(path) = external_module_path(krate, alias).or_else(|| external_module_path(krate, orig)) {
                out.push((alias.to_owned(), krate.to_owned(), path));
            }
        }
    }
    out
}

/// Inline modules of `xcr-sdk/src/lib.rs` (`pub mod release_authority { pub use …; }`), as
/// `(name, body)` with the body dedented to column 0.
fn sdk_inline_modules(lib: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut offset = 0;
    for line in lib.split_inclusive('\n') {
        let at = offset;
        offset += line.len();
        let Some(name) = line.trim_end().strip_prefix("pub mod ").and_then(|r| r.strip_suffix(" {")) else {
            continue;
        };
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let open = at + line.rfind('{').unwrap();
        let close = block_end(lib, open);
        out.push((name.to_owned(), dedent(&lib[open + 1..close], 4)));
    }
    out
}

/// The summary `SDK_MODULES` gives module `name`.
fn sdk_summary(name: &str) -> Option<&'static str> {
    SDK_MODULES.iter().find(|m| m.0 == name).map(|m| m.1)
}

fn parse_sdk() -> Vec<SdkModule> {
    let lib = strip_tests_and_deprecated(&read("crates/xcr-sdk/src/lib.rs"));
    let pub_mods: BTreeSet<String> = lib
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub mod ")?.strip_suffix(';'))
        .map(str::to_owned)
        .collect();
    let mut reexports: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut s = 0;
    while let Some(p) = lib[s..].find("pub use ") {
        let i = s + p + 8;
        let end = i + lib[i..].find(';').unwrap();
        let stmt = &lib[i..end];
        if let Some((m, rest)) = stmt.split_once("::") {
            let names = rest.trim().trim_start_matches('{').trim_end_matches('}');
            for n in names.split(',') {
                let n = n.trim();
                if !n.is_empty() {
                    reexports.entry(m.trim().to_owned()).or_default().insert(n.to_owned());
                }
            }
        }
        s = end;
    }

    // Every module's source: (name, text, allowlist of re-exported items, source file).
    let mut sources: Vec<(String, String, Option<BTreeSet<String>>, String)> = Vec::new();
    // 1. The SDK's own files (`pub mod x;` → `src/x.rs`).
    let mut files: Vec<PathBuf> = fs::read_dir(resolve_source_path("crates/xcr-sdk/src"))
        .unwrap_or_else(|e| die(&format!("xcr-sdk: {e}")))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for f in files {
        let name = f.file_stem().unwrap().to_string_lossy().into_owned();
        if name == "lib" || !pub_mods.contains(&name) {
            continue;
        }
        let text = fs::read_to_string(&f).unwrap();
        let (text, allowed_items) = follow_glob_reexports(&name, &strip_tests_and_deprecated(&text), true);
        let source = format!("crates/xcr-sdk/src/{name}.rs");
        sources.push((name, text, allowed_items, source));
    }
    // 2. Whole modules of other crates re-exported by lib.rs.
    for (name, krate, path) in sdk_external_modules(&lib) {
        if sources.iter().any(|m| m.0 == name) {
            continue;
        }
        let module = path.rsplit('/').next().unwrap_or("").trim_end_matches(".rs");
        let raw = read_external_crate_module(&krate, module);
        let (text, allowed_items) = follow_glob_reexports(&name, &raw, false);
        sources.push((name, text, allowed_items, path));
    }
    // 3. Inline `pub mod x { pub use xcr_<crate>::<module>::*; … }` in lib.rs.
    for (name, body) in sdk_inline_modules(&lib) {
        if sources.iter().any(|m| m.0 == name) {
            continue;
        }
        let (text, allowed_items) = follow_glob_reexports(&name, &body, false);
        sources.push((name, text, allowed_items, "crates/xcr-sdk/src/lib.rs".to_owned()));
    }
    sources.sort_by(|a, b| a.0.cmp(&b.0));

    let mut mods = Vec::new();
    for (name, text, allowed_items, source) in sources {
        let text = text.as_str();
        let lines: Vec<&str> = text.lines().collect();
        let mut items: Vec<SdkItem> = Vec::new();
        let mut doc: Vec<String> = Vec::new();
        let mut module_doc: Vec<String> = Vec::new();
        let mut impl_target: Option<String> = None;
        let mut k = 0;
        while k < lines.len() {
            let line = lines[k];
            let ind = line.len() - line.trim_start().len();
            let t = line.trim();
            if let Some(d) = t.strip_prefix("//!") {
                module_doc.push(d.trim().to_owned());
                k += 1;
                continue;
            }
            if let Some(d) = t.strip_prefix("///") {
                doc.push(d.trim().to_owned());
                k += 1;
                continue;
            }
            if t.starts_with("#[") {
                k += 1;
                continue;
            }
            if ind == 0 && t.starts_with("impl") && t.ends_with('{') {
                let head = t.trim_end_matches('{').trim();
                let target = head.rsplit(" for ").next().unwrap_or(head);
                let target = target.trim_start_matches("impl").trim();
                let target = if target.starts_with('<') {
                    let mut depth = 0;
                    let mut cut = 0;
                    for (i, c) in target.char_indices() {
                        if c == '<' {
                            depth += 1;
                        } else if c == '>' {
                            depth -= 1;
                            if depth == 0 {
                                cut = i + 1;
                                break;
                            }
                        }
                    }
                    target[cut..].trim()
                } else {
                    target
                };
                let tn: String = target.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                impl_target = if head.contains(" for ") { None } else { Some(tn) };
                if head.contains(" for ") {
                    // Skip trait impls entirely.
                    // Byte offset of this line (files may have CRLF endings).
                    let open = text.split_inclusive('\n').take(k).map(str::len).sum::<usize>() + line.rfind('{').unwrap();
                    let close = block_end(text, open);
                    let closing_line = text[..close].lines().count();
                    k = closing_line;
                    impl_target = None;
                    doc.clear();
                    continue;
                }
                doc.clear();
                k += 1;
                continue;
            }
            if ind == 0 && t == "}" {
                impl_target = None;
                doc.clear();
                k += 1;
                continue;
            }
            if let Some(kind) = item_kind(t) {
                if ind == 0 {
                    let name_i = item_name(t);
                    let sig = take_sig(&lines, &mut k);
                    let mut members = Vec::new();
                    if (kind == "struct" || kind == "enum") && lines[k].trim_end().ends_with('{') {
                        // fields / variants until the closing `}` at column 0
                        let mut j = k + 1;
                        let mut mdoc: Vec<String> = Vec::new();
                        while j < lines.len() && lines[j].trim_end() != "}" {
                            let l = lines[j];
                            let li = l.len() - l.trim_start().len();
                            let lt = l.trim();
                            if li == 4 {
                                if let Some(d) = lt.strip_prefix("///") {
                                    mdoc.push(d.trim().to_owned());
                                } else if lt.starts_with("#[") {
                                } else if kind == "struct" && lt.starts_with("pub ") {
                                    members.push((normalise_sig(lt.trim_end_matches(',')), first_paragraph(&mdoc)));
                                    mdoc.clear();
                                } else if kind == "enum" && lt.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                                    let v: String = lt.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                                    members.push((v, first_paragraph(&mdoc)));
                                    mdoc.clear();
                                } else {
                                    mdoc.clear();
                                }
                            }
                            j += 1;
                        }
                        k = j;
                    }
                    if !items.iter().any(|it| it.kind == kind && it.name == name_i) {
                        items.push(SdkItem { kind, name: name_i, sig, doc: first_paragraph(&doc), members });
                    }
                } else if ind == 4 && kind != "struct" && kind != "enum" {
                    if let Some(target) = impl_target.clone() {
                        let sig = take_sig(&lines, &mut k);
                        let d = first_paragraph(&doc);
                        if let Some(owner) = items.iter_mut().rev().find(|i| i.name == target) {
                            owner.members.push((format!("{sig}"), d));
                        } else {
                            items.push(SdkItem {
                                kind: "impl",
                                name: target.clone(),
                                sig: format!("impl {target}"),
                                doc: String::new(),
                                members: vec![(sig, d)],
                            });
                        }
                    }
                }
                doc.clear();
                k += 1;
                continue;
            }
            if !t.is_empty() {
                doc.clear();
            }
            k += 1;
        }
        if let Some(allowed) = &allowed_items {
            items.retain(|it| allowed.contains(&it.name));
        }
        let summary = sdk_summary(&name).map(str::to_owned).unwrap_or_else(|| {
            die(&format!("SDK_MODULES: missing summary for xcr_sdk::{name}"));
        });
        let reexported = reexports.get(&name).cloned().unwrap_or_default();
        mods.push(SdkModule { name, summary, items, reexported, source });
    }
    for (m, _) in SDK_MODULES {
        if !mods.iter().any(|x| x.name == *m) {
            die(&format!("SDK_MODULES: xcr_sdk::{m} no longer exists"));
        }
    }
    mods
}

fn gen_sdk_index(mods: &[SdkModule], search: &mut Vec<SearchEntry>) -> String {
    let mut html = String::new();
    html.push_str("<div class=\"table-scroll\"><table>\n<thead><tr><th scope=\"col\">Module</th><th scope=\"col\">What's in it</th><th scope=\"col\">Items</th></tr></thead>\n<tbody>\n");
    for m in mods {
        let n = m.items.len();
        let _ = writeln!(html, "<tr><td><a href=\"{0}/\"><code>{0}</code></a></td><td>{1}</td><td class=\"num\">{n}</td></tr>", m.name, m.summary);
        search.push(SearchEntry::new(&format!("xcr_sdk::{}", m.name), &format!("sdk/{}/", m.name), "SDK module", &strip_tags(&m.summary)));
    }
    html.push_str("</tbody>\n</table></div>\n");
    html
}

fn gen_sdk_module(m: &SdkModule, search: &mut Vec<SearchEntry>) -> String {
    let mut html = String::new();
    let groups: [(&str, &[&str]); 4] = [
        ("Types", &["struct", "enum", "trait", "type", "impl"]),
        ("Functions", &["fn"]),
        ("Constants", &["const"]),
        ("", &[]),
    ];
    for (title, kinds) in groups.iter().filter(|g| !g.0.is_empty()) {
        let items: Vec<&SdkItem> = m.items.iter().filter(|i| kinds.contains(&i.kind)).collect();
        if items.is_empty() {
            continue;
        }
        let _ = writeln!(html, "<h2 id=\"{}\">{title}</h2>", slug(title));
        for it in items {
            let path = if m.reexported.contains(&it.name) {
                format!("xcr_sdk::{}", it.name)
            } else {
                format!("xcr_sdk::{}::{}", m.name, it.name)
            };
            let _ = writeln!(html, "<article class=\"ref-item\" id=\"{}\">", esc(&it.name));
            let _ = writeln!(html, "<h3><code>{}</code> <span class=\"chip\">{}</span></h3>", esc(&path), it.kind);
            let _ = writeln!(html, "<pre class=\"sig\"><code>{}</code></pre>", esc(&it.sig));
            if !it.doc.is_empty() {
                let _ = writeln!(html, "<p>{}</p>", md_inline(&it.doc));
            }
            if !it.members.is_empty() {
                let label = match it.kind {
                    "struct" => "Public fields and methods",
                    "enum" => "Variants and methods",
                    _ => "Methods",
                };
                let _ = writeln!(html, "<details class=\"members\"><summary>{label} ({})</summary><ul>", it.members.len());
                for (sig, d) in &it.members {
                    let _ = write!(html, "<li><code>{}</code>", esc(sig));
                    if !d.is_empty() {
                        let _ = write!(html, "<br><span class=\"muted\">{}</span>", md_inline(d));
                    }
                    html.push_str("</li>\n");
                }
                html.push_str("</ul></details>\n");
            }
            html.push_str("</article>\n");
            search.push(SearchEntry::new(&path, &format!("sdk/{}/#{}", m.name, it.name), "SDK item", &strip_tags(&md_inline(&it.doc))));
        }
    }
    html
}

// ---------------------------------------------------------------------------------------------
// Shell: head, header, sidebar, footer
// ---------------------------------------------------------------------------------------------

/// Fills every `<svg data-icon="name">…</svg>` in a page with that Phosphor icon (idempotent).
fn expand_icons(page: &str) -> String {
    let mut out = String::with_capacity(page.len());
    let mut rest = page;
    while let Some(i) = rest.find("<svg data-icon=\"") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 16..];
        let q = after.find('"').unwrap_or_else(|| die("bad data-icon"));
        let name = &after[..q];
        let end = after.find("</svg>").unwrap_or_else(|| die("unclosed data-icon svg")) + 6;
        let path = ICONS.iter().find(|x| x.0 == name).unwrap_or_else(|| die(&format!("no icon {name}"))).1;
        // Keep the author's own attributes (position and size inside a diagram, a class), and
        // drop the ones this writes, so running it again changes nothing.
        let open_end = after.find('>').unwrap_or_else(|| die("bad data-icon svg"));
        let mut extra = after[q + 1..open_end].trim_end_matches('/').to_owned();
        for generated in [" viewBox=\"0 0 256 256\"", " fill=\"currentColor\"", " aria-hidden=\"true\"", " focusable=\"false\""] {
            extra = extra.replace(generated, "");
        }
        let _ = write!(out, "<svg data-icon=\"{name}\"{} viewBox=\"0 0 256 256\" fill=\"currentColor\" aria-hidden=\"true\" focusable=\"false\">{path}</svg>", extra.trim_end());
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

fn icon(name: &str) -> String {
    let path = ICONS.iter().find(|i| i.0 == name).unwrap_or_else(|| die(&format!("no icon {name}"))).1;
    format!("<svg viewBox=\"0 0 256 256\" fill=\"currentColor\" aria-hidden=\"true\" focusable=\"false\">{path}</svg>")
}

/// `prefix` leads from the page's directory to the site root ("" or "../" or "../../").
fn gen_head(prefix: &str, title: &str, description: &str) -> String {
    let full = if title == PAGES[0].title { format!("{title} · {SITE_NAME}") } else { format!("{title} · {SITE_NAME}") };
    format!(
        r#"<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'self'; img-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-src 'none'">
<meta name="referrer" content="no-referrer">
<meta name="color-scheme" content="light dark">
<title>{}</title>
<meta name="description" content="{}">
<link rel="icon" href="{prefix}../shared/logo.svg" type="image/svg+xml">
<script src="{prefix}../shared/theme.js"></script>
<link rel="stylesheet" href="{prefix}../shared/credits.css">
<link rel="stylesheet" href="{prefix}assets/dev.css">
<script src="{prefix}assets/dev.js" defer></script>
"#,
        esc(&full),
        esc(description)
    )
}

fn gen_header(prefix: &str, current: &str) -> String {
    let mut nav = String::new();
    let mut mnav = String::new();
    for p in PAGES.iter().skip(1) {
        let cur = if p.dir == current { " aria-current=\"page\"" } else { "" };
        let _ = write!(mnav, "<a href=\"{prefix}{}/\"{cur}>{}</a>", p.dir, p.title);
        if p.nav.is_empty() {
            continue;
        }
        // "Reference" stands for the SDK, RPC, CLI, Rustdoc and Maps pages together.
        let in_reference = p.dir == "sdk" && matches!(current, "rpc" | "cli" | "rustdoc" | "maps");
        let cur = if in_reference { " aria-current=\"true\"" } else { cur };
        let _ = write!(nav, "<a href=\"{prefix}{}/\"{cur}>{}</a>", p.dir, p.nav);
    }
    let home = if prefix.is_empty() { "./".to_owned() } else { prefix.to_owned() };
    format!(
        r##"<a class="skip-link" href="#main">Skip to content</a>
<nav class="site-switcher" aria-label="Credits sites">
  <div class="container">
    <a href="https://xcr-credits.com/">Product</a>
    <a href="https://xcr-credits.org/">Project</a>
    <a href="https://xcr-credits.dev/" aria-current="true">Developers</a>
    <a href="https://xcr-credits.net/">Network</a>
  </div>
</nav>
<header class="site-header">
  <div class="container">
    <a class="brand" href="{home}">
      <img src="{prefix}../shared/logo.svg" alt="" width="28" height="28">
      <span>Credits</span><span class="site-name">Developers</span>
    </a>
    <nav class="site-nav" aria-label="Main">{nav}</nav>
    <div class="header-actions">
      <button class="icon-btn" type="button" data-theme-toggle aria-label="Switch light or dark theme" title="Switch light or dark theme">{}</button>
      <details class="mobile-nav">
        <summary class="icon-btn" aria-label="Menu" title="Menu">{}</summary>
        <nav class="mobile-nav-panel" aria-label="Mobile navigation">{mnav}<a class="menu-cta" href="{home}#hello">Start building</a></nav>
      </details>
      <a class="btn btn-primary btn-sm" href="{home}#hello">Start building</a>
    </div>
  </div>
</header>
"##,
        icon("circle-half"),
        icon("list")
    )
}

fn gen_sidebar(prefix: &str, current: &str, toc: &[(String, String)]) -> String {
    let mut h = String::new();
    let _ = write!(
        h,
        r#"<aside class="docs-nav" aria-label="Developer docs">
  <div class="docs-search" data-search hidden>
    <label for="docs-search-input" class="visually-hidden">Search the docs</label>
    <div class="search">{}<input id="docs-search-input" type="search" placeholder="Search the docs" autocomplete="off" spellcheck="false" aria-describedby="docs-search-status" aria-controls="docs-search-results"></div>
    <p id="docs-search-status" class="search-status" role="status" aria-live="polite"></p>
    <ul id="docs-search-results" class="search-results"></ul>
  </div>
  <details class="docs-menu" open>
    <summary>Contents</summary>
"#,
        icon("magnifying-glass")
    );
    for g in SIDEBAR_GROUPS {
        let _ = writeln!(h, "    <h4>{g}</h4>");
        for p in PAGES.iter().filter(|p| p.group == *g) {
            if p.dir == current {
                let _ = writeln!(h, "    <a href=\"{prefix}{}/\" aria-current=\"page\">{}</a>", p.dir, p.title);
                if !toc.is_empty() && current != "rustdoc" {
                    h.push_str("    <ul class=\"toc\">\n");
                    for (id, text) in toc {
                        let _ = writeln!(h, "      <li><a href=\"#{id}\">{}</a></li>", esc(text));
                    }
                    h.push_str("    </ul>\n");
                }
            } else {
                let _ = writeln!(h, "    <a href=\"{prefix}{}/\">{}</a>", p.dir, p.title);
            }
        }
    }
    let _ = writeln!(h, "    <h4>Elsewhere</h4>\n    <a href=\"https://xcr-credits.net/\">Network status</a>\n    <a href=\"https://github.com/stkeights/credits\">Source code</a>");
    h.push_str("  </details>\n</aside>\n");
    h
}

fn gen_footer() -> String {
    r#"<footer class="site-footer">
  <div class="container">
    <div class="footer-grid">
      <div>
        <a class="brand" href="https://xcr-credits.com/"><img src="LOGO" alt="" width="28" height="28"><span>Credits</span></a>
        <p class="muted footer-blurb">Private, instant digital cash. Mainnet opens on 1 January 2027 (2027-01-01T00:00:00Z).</p>
      </div>
      <div>
        <h2 class="footer-title">Credits sites</h2>
        <ul>
          <li><a href="https://xcr-credits.com/">Product</a></li>
          <li><a href="https://xcr-credits.org/">Project</a></li>
          <li><a href="https://xcr-credits.dev/">Developers</a></li>
          <li><a href="https://xcr-credits.net/">Network</a></li>
        </ul>
      </div>
      <div>
        <h2 class="footer-title">Trust</h2>
        <ul>
          <li><a href="https://xcr-credits.org/claims/">Proof of claims</a></li>
          <li><a href="https://xcr-credits.org/security/">Security</a></li>
          <li><a href="https://xcr-credits.org/licence/">Licence</a></li>
          <li><a href="https://xcr-credits.org/brand/">Brand</a></li>
        </ul>
      </div>
      <div>
        <h2 class="footer-title">Help</h2>
        <ul>
          <li><a href="PREFIXrustdoc/">Rustdoc API</a></li>
          <li><a href="PREFIXmaps/">Codebase maps</a></li>
          <li><a href="PREFIXllms.txt">llms.txt</a></li>
          <li><a href="https://xcr-credits.com/help/">Help centre</a></li>
          <li><a href="https://github.com/stkeights/credits">Source code</a></li>
        </ul>
      </div>
    </div>
    <p class="legal">© 2026 Credits contributors. Software under Apache-2.0. No trackers, no cookies.</p>
  </div>
</footer>
"#
    .to_owned()
}

// ---------------------------------------------------------------------------------------------
// Marker replacement, pages, search index
// ---------------------------------------------------------------------------------------------

struct SearchEntry {
    title: String,
    url: String,
    kind: String,
    text: String,
}

impl SearchEntry {
    fn new(title: &str, url: &str, kind: &str, text: &str) -> Self {
        let mut text = text.trim().to_owned();
        if text.chars().count() > 140 {
            text = text.chars().take(137).collect::<String>() + "…";
        }
        Self { title: title.to_owned(), url: url.to_owned(), kind: kind.to_owned(), text }
    }
}

fn replace_block(page: &str, name: &str, content: &str) -> String {
    let open = format!("<!-- gen:{name} -->");
    let close = format!("<!-- /gen:{name} -->");
    let Some(a) = page.find(&open) else { return page.to_owned() };
    let b = page[a..].find(&close).map(|x| a + x).unwrap_or_else(|| die(&format!("unclosed gen:{name}")));
    format!("{}{open}\n{content}{close}{}", &page[..a], &page[b + close.len()..])
}

fn block_names(page: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut s = 0;
    while let Some(p) = page[s..].find("<!-- gen:") {
        let i = s + p + 9;
        let e = i + page[i..].find(" -->").unwrap();
        out.push(page[i..e].to_owned());
        s = e;
    }
    out
}

/// (id, text) of every `<h2 id=…>` in the page's main content.
fn headings(page: &str, tag: &str) -> Vec<(String, String)> {
    let main = page.find("<main").map(|i| &page[i..]).unwrap_or(page);
    let mut out = Vec::new();
    let pat = format!("<{tag} id=\"");
    let mut s = 0;
    while let Some(p) = main[s..].find(&pat) {
        let i = s + p + pat.len();
        let e = i + main[i..].find('"').unwrap();
        let id = main[i..e].to_owned();
        let gt = e + main[e..].find('>').unwrap() + 1;
        let close = gt + main[gt..].find(&format!("</{tag}>")).unwrap();
        out.push((id, strip_tags(&main[gt..close]).trim().to_owned()));
        s = close;
    }
    out
}

/// The text of the first `<p>` after `from` (for search snippets).
fn paragraph_after(page: &str, from: usize) -> String {
    page[from..]
        .find("<p>")
        .and_then(|i| {
            let a = from + i + 3;
            page[a..].find("</p>").map(|e| strip_tags(&page[a..a + e]))
        })
        .unwrap_or_default()
}

fn build(check_only: bool) {
    if !Path::new("web/dev").exists() {
        die("run this from the xcr-websites repository root");
    }
    if !is_protocol_root(&protocol_root()) {
        die("can't find xcr-protocol sources; set XCR_PROTOCOL_DIR or clone xcr-protocol alongside xcr-websites");
    }
    if !resolve_source_path("crates/xcr-cli/src/main.rs").exists() {
        die("can't find xcr-core sources; set XCR_CORE_DIR or clone xcr-core alongside xcr-websites");
    }
    if !resolve_source_path("crates/xcr-http-kit/src/jsonrpc.rs").exists() {
        die("can't find xcr-gateway sources; set XCR_GATEWAY_DIR or clone xcr-gateway alongside xcr-websites");
    }
    let mut search: Vec<SearchEntry> = Vec::new();
    let cli = parse_cli();
    let (cli_cmds, cli_opts) = gen_cli(&cli, &mut search);
    let jsonrpc = gen_jsonrpc(&mut search);
    let http = gen_http(&mut search);
    let (node_req, node_resp) = gen_node_rpc(&mut search);
    let sdk = parse_sdk();
    let sdk_index = gen_sdk_index(&sdk, &mut search);

    let mut changed: Vec<String> = Vec::new();
    fn write_file(changed: &mut Vec<String>, check_only: bool, path: &Path, content: &str) {
        // Compare without line endings, so a CRLF checkout isn't "out of date".
        let old = fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
        if old != content.replace("\r\n", "\n") {
            changed.push(path.display().to_string());
            if !check_only {
                if let Some(d) = path.parent() {
                    fs::create_dir_all(d).unwrap();
                }
                fs::write(path, content).unwrap_or_else(|e| die(&format!("{}: {e}", path.display())));
            }
        }
    }

    // Hand-written pages.
    for p in PAGES {
        let path = if p.dir.is_empty() { PathBuf::from(format!("{SITE}/index.html")) } else { PathBuf::from(format!("{SITE}/{}/index.html", p.dir)) };
        let prefix = if p.dir.is_empty() { "" } else { "../" };
        let mut page = fs::read_to_string(&path)
            .unwrap_or_else(|e| die(&format!("{}: {e}", path.display())))
            .replace("\r\n", "\n");
        for name in block_names(&page) {
            let content = match name.as_str() {
                "head" => gen_head(prefix, p.title, p.description),
                "header" => gen_header(prefix, p.dir),
                "footer" => gen_footer()
                    .replace("LOGO", &format!("{prefix}../shared/logo.svg"))
                    .replace("PREFIX", prefix),
                "sidebar" => continue,
                "cli-commands" => cli_cmds.clone(),
                "cli-options" => cli_opts.clone(),
                "rpc-jsonrpc" => jsonrpc.clone(),
                "rpc-http" => http.clone(),
                "rpc-node-requests" => node_req.clone(),
                "rpc-node-responses" => node_resp.clone(),
                "sdk-modules" => sdk_index.clone(),
                other => die(&format!("{}: unknown block gen:{other}", path.display())),
            };
            page = replace_block(&page, &name, &content);
        }
        page = expand_icons(&page);
        // The sidebar's contents list comes from the page's own headings, so it runs last.
        let toc = headings(&page, "h2");
        if page.contains("<!-- gen:sidebar -->") {
            page = replace_block(&page, "sidebar", &gen_sidebar(prefix, p.dir, &toc));
        }
        // Search: the page and its sections.
        let url = if p.dir.is_empty() { String::new() } else { format!("{}/", p.dir) };
        search.push(SearchEntry::new(p.title, &url, "Page", p.description));
        if !matches!(p.dir, "cli") {
            for tag in ["h2", "h3"] {
                for (id, text) in headings(&page, tag) {
                    let at = page.find(&format!("id=\"{id}\"")).unwrap_or(0);
                    if id.starts_with("cmd-") || id.starts_with("m-") {
                        continue;
                    }
                    search.push(SearchEntry::new(&text, &format!("{url}#{id}"), p.title, &paragraph_after(&page, at)));
                }
            }
        }
        write_file(&mut changed, check_only, &path, &page);
    }

    // SDK module pages.
    let template = read(&format!("{SITE}/sdk/index.html"));
    let shell_end = template.find("<main").unwrap_or_else(|| die("sdk page has no <main>"));
    let _ = shell_end;
    for m in &sdk {
        let body = gen_sdk_module(m, &mut search);
        let mut page = String::new();
        let title = format!("xcr_sdk::{}", m.name);
        let prefix = "../../";
        let mod_rustdoc = PathBuf::from(format!("{SITE}/rustdoc/crates/xcr-core/xcr_sdk/{}/index.html", m.name));
        let rustdoc_href = if mod_rustdoc.is_file() {
            format!("../../rustdoc/crates/xcr-core/xcr_sdk/{}/index.html", m.name)
        } else {
            "../../rustdoc/crates/xcr-core/xcr_sdk/index.html".to_owned()
        };
        let _ = write!(
            page,
            "<!doctype html>\n<html lang=\"en\">\n<head>\n<!-- gen:head -->\n{}<!-- /gen:head -->\n</head>\n<body data-root=\"{prefix}\">\n<!-- gen:header -->\n{}<!-- /gen:header -->\n<div class=\"container\">\n<div class=\"docs-layout\">\n<!-- gen:sidebar -->\nSIDEBAR<!-- /gen:sidebar -->\n<main id=\"main\" class=\"docs-main\" tabindex=\"-1\">\n<nav class=\"breadcrumb\" aria-label=\"Breadcrumb\"><a href=\"../\">SDK reference</a> <span aria-hidden=\"true\">/</span> <span aria-current=\"page\">{}</span></nav>\n<div class=\"prose wide\">\n<h1><code>{}</code></h1>\n<p class=\"lead\">{}</p>\n<p class=\"muted\">Generated from <code>{}</code>. Items re-exported at the crate root are shown with their short path. <a href=\"{}\">Open in Rustdoc</a>.</p>\n{body}</div>\n</main>\n</div>\n</div>\n<!-- gen:footer -->\n{}<!-- /gen:footer -->\n</body>\n</html>\n",
            gen_head(prefix, &title, &strip_tags(&m.summary)),
            gen_header(prefix, "sdk").replace("href=\"../../sdk/\" aria-current=\"page\"", "href=\"../../sdk/\" aria-current=\"true\""),
            esc(&m.name),
            esc(&title),
            m.summary,
            m.source,
            rustdoc_href,
            gen_footer()
                .replace("LOGO", &format!("{prefix}../shared/logo.svg"))
                .replace("PREFIX", prefix),
        );
        let toc = headings(&page, "h2");
        let mut sb = gen_sidebar(prefix, "sdk", &[]);
        // Under "SDK reference", list this module's sections.
        let mut toc_html = String::from("    <ul class=\"toc\">\n");
        let _ = writeln!(toc_html, "      <li><a href=\"#main\" aria-current=\"page\">{}</a></li>", esc(&m.name));
        for (id, t) in &toc {
            let _ = writeln!(toc_html, "      <li><a href=\"#{id}\">{}</a></li>", esc(t));
        }
        toc_html.push_str("    </ul>\n");
        sb = sb.replace(
            "<a href=\"../../sdk/\" aria-current=\"page\">SDK reference</a>\n",
            &format!("<a href=\"../../sdk/\" aria-current=\"true\">SDK reference</a>\n{toc_html}"),
        );
        page = page.replace("SIDEBAR", &sb);
        write_file(&mut changed, check_only, &PathBuf::from(format!("{SITE}/sdk/{}/index.html", m.name)), &page);
    }
    // Remove pages of modules that no longer exist.
    if let Ok(rd) = fs::read_dir(format!("{SITE}/sdk")) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let n = p.file_name().unwrap().to_string_lossy().into_owned();
                if !sdk.iter().any(|m| m.name == n) {
                    changed.push(p.display().to_string());
                    if !check_only {
                        let _ = fs::remove_dir_all(&p);
                    }
                }
            }
        }
    }

    // Search index.
    let mut json = String::from("[\n");
    for (i, e) in search.iter().enumerate() {
        let _ = write!(json, "[{},{},{},{}]", json_str(&e.title), json_str(&e.url), json_str(&e.kind), json_str(&e.text));
        json.push_str(if i + 1 < search.len() { ",\n" } else { "\n" });
    }
    json.push_str("]\n");
    write_file(&mut changed, check_only, &PathBuf::from(format!("{SITE}/assets/search-index.json")), &json);

    // Crate counts must match xcr-core.
    let crates = core_crates();
    let count_errs = crate_count_errors(&crates);
    if !count_errs.is_empty() {
        for l in &count_errs {
            eprintln!("{l}");
        }
        die(&format!("{} crate count(s) out of date with xcr-core", count_errs.len()));
    }
    println!("dev-site: crate counts match xcr-core's {} crates", crates.len());

    // Check every page on disk (skipping raw rustdoc crate output under `rustdoc/crates`,
    // which uses rustdoc's own HTML template, while still strictly linting `rustdoc/index.html`
    // and `maps/index.html`).
    let mut lint_errs = Vec::new();
    let mut dirs = vec![PathBuf::from(SITE)];
    let rustdoc_crates_dir = PathBuf::from(format!("{SITE}/rustdoc/crates"));
    let mut pages_checked = 0;
    while let Some(d) = dirs.pop() {
        for ent in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = ent.path();
            if p.is_dir() {
                if p != rustdoc_crates_dir {
                    dirs.push(p);
                }
            } else if p.extension().is_some_and(|x| x == "html") {
                pages_checked += 1;
                lint_errs.extend(lint_html(&p.display().to_string(), &fs::read_to_string(&p).unwrap_or_default()));
            }
        }
    }
    if !lint_errs.is_empty() {
        for l in &lint_errs {
            eprintln!("{l}");
        }
        die(&format!("{} HTML problem(s)", lint_errs.len()));
    }
    println!("dev-site: {pages_checked} pages pass the HTML check");

    if check_only {
        if changed.is_empty() {
            println!("dev-site: up to date");
        } else {
            for c in &changed {
                eprintln!("out of date: {c}");
            }
            die("generated files are out of date; run `dev-site build`");
        }
    } else {
        println!("dev-site: {} file(s) updated, {} search entries", changed.len(), search.len());
    }
}

// ---------------------------------------------------------------------------------------------
// HTML check: a strict structural check of every page the build writes (balanced, correctly
// nested tags; content-model rules the pages could plausibly break; unique ids). It isn't the W3C
// Nu checker, but it catches the mistakes hand-written pages make.
// ---------------------------------------------------------------------------------------------

const VOID: &[&str] = &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr", "path"];
const PHRASING_ONLY: &[&str] = &["p", "span", "code", "strong", "em", "small", "label", "h1", "h2", "h3", "h4", "h5", "h6", "summary", "button", "pre"];
const BLOCK: &[&str] = &["div", "p", "ul", "ol", "li", "table", "section", "article", "aside", "header", "footer", "nav", "main", "h1", "h2", "h3", "h4", "h5", "h6", "pre", "details", "blockquote", "form", "hr", "dl"];

/// `dev-site lint <dir>...`: the same HTML check over every page under each directory, for the
/// sites this program does not generate (scripts/build-sites.sh runs it on web/org).
fn lint_dirs(roots: &[String]) {
    if roots.is_empty() {
        die("usage: dev-site lint <dir>...");
    }
    let mut errs = Vec::new();
    let mut pages = 0;
    let mut dirs: Vec<PathBuf> = roots.iter().map(PathBuf::from).collect();
    while let Some(d) = dirs.pop() {
        let entries = fs::read_dir(&d).unwrap_or_else(|e| die(&format!("can't read {}: {e}", d.display())));
        for ent in entries.flatten() {
            let p = ent.path();
            if p.is_dir() {
                let is_rustdoc_crates = p.file_name().is_some_and(|n| n == "crates")
                    && p.parent().and_then(|par| par.file_name()).is_some_and(|n| n == "rustdoc");
                if p.file_name().is_none_or(|n| n != "src") && !is_rustdoc_crates {
                    dirs.push(p);
                }
            } else if p.extension().is_some_and(|x| x == "html") && p.file_name().is_some_and(|n| n != "partials.html") {
                pages += 1;
                errs.extend(lint_html(&p.display().to_string(), &fs::read_to_string(&p).unwrap_or_default()));
            }
        }
    }
    if !errs.is_empty() {
        for l in &errs {
            eprintln!("{l}");
        }
        die(&format!("{} HTML problem(s)", errs.len()));
    }
    println!("dev-site lint: {pages} pages pass the HTML check");
}

fn lint_html(name: &str, page: &str) -> Vec<String> {
    let mut errs = Vec::new();
    let mut e = |m: String| errs.push(format!("{name}: {m}"));
    if !page.starts_with("<!doctype html>") {
        e("missing <!doctype html>".into());
    }
    // A command a reader pastes into a shell names a release. A branch or "latest" can change
    // between the day the page was checked and the day it is run.
    for moving in [
        "raw.githubusercontent.com/stkeights/credits/main/",
        "raw.githubusercontent.com/stkeights/credits-protocol/main/",
        "/archive/refs/heads/",
        "/releases/latest/download/",
    ] {
        if page.contains(moving) {
            e(format!("downloads from {moving}, which is not a fixed release; name a release tag"));
        }
    }
    // English, of any region (xcr-credits.org is en-GB).
    let lang_ok = page.contains("<html lang=\"en\">") || page.contains("<html lang=\"en-");
    if !lang_ok {
        e("missing <html lang=\"en\"> (or en-<region>)".into());
    }
    for need in ["<meta charset=\"utf-8\">", "<title>", "<meta name=\"viewport\""] {
        if !page.contains(need) {
            e(format!("missing {need}"));
        }
    }
    let mut stack: Vec<String> = Vec::new();
    let mut ids: BTreeSet<String> = BTreeSet::new();
    let b = page.as_bytes();
    let mut i = 0;
    let mut line = 1;
    while i < b.len() {
        if b[i] == b'\n' {
            line += 1;
        }
        if b[i] != b'<' {
            i += 1;
            continue;
        }
        if page[i..].starts_with("<!--") {
            let end = page[i..].find("-->").map(|x| i + x + 3).unwrap_or(b.len());
            line += page[i..end].matches('\n').count();
            i = end;
            continue;
        }
        if page[i..].starts_with("<!") {
            i += page[i..].find('>').unwrap_or(0) + 1;
            continue;
        }
        let Some(close) = page[i..].find('>') else {
            e(format!("line {line}: unclosed tag"));
            break;
        };
        let tag = &page[i + 1..i + close];
        line += tag.matches('\n').count();
        i += close + 1;
        if let Some(n) = tag.strip_prefix('/') {
            let n = n.trim().to_ascii_lowercase();
            match stack.pop() {
                Some(open) if open == n => {}
                Some(open) => {
                    e(format!("line {line}: </{n}> closes <{open}>"));
                    stack.push(open);
                    if let Some(pos) = stack.iter().rposition(|t| *t == n) {
                        stack.truncate(pos);
                    }
                }
                None => e(format!("line {line}: stray </{n}>")),
            }
            continue;
        }
        let tname: String = tag.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        if tname.is_empty() {
            e(format!("line {line}: bad tag <{}", &tag[..tag.len().min(20)]));
            continue;
        }
        // Attributes: quoted values, no duplicates.
        let attrs = &tag[tname.len()..];
        let mut seen_attr: BTreeSet<String> = BTreeSet::new();
        let ab = attrs.as_bytes();
        let mut j = 0;
        while j < ab.len() {
            if ab[j].is_ascii_alphabetic() {
                let st = j;
                while j < ab.len() && (ab[j].is_ascii_alphanumeric() || ab[j] == b'-' || ab[j] == b':') {
                    j += 1;
                }
                let an = attrs[st..j].to_ascii_lowercase();
                if !seen_attr.insert(an.clone()) {
                    e(format!("line {line}: <{tname}> repeats {an}"));
                }
                if j < ab.len() && ab[j] == b'=' {
                    j += 1;
                    if j < ab.len() && ab[j] == b'"' {
                        let vend = attrs[j + 1..].find('"').map(|x| j + 1 + x).unwrap_or(ab.len());
                        if an == "id" {
                            let v = attrs[j + 1..vend].to_owned();
                            if !ids.insert(v.clone()) {
                                e(format!("line {line}: duplicate id {v}"));
                            }
                        }
                        j = vend + 1;
                    } else {
                        e(format!("line {line}: unquoted {an} on <{tname}>"));
                    }
                }
            } else {
                j += 1;
            }
        }
        // Content model checks against the open parent.
        let parent = stack.last().map(String::as_str).unwrap_or("");
        if BLOCK.contains(&tname.as_str()) && stack.iter().any(|t| PHRASING_ONLY.contains(&t.as_str())) && tname != "pre" {
            e(format!("line {line}: <{tname}> inside <{}>", stack.iter().rev().find(|t| PHRASING_ONLY.contains(&t.as_str())).unwrap()));
        }
        if tname == "li" && !matches!(parent, "ul" | "ol") {
            e(format!("line {line}: <li> in <{parent}>"));
        }
        if tname == "tr" && !matches!(parent, "thead" | "tbody" | "tfoot" | "table") {
            e(format!("line {line}: <tr> in <{parent}>"));
        }
        if matches!(tname.as_str(), "td" | "th") && parent != "tr" {
            e(format!("line {line}: <{tname}> in <{parent}>"));
        }
        if tname == "summary" && parent != "details" {
            e(format!("line {line}: <summary> in <{parent}>"));
        }
        if tname == "a" && stack.iter().any(|t| t == "a" || t == "button") {
            e(format!("line {line}: interactive content inside <a>/<button>"));
        }
        if tname == "main" && stack.iter().any(|t| t == "main") {
            e(format!("line {line}: nested <main>"));
        }
        if !VOID.contains(&tname.as_str()) && !tag.ends_with('/') {
            stack.push(tname);
        }
    }
    if !stack.is_empty() {
        e(format!("unclosed at end: {}", stack.join(" > ")));
    }
    if page.matches("<main").count() != 1 {
        e("needs exactly one <main>".into());
    }
    if page.matches("<h1").count() != 1 {
        e("needs exactly one <h1>".into());
    }
    errs
}

// ---------------------------------------------------------------------------------------------
// Local preview server
// ---------------------------------------------------------------------------------------------

fn serve(port: u16) {
    let root = PathBuf::from("web");
    if !root.join("dev/index.html").exists() {
        die("run this from the repository root");
    }
    let canonical_root = fs::canonicalize(&root)
        .unwrap_or_else(|e| die(&format!("canonicalize {}: {e}", root.display())));
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|e| die(&format!("bind: {e}")));
    println!("Serving web/ at http://127.0.0.1:{port}/dev/ (Ctrl+C to stop)");
    for stream in listener.incoming().flatten() {
        let mut stream = stream;
        let mut buf = [0u8; 8192];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]);
        let target = req.split_whitespace().nth(1).unwrap_or("/");
        let path = target.split(['?', '#']).next().unwrap_or("/");
        let decoded = path.replace("%20", " ");
        if decoded.contains('\\') || decoded.contains(':') || decoded.contains('\0') {
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            continue;
        }
        let mut parts: Vec<&str> = Vec::new();
        let mut bad = false;
        for seg in decoded.split('/') {
            if seg.is_empty() || seg == "." {
                continue;
            }
            if seg == ".." {
                bad = true;
                break;
            }
            parts.push(seg);
        }
        if bad {
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            continue;
        }
        let mut file = canonical_root.clone();
        for seg in &parts {
            file.push(seg);
        }
        if file.is_dir() {
            if !path.ends_with('/') {
                if fs::canonicalize(&file).is_ok_and(|c| c.starts_with(&canonical_root)) {
                    let loc = format!("/{}/", parts.join("/"));
                    let _ = write!(stream, "HTTP/1.1 301 Moved Permanently\r\nLocation: {loc}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                } else {
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot found");
                }
                continue;
            }
            file = file.join("index.html");
        }
        let resolved = fs::canonicalize(&file).ok().filter(|c| c.starts_with(&canonical_root));
        let (status, body, ctype) = match resolved.and_then(|c| fs::read(&c).ok().map(|b| (c, b))) {
            Some((c, b)) => {
                let ext = c.extension().and_then(|e| e.to_str()).unwrap_or("");
                let ct = match ext {
                    "html" => "text/html; charset=utf-8",
                    "css" => "text/css; charset=utf-8",
                    "js" => "text/javascript; charset=utf-8",
                    "json" => "application/json",
                    "svg" => "image/svg+xml",
                    "woff2" => "font/woff2",
                    "png" => "image/png",
                    "jpg" | "jpeg" => "image/jpeg",
                    "webp" => "image/webp",
                    _ => "application/octet-stream",
                };
                ("200 OK", b, ct)
            }
            None => ("404 Not Found", b"Not found".to_vec(), "text/plain"),
        };
        let csp = "default-src 'self'; img-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
        let _ = write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nContent-Security-Policy: {csp}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(&body);
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("-C") {
        let dir = args.get(1).cloned().unwrap_or_else(|| die("missing path after -C"));
        std::env::set_current_dir(&dir)
            .unwrap_or_else(|e| die(&format!("can't chdir to {dir}: {e}")));
        args.drain(0..2);
    }
    match args.first().map(String::as_str).unwrap_or("build") {
        "build" => build(false),
        "check" => build(true),
        "serve" => serve(args.get(1).and_then(|p| p.parse().ok()).unwrap_or(8000)),
        "lint" => lint_dirs(&args[1..]),
        "dump-cli" => {
            let cli = parse_cli();
            for c in &cli.cmds {
                let f: Vec<String> = cli_flags_for(&cli, c).into_iter().map(|(f, v)| if v.is_empty() { f } else { format!("{f} <{v}>") }).collect();
                println!("{:<26} {}", c.name, f.join(" "));
            }
        }
        _ => die("usage: dev-site [build|check|serve [port]|dump-cli]"),
    }
}

// ---------------------------------------------------------------------------------------------
// Icons: Phosphor (https://phosphoricons.com), MIT licence, Copyright (c) 2023 Phosphor Icons.
// Regular weight, 256 × 256 view box.
// ---------------------------------------------------------------------------------------------

const ICONS: &[(&str, &str)] = &[
    ("circle-half", r##"<path d="M128,24A104,104,0,1,0,232,128,104.11,104.11,0,0,0,128,24Zm0,192V40a88,88,0,0,1,0,176Z"/>"##),
    ("arrow-right", r##"<path d="M221.66,133.66l-72,72a8,8,0,0,1-11.32-11.32L196.69,136H40a8,8,0,0,1,0-16H196.69L138.34,61.66a8,8,0,0,1,11.32-11.32l72,72A8,8,0,0,1,221.66,133.66Z"/>"##),
    ("arrows-clockwise", r##"<path d="M224,48V96a8,8,0,0,1-8,8H168a8,8,0,0,1,0-16h28.69L182.06,73.37a79.56,79.56,0,0,0-56.13-23.43h-.45A79.52,79.52,0,0,0,69.59,72.71,8,8,0,0,1,58.41,61.27a96,96,0,0,1,135,.79L208,76.69V48a8,8,0,0,1,16,0ZM186.41,183.29a80,80,0,0,1-112.47-.66L59.31,168H88a8,8,0,0,0,0-16H40a8,8,0,0,0-8,8v48a8,8,0,0,0,16,0V179.31l14.63,14.63A95.43,95.43,0,0,0,130,222.06h.53a95.36,95.36,0,0,0,67.07-27.33,8,8,0,0,0-11.18-11.44Z"/>"##),
    ("book-open-text", r##"<path d="M232,48H160a40,40,0,0,0-32,16A40,40,0,0,0,96,48H24a8,8,0,0,0-8,8V200a8,8,0,0,0,8,8H96a24,24,0,0,1,24,24,8,8,0,0,0,16,0,24,24,0,0,1,24-24h72a8,8,0,0,0,8-8V56A8,8,0,0,0,232,48ZM96,192H32V64H96a24,24,0,0,1,24,24V200A39.81,39.81,0,0,0,96,192Zm128,0H160a39.81,39.81,0,0,0-24,8V88a24,24,0,0,1,24-24h64ZM160,88h40a8,8,0,0,1,0,16H160a8,8,0,0,1,0-16Zm48,40a8,8,0,0,1-8,8H160a8,8,0,0,1,0-16h40A8,8,0,0,1,208,128Zm0,32a8,8,0,0,1-8,8H160a8,8,0,0,1,0-16h40A8,8,0,0,1,208,160Z"/>"##),
    ("check", r##"<path d="M229.66,77.66l-128,128a8,8,0,0,1-11.32,0l-56-56a8,8,0,0,1,11.32-11.32L96,188.69,218.34,66.34a8,8,0,0,1,11.32,11.32Z"/>"##),
    ("code", r##"<path d="M69.12,94.15,28.5,128l40.62,33.85a8,8,0,1,1-10.24,12.29l-48-40a8,8,0,0,1,0-12.29l48-40a8,8,0,0,1,10.24,12.3Zm176,27.7-48-40a8,8,0,1,0-10.24,12.3L227.5,128l-40.62,33.85a8,8,0,1,0,10.24,12.29l48-40a8,8,0,0,0,0-12.29ZM162.73,32.48a8,8,0,0,0-10.25,4.79l-64,176a8,8,0,0,0,4.79,10.26A8.14,8.14,0,0,0,96,224a8,8,0,0,0,7.52-5.27l64-176A8,8,0,0,0,162.73,32.48Z"/>"##),
    ("copy", r##"<path d="M216,32H88a8,8,0,0,0-8,8V80H40a8,8,0,0,0-8,8V216a8,8,0,0,0,8,8H168a8,8,0,0,0,8-8V176h40a8,8,0,0,0,8-8V40A8,8,0,0,0,216,32ZM160,208H48V96H160Zm48-48H176V88a8,8,0,0,0-8-8H96V48H208Z"/>"##),
    ("cube", r##"<path d="M223.68,66.15,135.68,18h0a15.88,15.88,0,0,0-15.36,0l-88,48.17a16,16,0,0,0-8.32,14v95.64a16,16,0,0,0,8.32,14l88,48.17a15.88,15.88,0,0,0,15.36,0l88-48.17a16,16,0,0,0,8.32-14V80.18A16,16,0,0,0,223.68,66.15ZM128,32h0l80.34,44L128,120,47.66,76ZM40,90l80,43.78v85.79L40,175.82Zm96,129.57V133.82L216,90v85.78Z"/>"##),
    ("download-simple", r##"<path d="M224,144v64a8,8,0,0,1-8,8H40a8,8,0,0,1-8-8V144a8,8,0,0,1,16,0v56H208V144a8,8,0,0,1,16,0Zm-101.66,5.66a8,8,0,0,0,11.32,0l40-40a8,8,0,0,0-11.32-11.32L136,124.69V32a8,8,0,0,0-16,0v92.69L93.66,98.34a8,8,0,0,0-11.32,11.32Z"/>"##),
    ("flask", r##"<path d="M221.69,199.77,160,96.92V40h8a8,8,0,0,0,0-16H88a8,8,0,0,0,0,16h8V96.92L34.31,199.77A16,16,0,0,0,48,224H208a16,16,0,0,0,13.72-24.23ZM110.86,103.25A7.93,7.93,0,0,0,112,99.14V40h32V99.14a7.93,7.93,0,0,0,1.14,4.11L183.36,167c-12,2.37-29.07,1.37-51.75-10.11-15.91-8.05-31.05-12.32-45.22-12.81ZM48,208l28.54-47.58c14.25-1.74,30.31,1.85,47.82,10.72,19,9.61,35,12.88,48,12.88a69.89,69.89,0,0,0,19.55-2.7L208,208Z"/>"##),
    ("github-logo", r##"<path d="M208.31,75.68A59.78,59.78,0,0,0,202.93,28,8,8,0,0,0,196,24a59.75,59.75,0,0,0-48,24H124A59.75,59.75,0,0,0,76,24a8,8,0,0,0-6.93,4,59.78,59.78,0,0,0-5.38,47.68A58.14,58.14,0,0,0,56,104v8a56.06,56.06,0,0,0,48.44,55.47A39.8,39.8,0,0,0,96,192v8H72a24,24,0,0,1-24-24A40,40,0,0,0,8,136a8,8,0,0,0,0,16,24,24,0,0,1,24,24,40,40,0,0,0,40,40H96v16a8,8,0,0,0,16,0V192a24,24,0,0,1,48,0v40a8,8,0,0,0,16,0V192a39.8,39.8,0,0,0-8.44-24.53A56.06,56.06,0,0,0,216,112v-8A58.14,58.14,0,0,0,208.31,75.68ZM200,112a40,40,0,0,1-40,40H112a40,40,0,0,1-40-40v-8a41.74,41.74,0,0,1,6.9-22.48A8,8,0,0,0,80,73.83a43.81,43.81,0,0,1,.79-33.58,43.88,43.88,0,0,1,32.32,20.06A8,8,0,0,0,119.82,64h32.35a8,8,0,0,0,6.74-3.69,43.87,43.87,0,0,1,32.32-20.06A43.81,43.81,0,0,1,192,73.83a8.09,8.09,0,0,0,1,7.65A41.72,41.72,0,0,1,200,104Z"/>"##),
    ("hard-drives", r##"<path d="M208,136H48a16,16,0,0,0-16,16v48a16,16,0,0,0,16,16H208a16,16,0,0,0,16-16V152A16,16,0,0,0,208,136Zm0,64H48V152H208v48Zm0-160H48A16,16,0,0,0,32,56v48a16,16,0,0,0,16,16H208a16,16,0,0,0,16-16V56A16,16,0,0,0,208,40Zm0,64H48V56H208v48ZM192,80a12,12,0,1,1-12-12A12,12,0,0,1,192,80Zm0,96a12,12,0,1,1-12-12A12,12,0,0,1,192,176Z"/>"##),
    ("info", r##"<path d="M128,24A104,104,0,1,0,232,128,104.11,104.11,0,0,0,128,24Zm0,192a88,88,0,1,1,88-88A88.1,88.1,0,0,1,128,216Zm16-40a8,8,0,0,1-8,8,16,16,0,0,1-16-16V128a8,8,0,0,1,0-16,16,16,0,0,1,16,16v40A8,8,0,0,1,144,176ZM112,84a12,12,0,1,1,12,12A12,12,0,0,1,112,84Z"/>"##),
    ("list", r##"<path d="M224,128a8,8,0,0,1-8,8H40a8,8,0,0,1,0-16H216A8,8,0,0,1,224,128ZM40,72H216a8,8,0,0,0,0-16H40a8,8,0,0,0,0,16ZM216,184H40a8,8,0,0,0,0,16H216a8,8,0,0,0,0-16Z"/>"##),
    ("magnifying-glass", r##"<path d="M229.66,218.34l-50.07-50.06a88.11,88.11,0,1,0-11.31,11.31l50.06,50.07a8,8,0,0,0,11.32-11.32ZM40,112a72,72,0,1,1,72,72A72.08,72.08,0,0,1,40,112Z"/>"##),
    ("plugs-connected", r##"<path d="M237.66,18.34a8,8,0,0,0-11.32,0l-52.4,52.41-5.37-5.38a32.05,32.05,0,0,0-45.26,0L100,88.69l-6.34-6.35A8,8,0,0,0,82.34,93.66L88.69,100,65.37,123.31a32,32,0,0,0,0,45.26l5.38,5.37-52.41,52.4a8,8,0,0,0,11.32,11.32l52.4-52.41,5.37,5.38a32,32,0,0,0,45.26,0L156,167.31l6.34,6.35a8,8,0,0,0,11.32-11.32L167.31,156l23.32-23.31a32,32,0,0,0,0-45.26l-5.38-5.37,52.41-52.4A8,8,0,0,0,237.66,18.34Zm-116.29,161a16,16,0,0,1-22.62,0L76.69,157.25a16,16,0,0,1,0-22.62L100,111.31,144.69,156Zm57.94-57.94L156,144.69,111.31,100l23.32-23.31a16,16,0,0,1,22.62,0l22.06,22A16,16,0,0,1,179.31,121.37ZM88.57,35A8,8,0,0,1,103.43,29l8,20A8,8,0,0,1,96.57,55ZM24.57,93A8,8,0,0,1,35,88.57l20,8A8,8,0,0,1,49,111.43l-20-8A8,8,0,0,1,24.57,93ZM231.43,163a8,8,0,0,1-10.4,4.46l-20-8A8,8,0,1,1,207,144.57l20,8A8,8,0,0,1,231.43,163Zm-64,58.06A8,8,0,0,1,152.57,227l-8-20A8,8,0,0,1,159.43,201Z"/>"##),
    ("qr-code", r##"<path d="M104,40H56A16,16,0,0,0,40,56v48a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V56A16,16,0,0,0,104,40Zm0,64H56V56h48v48Zm0,32H56a16,16,0,0,0-16,16v48a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V152A16,16,0,0,0,104,136Zm0,64H56V152h48v48ZM200,40H152a16,16,0,0,0-16,16v48a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V56A16,16,0,0,0,200,40Zm0,64H152V56h48v48Zm-64,72V144a8,8,0,0,1,16,0v32a8,8,0,0,1-16,0Zm80-16a8,8,0,0,1-8,8H184v40a8,8,0,0,1-8,8H144a8,8,0,0,1,0-16h24V144a8,8,0,0,1,16,0v8h24A8,8,0,0,1,216,160Zm0,32v16a8,8,0,0,1-16,0V192a8,8,0,0,1,16,0Z"/>"##),
    ("receipt", r##"<path d="M72,104a8,8,0,0,1,8-8h96a8,8,0,0,1,0,16H80A8,8,0,0,1,72,104Zm8,40h96a8,8,0,0,0,0-16H80a8,8,0,0,0,0,16ZM232,56V208a8,8,0,0,1-11.58,7.15L192,200.94l-28.42,14.21a8,8,0,0,1-7.16,0L128,200.94,99.58,215.15a8,8,0,0,1-7.16,0L64,200.94,35.58,215.15A8,8,0,0,1,24,208V56A16,16,0,0,1,40,40H216A16,16,0,0,1,232,56Zm-16,0H40V195.06l20.42-10.22a8,8,0,0,1,7.16,0L96,199.06l28.42-14.22a8,8,0,0,1,7.16,0L160,199.06l28.42-14.22a8,8,0,0,1,7.16,0L216,195.06Z"/>"##),
    ("rocket-launch", r##"<path d="M223.85,47.12a16,16,0,0,0-15-15c-12.58-.75-44.73.4-71.41,27.07L132.69,64H74.36A15.91,15.91,0,0,0,63,68.68L28.7,103a16,16,0,0,0,9.07,27.16l38.47,5.37,44.21,44.21,5.37,38.49a15.94,15.94,0,0,0,10.78,12.92,16.11,16.11,0,0,0,5.1.83A15.91,15.91,0,0,0,153,227.3L187.32,193A15.91,15.91,0,0,0,192,181.64V123.31l4.77-4.77C223.45,91.86,224.6,59.71,223.85,47.12ZM74.36,80h42.33L77.16,119.52,40,114.34Zm74.41-9.45a76.65,76.65,0,0,1,59.11-22.47,76.46,76.46,0,0,1-22.42,59.16L128,164.68,91.32,128ZM176,181.64,141.67,216l-5.19-37.17L176,139.31Zm-74.16,9.5C97.34,201,82.29,224,40,224a8,8,0,0,1-8-8c0-42.29,23-57.34,32.86-61.85a8,8,0,0,1,6.64,14.56c-6.43,2.93-20.62,12.36-23.12,38.91,26.55-2.5,36-16.69,38.91-23.12a8,8,0,1,1,14.56,6.64Z"/>"##),
    ("shield-check", r##"<path d="M208,40H48A16,16,0,0,0,32,56v56c0,52.72,25.52,84.67,46.93,102.19,23.06,18.86,46,25.26,47,25.53a8,8,0,0,0,4.2,0c1-.27,23.91-6.67,47-25.53C198.48,196.67,224,164.72,224,112V56A16,16,0,0,0,208,40Zm0,72c0,37.07-13.66,67.16-40.6,89.42A129.3,129.3,0,0,1,128,223.62a128.25,128.25,0,0,1-38.92-21.81C61.82,179.51,48,149.3,48,112l0-56,160,0ZM82.34,141.66a8,8,0,0,1,11.32-11.32L112,148.69l50.34-50.35a8,8,0,0,1,11.32,11.32l-56,56a8,8,0,0,1-11.32,0Z"/>"##),
    ("storefront", r##"<path d="M232,96a7.89,7.89,0,0,0-.3-2.2L217.35,43.6A16.07,16.07,0,0,0,202,32H54A16.07,16.07,0,0,0,38.65,43.6L24.31,93.8A7.89,7.89,0,0,0,24,96h0v16a40,40,0,0,0,16,32v72a8,8,0,0,0,8,8H208a8,8,0,0,0,8-8V144a40,40,0,0,0,16-32V96ZM54,48H202l11.42,40H42.61Zm50,56h48v8a24,24,0,0,1-48,0Zm-16,0v8a24,24,0,0,1-35.12,21.26,7.88,7.88,0,0,0-1.82-1.06A24,24,0,0,1,40,112v-8ZM200,208H56V151.2a40.57,40.57,0,0,0,8,.8,40,40,0,0,0,32-16,40,40,0,0,0,64,0,40,40,0,0,0,32,16,40.57,40.57,0,0,0,8-.8Zm4.93-75.8a8.08,8.08,0,0,0-1.8,1.05A24,24,0,0,1,168,112v-8h48v8A24,24,0,0,1,204.93,132.2Z"/>"##),
    ("terminal-window", r##"<path d="M128,128a8,8,0,0,1-3,6.25l-40,32a8,8,0,1,1-10-12.5L107.19,128,75,102.25a8,8,0,1,1,10-12.5l40,32A8,8,0,0,1,128,128Zm48,24H136a8,8,0,0,0,0,16h40a8,8,0,0,0,0-16Zm56-96V200a16,16,0,0,1-16,16H40a16,16,0,0,1-16-16V56A16,16,0,0,1,40,40H216A16,16,0,0,1,232,56ZM216,200V56H40V200H216Z"/>"##),
    ("warning", r##"<path d="M236.8,188.09,149.35,36.22h0a24.76,24.76,0,0,0-42.7,0L19.2,188.09a23.51,23.51,0,0,0,0,23.72A24.35,24.35,0,0,0,40.55,224h174.9a24.35,24.35,0,0,0,21.33-12.19A23.51,23.51,0,0,0,236.8,188.09ZM222.93,203.8a8.5,8.5,0,0,1-7.48,4.2H40.55a8.5,8.5,0,0,1-7.48-4.2,7.59,7.59,0,0,1,0-7.72L120.52,44.21a8.75,8.75,0,0,1,15,0l87.45,151.87A7.59,7.59,0,0,1,222.93,203.8ZM120,144V104a8,8,0,0,1,16,0v40a8,8,0,0,1-16,0Zm20,36a12,12,0,1,1-12-12A12,12,0,0,1,140,180Z"/>"##),
    ("webhooks-logo", r##"<path d="M178.16,176H111.32A48,48,0,1,1,25.6,139.19a8,8,0,0,1,12.8,9.61A31.69,31.69,0,0,0,32,168a32,32,0,0,0,64,0,8,8,0,0,1,8-8h74.16a16,16,0,1,1,0,16ZM64,184a16,16,0,0,0,14.08-23.61l35.77-58.14a8,8,0,0,0-2.62-11,32,32,0,1,1,46.1-40.06A8,8,0,1,0,172,44.79a48,48,0,1,0-75.62,55.33L64.44,152c-.15,0-.29,0-.44,0a16,16,0,0,0,0,32Zm128-64a48.18,48.18,0,0,0-18,3.49L142.08,71.6A16,16,0,1,0,128,80l.44,0,35.78,58.15a8,8,0,0,0,11,2.61A32,32,0,1,1,192,200a8,8,0,0,0,0,16,48,48,0,0,0,0-96Z"/>"##),
    ("at", r##"<path d="M128,24a104,104,0,0,0,0,208c21.51,0,44.1-6.48,60.43-17.33a8,8,0,0,0-8.86-13.33C166,210.38,146.21,216,128,216a88,88,0,1,1,88-88c0,26.45-10.88,32-20,32s-20-5.55-20-32V88a8,8,0,0,0-16,0v4.26a48,48,0,1,0,5.93,65.1c6,12,16.35,18.64,30.07,18.64,22.54,0,36-17.94,36-48A104.11,104.11,0,0,0,128,24Zm0,136a32,32,0,1,1,32-32A32,32,0,0,1,128,160Z"/>"##),
    ("broadcast", r##"<path d="M128,88a40,40,0,1,0,40,40A40,40,0,0,0,128,88Zm0,64a24,24,0,1,1,24-24A24,24,0,0,1,128,152Zm73.71,7.14a80,80,0,0,1-14.08,22.2,8,8,0,0,1-11.92-10.67,63.95,63.95,0,0,0,0-85.33,8,8,0,1,1,11.92-10.67,80.08,80.08,0,0,1,14.08,84.47ZM69,103.09a64,64,0,0,0,11.26,67.58,8,8,0,0,1-11.92,10.67,79.93,79.93,0,0,1,0-106.67A8,8,0,1,1,80.29,85.34,63.77,63.77,0,0,0,69,103.09ZM248,128a119.58,119.58,0,0,1-34.29,84,8,8,0,1,1-11.42-11.2,103.9,103.9,0,0,0,0-145.56A8,8,0,1,1,213.71,44,119.58,119.58,0,0,1,248,128ZM53.71,200.78A8,8,0,1,1,42.29,212a119.87,119.87,0,0,1,0-168,8,8,0,1,1,11.42,11.2,103.9,103.9,0,0,0,0,145.56Z"/>"##),
    ("bug", r##"<path d="M144,92a12,12,0,1,1,12,12A12,12,0,0,1,144,92ZM100,80a12,12,0,1,0,12,12A12,12,0,0,0,100,80Zm116,64A87.76,87.76,0,0,1,213,167l22.24,9.72A8,8,0,0,1,232,192a7.89,7.89,0,0,1-3.2-.67L207.38,182a88,88,0,0,1-158.76,0L27.2,191.33A7.89,7.89,0,0,1,24,192a8,8,0,0,1-3.2-15.33L43,167A87.76,87.76,0,0,1,40,144v-8H16a8,8,0,0,1,0-16H40v-8a87.76,87.76,0,0,1,3-23L20.8,79.33a8,8,0,1,1,6.4-14.66L48.62,74a88,88,0,0,1,158.76,0l21.42-9.36a8,8,0,0,1,6.4,14.66L213,89.05a87.76,87.76,0,0,1,3,23v8h24a8,8,0,0,1,0,16H216ZM56,120H200v-8a72,72,0,0,0-144,0Zm64,95.54V136H56v8A72.08,72.08,0,0,0,120,215.54ZM200,144v-8H136v79.54A72.08,72.08,0,0,0,200,144Z"/>"##),
    ("clock", r##"<path d="M128,24A104,104,0,1,0,232,128,104.11,104.11,0,0,0,128,24Zm0,192a88,88,0,1,1,88-88A88.1,88.1,0,0,1,128,216Zm64-88a8,8,0,0,1-8,8H128a8,8,0,0,1-8-8V72a8,8,0,0,1,16,0v48h48A8,8,0,0,1,192,128Z"/>"##),
    ("eye-slash", r##"<path d="M53.92,34.62A8,8,0,1,0,42.08,45.38L61.32,66.55C25,88.84,9.38,123.2,8.69,124.76a8,8,0,0,0,0,6.5c.35.79,8.82,19.57,27.65,38.4C61.43,194.74,93.12,208,128,208a127.11,127.11,0,0,0,52.07-10.83l22,24.21a8,8,0,1,0,11.84-10.76Zm47.33,75.84,41.67,45.85a32,32,0,0,1-41.67-45.85ZM128,192c-30.78,0-57.67-11.19-79.93-33.25A133.16,133.16,0,0,1,25,128c4.69-8.79,19.66-33.39,47.35-49.38l18,19.75a48,48,0,0,0,63.66,70l14.73,16.2A112,112,0,0,1,128,192Zm6-95.43a8,8,0,0,1,3-15.72,48.16,48.16,0,0,1,38.77,42.64,8,8,0,0,1-7.22,8.71,6.39,6.39,0,0,1-.75,0,8,8,0,0,1-8-7.26A32.09,32.09,0,0,0,134,96.57Zm113.28,34.69c-.42.94-10.55,23.37-33.36,43.8a8,8,0,1,1-10.67-11.92A132.77,132.77,0,0,0,231.05,128a133.15,133.15,0,0,0-23.12-30.77C185.67,75.19,158.78,64,128,64a118.37,118.37,0,0,0-19.36,1.57A8,8,0,1,1,106,49.79,134,134,0,0,1,128,48c34.88,0,66.57,13.26,91.66,38.35,18.83,18.83,27.3,37.62,27.65,38.41A8,8,0,0,1,247.31,131.26Z"/>"##),
    ("fingerprint", r##"<path d="M72,128a134.63,134.63,0,0,1-14.16,60.47,8,8,0,1,1-14.32-7.12A118.8,118.8,0,0,0,56,128,71.73,71.73,0,0,1,83,71.8,8,8,0,1,1,93,84.29,55.76,55.76,0,0,0,72,128Zm56-8a8,8,0,0,0-8,8,184.12,184.12,0,0,1-23,89.1,8,8,0,0,0,14,7.76A200.19,200.19,0,0,0,136,128,8,8,0,0,0,128,120Zm0-32a40,40,0,0,0-40,40,8,8,0,0,0,16,0,24,24,0,0,1,48,0,214.09,214.09,0,0,1-20.51,92A8,8,0,1,0,146,226.83,230,230,0,0,0,168,128,40,40,0,0,0,128,88Zm0-64A104.11,104.11,0,0,0,24,128a87.76,87.76,0,0,1-5,29.33,8,8,0,0,0,15.09,5.33A103.9,103.9,0,0,0,40,128a88,88,0,0,1,176,0,282.24,282.24,0,0,1-5.29,54.45,8,8,0,0,0,6.3,9.4,8.22,8.22,0,0,0,1.55.15,8,8,0,0,0,7.84-6.45A298.37,298.37,0,0,0,232,128,104.12,104.12,0,0,0,128,24ZM94.4,152.17A8,8,0,0,0,85,158.42a151,151,0,0,1-17.21,45.44,8,8,0,0,0,13.86,8,166.67,166.67,0,0,0,19-50.25A8,8,0,0,0,94.4,152.17ZM128,56a72.85,72.85,0,0,0-9,.56,8,8,0,0,0,2,15.87A56.08,56.08,0,0,1,184,128a252.12,252.12,0,0,1-1.92,31A8,8,0,0,0,189,168a8.39,8.39,0,0,0,1,.06,8,8,0,0,0,7.92-7,266.48,266.48,0,0,0,2-33A72.08,72.08,0,0,0,128,56Zm57.93,128.25a8,8,0,0,0-9.75,5.75c-1.46,5.69-3.15,11.4-5,17a8,8,0,0,0,5,10.13,7.88,7.88,0,0,0,2.55.42,8,8,0,0,0,7.58-5.46c2-5.92,3.79-12,5.35-18.05A8,8,0,0,0,185.94,184.26Z"/>"##),
    ("handshake", r##"<path d="M254.3,107.91,228.78,56.85a16,16,0,0,0-21.47-7.15L182.44,62.13,130.05,48.27a8.14,8.14,0,0,0-4.1,0L73.56,62.13,48.69,49.7a16,16,0,0,0-21.47,7.15L1.7,107.9a16,16,0,0,0,7.15,21.47l27,13.51,55.49,39.63a8.06,8.06,0,0,0,2.71,1.25l64,16a8,8,0,0,0,7.6-2.1l55.07-55.08,26.42-13.21a16,16,0,0,0,7.15-21.46Zm-54.89,33.37L165,113.72a8,8,0,0,0-10.68.61C136.51,132.27,116.66,130,104,122L147.24,80h31.81l27.21,54.41ZM41.53,64,62,74.22,36.43,125.27,16,115.06Zm116,119.13L99.42,168.61l-49.2-35.14,28-56L128,64.28l9.8,2.59-45,43.68-.08.09a16,16,0,0,0,2.72,24.81c20.56,13.13,45.37,11,64.91-5L188,152.66Zm62-57.87-25.52-51L214.47,64,240,115.06Zm-87.75,92.67a8,8,0,0,1-7.75,6.06,8.13,8.13,0,0,1-1.95-.24L80.41,213.33a7.89,7.89,0,0,1-2.71-1.25L51.35,193.26a8,8,0,0,1,9.3-13l25.11,17.94L126,208.24A8,8,0,0,1,131.82,217.94Z"/>"##),
    ("key", r##"<path d="M216.57,39.43A80,80,0,0,0,83.91,120.78L28.69,176A15.86,15.86,0,0,0,24,187.31V216a16,16,0,0,0,16,16H72a8,8,0,0,0,8-8V208H96a8,8,0,0,0,8-8V184h16a8,8,0,0,0,5.66-2.34l9.56-9.57A79.73,79.73,0,0,0,160,176h.1A80,80,0,0,0,216.57,39.43ZM224,98.1c-1.09,34.09-29.75,61.86-63.89,61.9H160a63.7,63.7,0,0,1-23.65-4.51,8,8,0,0,0-8.84,1.68L116.69,168H96a8,8,0,0,0-8,8v16H72a8,8,0,0,0-8,8v16H40V187.31l58.83-58.82a8,8,0,0,0,1.68-8.84A63.72,63.72,0,0,1,96,95.92c0-34.14,27.81-62.8,61.9-63.89A64,64,0,0,1,224,98.1ZM192,76a12,12,0,1,1-12-12A12,12,0,0,1,192,76Z"/>"##),
    ("lock-key", r##"<path d="M128,112a28,28,0,0,0-8,54.83V184a8,8,0,0,0,16,0V166.83A28,28,0,0,0,128,112Zm0,40a12,12,0,1,1,12-12A12,12,0,0,1,128,152Zm80-72H176V56a48,48,0,0,0-96,0V80H48A16,16,0,0,0,32,96V208a16,16,0,0,0,16,16H208a16,16,0,0,0,16-16V96A16,16,0,0,0,208,80ZM96,56a32,32,0,0,1,64,0V80H96ZM208,208H48V96H208V208Z"/>"##),
    ("path", r##"<path d="M200,168a32.06,32.06,0,0,0-31,24H72a32,32,0,0,1,0-64h96a40,40,0,0,0,0-80H72a8,8,0,0,0,0,16h96a24,24,0,0,1,0,48H72a48,48,0,0,0,0,96h97a32,32,0,1,0,31-40Zm0,48a16,16,0,1,1,16-16A16,16,0,0,1,200,216Z"/>"##),
    ("seal-check", r##"<path d="M225.86,102.82c-3.77-3.94-7.67-8-9.14-11.57-1.36-3.27-1.44-8.69-1.52-13.94-.15-9.76-.31-20.82-8-28.51s-18.75-7.85-28.51-8c-5.25-.08-10.67-.16-13.94-1.52-3.56-1.47-7.63-5.37-11.57-9.14C146.28,23.51,138.44,16,128,16s-18.27,7.51-25.18,14.14c-3.94,3.77-8,7.67-11.57,9.14C88,40.64,82.56,40.72,77.31,40.8c-9.76.15-20.82.31-28.51,8S41,67.55,40.8,77.31c-.08,5.25-.16,10.67-1.52,13.94-1.47,3.56-5.37,7.63-9.14,11.57C23.51,109.72,16,117.56,16,128s7.51,18.27,14.14,25.18c3.77,3.94,7.67,8,9.14,11.57,1.36,3.27,1.44,8.69,1.52,13.94.15,9.76.31,20.82,8,28.51s18.75,7.85,28.51,8c5.25.08,10.67.16,13.94,1.52,3.56,1.47,7.63,5.37,11.57,9.14C109.72,232.49,117.56,240,128,240s18.27-7.51,25.18-14.14c3.94-3.77,8-7.67,11.57-9.14,3.27-1.36,8.69-1.44,13.94-1.52,9.76-.15,20.82-.31,28.51-8s7.85-18.75,8-28.51c.08-5.25.16-10.67,1.52-13.94,1.47-3.56,5.37-7.63,9.14-11.57C232.49,146.28,240,138.44,240,128S232.49,109.73,225.86,102.82Zm-11.55,39.29c-4.79,5-9.75,10.17-12.38,16.52-2.52,6.1-2.63,13.07-2.73,19.82-.1,7-.21,14.33-3.32,17.43s-10.39,3.22-17.43,3.32c-6.75.1-13.72.21-19.82,2.73-6.35,2.63-11.52,7.59-16.52,12.38S132,224,128,224s-9.15-4.92-14.11-9.69-10.17-9.75-16.52-12.38c-6.1-2.52-13.07-2.63-19.82-2.73-7-.1-14.33-.21-17.43-3.32s-3.22-10.39-3.32-17.43c-.1-6.75-.21-13.72-2.73-19.82-2.63-6.35-7.59-11.52-12.38-16.52S32,132,32,128s4.92-9.15,9.69-14.11,9.75-10.17,12.38-16.52c2.52-6.1,2.63-13.07,2.73-19.82.1-7,.21-14.33,3.32-17.43S70.51,56.9,77.55,56.8c6.75-.1,13.72-.21,19.82-2.73,6.35-2.63,11.52-7.59,16.52-12.38S124,32,128,32s9.15,4.92,14.11,9.69,10.17,9.75,16.52,12.38c6.1,2.52,13.07,2.63,19.82,2.73,7,.1,14.33.21,17.43,3.32s3.22,10.39,3.32,17.43c.1,6.75.21,13.72,2.73,19.82,2.63,6.35,7.59,11.52,12.38,16.52S224,124,224,128,219.08,137.15,214.31,142.11ZM173.66,98.34a8,8,0,0,1,0,11.32l-56,56a8,8,0,0,1-11.32,0l-24-24a8,8,0,0,1,11.32-11.32L112,148.69l50.34-50.35A8,8,0,0,1,173.66,98.34Z"/>"##),
    ("tree-structure", r##"<path d="M160,112h48a16,16,0,0,0,16-16V48a16,16,0,0,0-16-16H160a16,16,0,0,0-16,16V64H128a24,24,0,0,0-24,24v32H72v-8A16,16,0,0,0,56,96H24A16,16,0,0,0,8,112v32a16,16,0,0,0,16,16H56a16,16,0,0,0,16-16v-8h32v32a24,24,0,0,0,24,24h16v16a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V160a16,16,0,0,0-16-16H160a16,16,0,0,0-16,16v16H128a8,8,0,0,1-8-8V88a8,8,0,0,1,8-8h16V96A16,16,0,0,0,160,112ZM56,144H24V112H56v32Zm104,16h48v48H160Zm0-112h48V96H160Z"/>"##),
    ("vault", r##"<path d="M216,40H40A16,16,0,0,0,24,56V192a16,16,0,0,0,16,16H56v16a8,8,0,0,0,16,0V208H184v16a8,8,0,0,0,16,0V208h16a16,16,0,0,0,16-16V56A16,16,0,0,0,216,40Zm0,152H40V56H216v64H199.32a48,48,0,1,0,0,16H216v56Zm-50.16-72a16,16,0,1,0,0,16H183a32,32,0,1,1,0-16Z"/>"##),
    ("wallet", r##"<path d="M216,64H56a8,8,0,0,1,0-16H192a8,8,0,0,0,0-16H56A24,24,0,0,0,32,56V184a24,24,0,0,0,24,24H216a16,16,0,0,0,16-16V80A16,16,0,0,0,216,64Zm0,128H56a8,8,0,0,1-8-8V78.63A23.84,23.84,0,0,0,56,80H216Zm-48-60a12,12,0,1,1,12,12A12,12,0,0,1,168,132Z"/>"##),
];
