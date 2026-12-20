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

//! Deterministic codebase architecture map compiler for `xcr-credits.dev` (`web/dev/maps/data/`).
//! One file, Rust edition 2024, standard library only, zero external crates, zero network.
//!
//! Scans `xcr-protocol`, `xcr-core`, and `xcr-console` (read-only), validates the dependency graph
//! (exact workspace crate coverage, zero missing edge references, zero cycles), and emits four
//! deterministic JSON IR files consumed by the strict-CSP interactive viewer at `web/dev/maps/`:
//!
//! ```text
//! rustc --edition 2024 -O scripts/arch-map.rs -o target/arch-map
//! target/arch-map build        # regenerate web/dev/maps/data/*.json
//! target/arch-map check        # regenerate in memory; exit 1 if any file is out of date
//! ```
//!
//! Override repository checkout locations with `XCR_PROTOCOL_DIR`, `XCR_CORE_DIR`, and
//! `XCR_CONSOLE_DIR` (defaults: `../xcr-protocol`, `../xcr-core`, `../xcr-console`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

const OUT_DIR: &str = "web/dev/maps/data";

const BOUNDARY_TAGS: &[&str] = &[
    "CONSENSUS-FROZEN",
    "P2P-WIRE-FROZEN",
    "UPGRADE-ABI-FROZEN",
    "CUSTODY-STORAGE-FROZEN",
    "INTEROP-FROZEN",
    "SAFE-LOCAL",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum RepoId {
    Protocol,
    Core,
    Console,
}

impl RepoId {
    fn as_str(self) -> &'static str {
        match self {
            RepoId::Protocol => "xcr-protocol",
            RepoId::Core => "xcr-core",
            RepoId::Console => "xcr-console",
        }
    }

    fn role(self) -> &'static str {
        match self {
            RepoId::Protocol => "Deterministic #![no_std] rules, crypto, proofs, consensus & state",
            RepoId::Core => "OS runtime, P2P, WAL, executor, node, SDK, wallets, CLI & test suites",
            RepoId::Console => "Unified 40-FPS terminal wallet, compute/node TUI & headless peer",
        }
    }

    /// Ecosystem display order (top-down dependency flow: console -> core -> protocol).
    fn ecosystem_order(self) -> u8 {
        match self {
            RepoId::Console => 0,
            RepoId::Core => 1,
            RepoId::Protocol => 2,
        }
    }
}

/// Canonical layer table for `xcr-protocol` (mirrors `xcr-contracts/tests/layers.rs`).
const PROTOCOL_LAYERS: &[(&str, u8, &str)] = &[
    ("xcr-csprng", 0, "L0 Sys"),
    ("xcr-primitives", 1, "L1 Primitives"),
    ("xcr-codec", 1, "L1 Primitives"),
    ("xcr-crypto", 2, "L2 Crypto"),
    ("xcr-bulletproofs", 3, "L3 Proofs"),
    ("xcr-stark", 3, "L3 Proofs"),
    ("xcr-stark-circuits", 3, "L3 Proofs"),
    ("xcr-contracts", 4, "L4 Contracts"),
    ("xcr-ponc", 5, "L5 Consensus"),
    ("xcr-consensus", 5, "L5 Consensus"),
    ("xcr-state", 6, "L6 Ledger"),
    ("xcr-wire-protocol", 7, "L7 Messages"),
    ("xcr-epoch-kernel", 8, "L8 Transition"),
    ("xcr-state-transition", 8, "L8 Transition"),
];

/// Architectural tiers for `xcr-core` (bottom-to-top rank 0..=5).
const CORE_LAYERS: &[(&str, u8, &str)] = &[
    ("xcr-durable-fs", 0, "OS & Hardware"),
    ("xcr-net-socket", 0, "OS & Hardware"),
    ("xcr-gpu-sys", 0, "OS & Hardware"),
    ("xcr-crypto-simd", 0, "OS & Hardware"),
    ("xcr-wal-store", 1, "Storage & Networking"),
    ("xcr-p2p", 1, "Storage & Networking"),
    ("xcr-secrets", 2, "Release & Security"),
    ("xcr-release", 2, "Release & Security"),
    ("xcr-self-update", 2, "Release & Security"),
    ("xcr-sdk", 3, "SDK & Wallets"),
    ("xcr-wallet", 3, "SDK & Wallets"),
    ("xcr-ledger-executor", 4, "Execution & Node"),
    ("xcr-node", 4, "Execution & Node"),
    ("xcr-cli", 5, "CLI & Verification"),
    ("xcr-claims", 5, "CLI & Verification"),
    ("xcr-sim", 5, "CLI & Verification"),
    ("xcr-testnet", 5, "CLI & Verification"),
    ("xcr-bench-fuzz", 5, "CLI & Verification"),
];

/// Architectural tiers for `xcr-console` (bottom-to-top rank 0..=2).
const CONSOLE_LAYERS: &[(&str, u8, &str)] = &[
    ("xcr-console-sys", 0, "Terminal & Render"),
    ("xcr-console-render", 0, "Terminal & Render"),
    ("xcr-console-node", 1, "Node & Wallet Runtime"),
    ("xcr-console-wallet", 1, "Node & Wallet Runtime"),
    ("xcr-console-ui", 2, "UI & Binary"),
    ("xcr-console", 2, "UI & Binary"),
];

#[derive(Clone, Debug)]
struct ModuleIr {
    name: String,
    rel_path: String,
    loc: usize,
    pub_items: usize,
    boundary_tags: Vec<String>,
    summary: String,
}

#[derive(Clone, Debug)]
struct CrateNode {
    id: String,
    name: String,
    rustdoc_ident: String,
    repo: RepoId,
    layer_rank: u8,
    layer_label: String,
    path: String,
    summary: String,
    loc: usize,
    file_count: usize,
    no_std: bool,
    unsafe_policy: String,
    boundary_tags: Vec<String>,
    rustdoc_url: String,
    modules: Vec<ModuleIr>,
    shipped_deps: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct EdgeIr {
    from: String,
    to: String,
    kind: String,
    label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct LayerDef {
    repo: RepoId,
    rank: u8,
    label: String,
}

struct GraphIr {
    view: String,
    title: String,
    subtitle: String,
    repos: Vec<RepoId>,
    layers: Vec<LayerDef>,
    nodes: Vec<CrateNode>,
    edges: Vec<EdgeIr>,
}

fn die(msg: &str) -> ! {
    eprintln!("arch-map: error: {msg}");
    process::exit(1);
}

fn resolve_repo_dir(env_var: &str, default_rel: &str, legacy_rel: Option<&str>) -> PathBuf {
    if let Ok(val) = std::env::var(env_var) {
        let p = PathBuf::from(&val);
        if p.join("Cargo.toml").is_file() {
            return p;
        }
        die(&format!("{env_var}={val} does not contain Cargo.toml"));
    }
    let p = PathBuf::from(default_rel);
    if p.join("Cargo.toml").is_file() {
        return p;
    }
    if let Some(alt) = legacy_rel {
        let alt_p = PathBuf::from(alt);
        if alt_p.join("Cargo.toml").is_file() {
            return alt_p;
        }
    }
    die(&format!(
        "could not locate repository at {default_rel} (set {env_var} to override)"
    ));
}

fn layer_for_crate(repo: RepoId, crate_name: &str) -> (u8, &'static str) {
    let table = match repo {
        RepoId::Protocol => PROTOCOL_LAYERS,
        RepoId::Core => CORE_LAYERS,
        RepoId::Console => CONSOLE_LAYERS,
    };
    for &(name, rank, label) in table {
        if name == crate_name {
            return (rank, label);
        }
    }
    die(&format!(
        "crate `{crate_name}` in `{}` has no layer assignment in scripts/arch-map.rs",
        repo.as_str()
    ));
}

fn strip_toml_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double {
            if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_double = false;
            }
        } else if in_single {
            if b == b'\'' {
                in_single = false;
            }
        } else {
            match b {
                b'"' => in_double = true,
                b'\'' => in_single = true,
                b'#' => return &line[..i],
                _ => {}
            }
        }
    }
    line
}

fn parse_toml_quoted_value(raw: &str) -> Option<String> {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    if let Some(esc) = chars.next() {
                        match esc {
                            'n' => out.push(' '),
                            't' => out.push(' '),
                            '\\' => out.push('\\'),
                            '"' => out.push('"'),
                            other => out.push(other),
                        }
                    }
                }
                '"' => return Some(out),
                other => out.push(other),
            }
        }
    } else if let Some(rest) = s.strip_prefix('\'')
        && let Some(end) = rest.find('\'')
    {
        return Some(rest[..end].to_owned());
    }
    None
}

fn extract_inline_package_name(rhs: &str) -> Option<String> {
    let mut rest = rhs;
    while let Some(idx) = rest.find("package") {
        let before_ok = idx == 0
            || !rest.as_bytes()[idx - 1].is_ascii_alphanumeric()
                && rest.as_bytes()[idx - 1] != b'_';
        let after = &rest[idx + "package".len()..];
        let trimmed = after.trim_start();
        if before_ok
            && let Some(val_part) = trimmed.strip_prefix('=')
            && let Some(pkg) = parse_toml_quoted_value(val_part)
        {
            return Some(pkg);
        }
        rest = after;
    }
    None
}

struct WorkspaceMeta {
    members: Vec<String>,
    default_unsafe_policy: String,
    dep_aliases: BTreeMap<String, String>,
}

fn parse_workspace_manifest(repo_dir: &Path) -> WorkspaceMeta {
    let manifest_path = repo_dir.join("Cargo.toml");
    let text = fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| die(&format!("read {}: {e}", manifest_path.display())));

    let mut members = Vec::new();
    let mut default_unsafe_policy = String::from("allow");
    let mut dep_aliases = BTreeMap::new();

    let mut section = String::new();
    let mut in_members_array = false;

    for raw_line in text.lines() {
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_members_array = false;
            section = line[1..line.len() - 1].trim().to_owned();
            continue;
        }

        if section == "workspace" {
            if !in_members_array && line.starts_with("members") {
                if let Some((_, rhs)) = line.split_once('=') {
                    let rhs = rhs.trim();
                    if rhs.contains('[') {
                        in_members_array = true;
                        collect_quoted_strings(rhs, &mut members);
                        if rhs.contains(']') {
                            in_members_array = false;
                        }
                    }
                }
            } else if in_members_array {
                collect_quoted_strings(line, &mut members);
                if line.contains(']') {
                    in_members_array = false;
                }
            }
        } else if section == "workspace.lints.rust" {
            if let Some((k, v)) = line.split_once('=')
                && k.trim() == "unsafe_code"
                && let Some(policy) = parse_toml_quoted_value(v)
            {
                default_unsafe_policy = policy;
            }
        } else if section == "workspace.dependencies" {
            if let Some((k, v)) = line.split_once('=') {
                let alias = k.trim().trim_matches('"').to_owned();
                let canonical =
                    extract_inline_package_name(v).unwrap_or_else(|| alias.clone());
                dep_aliases.insert(alias, canonical);
            }
        }
    }

    if members.is_empty() {
        die(&format!(
            "no [workspace] members found in {}",
            manifest_path.display()
        ));
    }

    WorkspaceMeta {
        members,
        default_unsafe_policy,
        dep_aliases,
    }
}

fn collect_quoted_strings(line: &str, out: &mut Vec<String>) {
    let mut rest = line;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        if let Some(end) = after.find('"') {
            out.push(after[..end].to_owned());
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
}

fn is_shipped_dep_section(section: &str) -> bool {
    if section == "dependencies" || section == "build-dependencies" {
        return true;
    }
    if section.starts_with("target.") {
        return section.ends_with(".dependencies") || section.ends_with(".build-dependencies");
    }
    false
}

fn shipped_dep_subtable_name(section: &str) -> Option<&str> {
    if let Some(rest) = section.strip_prefix("dependencies.")
        && !rest.contains('.')
    {
        return Some(rest.trim_matches('"'));
    }
    if let Some(rest) = section.strip_prefix("build-dependencies.")
        && !rest.contains('.')
    {
        return Some(rest.trim_matches('"'));
    }
    None
}

struct CrateManifest {
    name: String,
    description: String,
    unsafe_policy: String,
    shipped_deps: Vec<String>,
}

fn parse_crate_manifest(crate_dir: &Path, ws: &WorkspaceMeta) -> CrateManifest {
    let manifest_path = crate_dir.join("Cargo.toml");
    let text = fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| die(&format!("read {}: {e}", manifest_path.display())));

    let mut name = String::new();
    let mut description = String::new();
    let mut lints_workspace = false;
    let mut explicit_unsafe: Option<String> = None;
    let mut deps = BTreeSet::new();

    let mut section = String::new();
    let mut subtable_dep: Option<(String, Option<String>)> = None;

    let flush_subtable = |sub: &mut Option<(String, Option<String>)>, deps: &mut BTreeSet<String>| {
        if let Some((alias, pkg_override)) = sub.take() {
            let resolved = pkg_override
                .or_else(|| ws.dep_aliases.get(&alias).cloned())
                .unwrap_or(alias);
            if resolved.starts_with("xcr-") {
                deps.insert(resolved);
            }
        }
    };

    for raw_line in text.lines() {
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            flush_subtable(&mut subtable_dep, &mut deps);
            section = line[1..line.len() - 1].trim().to_owned();
            if let Some(dep_name) = shipped_dep_subtable_name(&section) {
                subtable_dep = Some((dep_name.to_owned(), None));
            }
            continue;
        }

        if let Some((_, ref mut pkg_override)) = subtable_dep {
            if let Some((k, v)) = line.split_once('=')
                && k.trim() == "package"
                && let Some(pkg) = parse_toml_quoted_value(v)
            {
                *pkg_override = Some(pkg);
            }
            continue;
        }

        if section == "package" {
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "name" => {
                        if let Some(s) = parse_toml_quoted_value(v) {
                            name = s;
                        }
                    }
                    "description" => {
                        if let Some(s) = parse_toml_quoted_value(v) {
                            description = s;
                        }
                    }
                    _ => {}
                }
            }
        } else if section == "lints" {
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim();
                let v = v.trim();
                if k == "workspace" && v == "true" {
                    lints_workspace = true;
                } else if k == "rust.unsafe_code"
                    && let Some(policy) = parse_toml_quoted_value(v)
                {
                    explicit_unsafe = Some(policy);
                }
            }
        } else if section == "lints.rust" {
            if let Some((k, v)) = line.split_once('=')
                && k.trim() == "unsafe_code"
                && let Some(policy) = parse_toml_quoted_value(v)
            {
                explicit_unsafe = Some(policy);
            }
        } else if is_shipped_dep_section(&section)
            && let Some((k, v)) = line.split_once('=')
        {
            let k = k.trim();
            let (alias, is_ws_dotted) = if let Some(base) = k.strip_suffix(".workspace") {
                (base.trim().trim_matches('"').to_owned(), true)
            } else {
                (k.trim_matches('"').to_owned(), false)
            };
            let resolved = if let Some(pkg) = extract_inline_package_name(v) {
                pkg
            } else if is_ws_dotted || v.contains("workspace") {
                ws.dep_aliases.get(&alias).cloned().unwrap_or(alias)
            } else {
                alias
            };
            if resolved.starts_with("xcr-") {
                deps.insert(resolved);
            }
        }
    }
    flush_subtable(&mut subtable_dep, &mut deps);

    if name.is_empty() {
        die(&format!("missing package.name in {}", manifest_path.display()));
    }

    let unsafe_policy = if let Some(p) = explicit_unsafe {
        normalize_unsafe_policy(&p)
    } else if lints_workspace {
        normalize_unsafe_policy(&ws.default_unsafe_policy)
    } else {
        String::from("allow")
    };

    CrateManifest {
        name,
        description,
        unsafe_policy,
        shipped_deps: deps.into_iter().collect(),
    }
}

fn normalize_unsafe_policy(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "forbid" => String::from("forbid"),
        "deny" => String::from("deny"),
        _ => String::from("allow"),
    }
}

fn is_test_source_file(rel_under_src: &str) -> bool {
    for seg in rel_under_src.split('/') {
        if seg == "tests" || seg == "benches" || seg == "test_support" {
            return true;
        }
    }
    let file = rel_under_src.rsplit('/').next().unwrap_or(rel_under_src);
    file == "tests.rs" || file.ends_with("_tests.rs") || file.ends_with("_test.rs")
}

fn collect_rs_files(dir: &Path, src_root: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_rs_files(&path, src_root, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
            && let Ok(rel) = path.strip_prefix(src_root)
        {
            let rel_posix = rel.to_string_lossy().replace('\\', "/");
            if !is_test_source_file(&rel_posix) {
                out.push((rel_posix, path));
            }
        }
    }
}

fn module_name_from_rel(rel_under_src: &str) -> String {
    let trimmed = rel_under_src.strip_suffix(".rs").unwrap_or(rel_under_src);
    let trimmed = trimmed.strip_suffix("/mod").unwrap_or(trimmed);
    trimmed.replace('/', "::")
}

/// Detects whether a crate's `src/lib.rs` declares `#![no_std]` or `#![cfg_attr(..., no_std)]`.
fn detect_no_std(lib_rs_path: &Path) -> bool {
    let Ok(text) = fs::read_to_string(lib_rs_path) else {
        return false;
    };
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("//") || t.starts_with('*') || t.starts_with("/*") {
            continue;
        }
        if t.starts_with("#![") && t.contains("no_std") {
            return true;
        }
    }
    false
}

/// Extracts non-test lines, pub item count, boundary tags, and first doc sentence from a `.rs` file.
fn analyze_rs_file(path: &Path) -> (usize, usize, Vec<String>, String) {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|e| die(&format!("read {}: {e}", path.display())));

    let mut non_test_loc = 0usize;
    let mut pub_items = 0usize;
    let mut tags = BTreeSet::new();

    // Scan boundary tags across the full file (they live in module header doc comments).
    for &tag in BOUNDARY_TAGS {
        let needle = format!("[{tag}]");
        if text.contains(&needle) {
            tags.insert(tag.to_owned());
        }
    }

    // Track `#[cfg(test)]` blocks so inline unit-test modules don't inflate production LOC or pub items.
    let mut pending_cfg_test = false;
    let mut skipping_test_block = false;
    let mut brace_depth: i32 = 0;
    let mut saw_open_brace = false;

    for line in text.lines() {
        let t = line.trim();

        if skipping_test_block {
            for ch in t.chars() {
                if ch == '{' {
                    brace_depth += 1;
                    saw_open_brace = true;
                } else if ch == '}' {
                    brace_depth -= 1;
                }
            }
            if saw_open_brace && brace_depth <= 0 {
                skipping_test_block = false;
                saw_open_brace = false;
                brace_depth = 0;
            }
            continue;
        }

        if t.starts_with("#[cfg(test)]") || t.starts_with("#[cfg(all(test,") {
            if t.contains("mod ") && t.ends_with(';') {
                continue;
            }
            pending_cfg_test = true;
            if t.contains('{') {
                skipping_test_block = true;
                pending_cfg_test = false;
                brace_depth = 0;
                saw_open_brace = false;
                for ch in t.chars() {
                    if ch == '{' {
                        brace_depth += 1;
                        saw_open_brace = true;
                    } else if ch == '}' {
                        brace_depth -= 1;
                    }
                }
                if saw_open_brace && brace_depth <= 0 {
                    skipping_test_block = false;
                }
            }
            continue;
        }

        if pending_cfg_test {
            if t.is_empty() || t.starts_with("#[") || t.starts_with("//") {
                continue;
            }
            pending_cfg_test = false;
            if t.ends_with(';') && !t.contains('{') {
                continue;
            }
            skipping_test_block = true;
            brace_depth = 0;
            saw_open_brace = false;
            for ch in t.chars() {
                if ch == '{' {
                    brace_depth += 1;
                    saw_open_brace = true;
                } else if ch == '}' {
                    brace_depth -= 1;
                }
            }
            if saw_open_brace && brace_depth <= 0 {
                skipping_test_block = false;
            }
            continue;
        }

        non_test_loc += 1;

        if is_pub_item_decl(t) {
            pub_items += 1;
        }
    }

    let summary = extract_first_doc_sentence(&text);
    (non_test_loc, pub_items, tags.into_iter().collect(), summary)
}

fn is_pub_item_decl(trimmed: &str) -> bool {
    let Some(rest) = trimmed.strip_prefix("pub ") else {
        return false;
    };
    const PREFIXES: &[&str] = &[
        "fn ",
        "async fn ",
        "const fn ",
        "unsafe fn ",
        "const unsafe fn ",
        "extern ",
        "struct ",
        "enum ",
        "trait ",
        "unsafe trait ",
        "type ",
        "const ",
        "static ",
        "mod ",
        "use ",
    ];
    PREFIXES.iter().any(|p| rest.starts_with(p))
}

fn extract_first_doc_sentence(text: &str) -> String {
    let mut para_lines: Vec<String> = Vec::new();
    let mut started = false;
    let mut in_code_fence = false;

    for raw in text.lines() {
        let t = raw.trim();
        if let Some(after) = t.strip_prefix("//!") {
            let body = after.trim();
            if body.starts_with("```") {
                in_code_fence = !in_code_fence;
                if started {
                    break;
                }
                continue;
            }
            if in_code_fence {
                continue;
            }
            if body.is_empty() {
                if started {
                    break;
                }
                continue;
            }
            if body.starts_with('#')
                || body.starts_with("Post-Launch Change Impact")
                || body.starts_with("====")
                || body.starts_with("----")
            {
                if started {
                    break;
                }
                continue;
            }
            if body.starts_with("- ") || body.starts_with("* ") {
                if started {
                    break;
                }
                continue;
            }
            started = true;
            para_lines.push(body.to_owned());
        } else if started {
            break;
        } else if !t.is_empty()
            && !t.starts_with("//")
            && !t.starts_with("#![")
            && !t.starts_with("/*")
            && !t.starts_with('*')
        {
            break;
        }
    }

    if para_lines.is_empty() {
        return String::new();
    }

    let joined = para_lines.join(" ");
    clean_first_sentence(&joined)
}

fn clean_first_sentence(raw: &str) -> String {
    // Strip simple markdown bold/rustdoc-link wrappers (`**`, `[`Foo`]`) so summaries read cleanly.
    let demarked = raw
        .replace("**", "")
        .replace("[`", "`")
        .replace("`]", "`");
    // Collapse whitespace while keeping prose crisp.
    let mut collapsed = String::with_capacity(demarked.len());
    let mut prev_space = false;
    for ch in demarked.chars() {
        let c = if ch.is_whitespace() { ' ' } else { ch };
        if c == ' ' {
            if !prev_space {
                collapsed.push(' ');
            }
            prev_space = true;
        } else {
            collapsed.push(c);
            prev_space = false;
        }
    }
    let mut s = collapsed.trim();
    if let Some(without_colon) = s.strip_suffix(':') {
        s = without_colon.trim();
    }
    if s.is_empty() {
        return String::new();
    }

    // Extract up to the first sentence terminator ('.', '!', '?') followed by space or end,
    // avoiding splitting inside inline backticks or abbreviations like `e.g.`.
    let bytes = s.as_bytes();
    let mut in_tick = false;
    let mut end_idx = s.len();
    for i in 0..bytes.len() {
        if bytes[i] == b'`' {
            in_tick = !in_tick;
            continue;
        }
        if !in_tick && matches!(bytes[i], b'.' | b'!' | b'?') {
            let at_end = i + 1 == bytes.len();
            let followed_by_space = !at_end && bytes[i + 1] == b' ';
            if (at_end || followed_by_space) && i >= 16 {
                let prefix = &s[..=i];
                if !prefix.ends_with("e.g.")
                    && !prefix.ends_with("i.e.")
                    && !prefix.ends_with("vs.")
                    && !prefix.ends_with("etc.")
                {
                    end_idx = i + 1;
                    break;
                }
            }
        }
    }

    let mut sentence = s[..end_idx].trim().to_owned();
    const MAX_CHARS: usize = 220;
    if sentence.chars().count() > MAX_CHARS {
        let mut truncated: String = sentence.chars().take(MAX_CHARS - 1).collect();
        if let Some(last_sp) = truncated.rfind(' ')
            && last_sp > 120
        {
            truncated.truncate(last_sp);
        }
        truncated.push('\u{2026}');
        sentence = truncated;
    }
    sentence
}

fn scan_repo(repo: RepoId, repo_dir: &Path) -> Vec<CrateNode> {
    let ws = parse_workspace_manifest(repo_dir);
    let mut nodes = Vec::with_capacity(ws.members.len());

    for member_rel in &ws.members {
        let crate_dir = repo_dir.join(member_rel);
        if !crate_dir.join("Cargo.toml").is_file() {
            die(&format!(
                "workspace member `{member_rel}` in `{}` missing Cargo.toml",
                repo.as_str()
            ));
        }
        let manifest = parse_crate_manifest(&crate_dir, &ws);
        let (layer_rank, layer_label) = layer_for_crate(repo, &manifest.name);

        let src_dir = crate_dir.join("src");
        let mut rs_files = Vec::new();
        collect_rs_files(&src_dir, &src_dir, &mut rs_files);
        rs_files.sort_by(|a, b| a.0.cmp(&b.0));

        let mut modules = Vec::with_capacity(rs_files.len());
        let mut total_loc = 0usize;
        let mut crate_tags = BTreeSet::new();
        let mut lib_summary = String::new();
        let mut main_summary = String::new();

        for (rel_under_src, full_path) in &rs_files {
            let (loc, pub_items, mod_tags, summary) = analyze_rs_file(full_path);
            total_loc += loc;
            for t in &mod_tags {
                crate_tags.insert(t.clone());
            }
            if rel_under_src == "lib.rs" && !summary.is_empty() {
                lib_summary = summary.clone();
            } else if rel_under_src == "main.rs" && !summary.is_empty() {
                main_summary = summary.clone();
            }
            modules.push(ModuleIr {
                name: module_name_from_rel(rel_under_src),
                rel_path: format!("src/{rel_under_src}"),
                loc,
                pub_items,
                boundary_tags: mod_tags,
                summary,
            });
        }

        let summary = if !lib_summary.is_empty() {
            lib_summary
        } else if !main_summary.is_empty() {
            main_summary
        } else if !manifest.description.is_empty() {
            clean_first_sentence(&manifest.description)
        } else {
            format!("{} crate in {}.", manifest.name, repo.as_str())
        };

        let no_std = detect_no_std(&src_dir.join("lib.rs"));
        let rustdoc_ident = manifest.name.replace('-', "_");
        let repo_str = repo.as_str();
        let id = format!("{repo_str}/{}", manifest.name);
        let rustdoc_url = format!("../rustdoc/crates/{repo_str}/{rustdoc_ident}/index.html");
        let path_posix = member_rel.replace('\\', "/");

        nodes.push(CrateNode {
            id,
            name: manifest.name,
            rustdoc_ident,
            repo,
            layer_rank,
            layer_label: layer_label.to_owned(),
            path: path_posix,
            summary,
            loc: total_loc,
            file_count: modules.len(),
            no_std,
            unsafe_policy: manifest.unsafe_policy,
            boundary_tags: crate_tags.into_iter().collect(),
            rustdoc_url,
            modules,
            shipped_deps: manifest.shipped_deps,
        });
    }

    // Exact crate count check against canonical layer table and workspace members.
    let expected_table = match repo {
        RepoId::Protocol => PROTOCOL_LAYERS,
        RepoId::Core => CORE_LAYERS,
        RepoId::Console => CONSOLE_LAYERS,
    };
    if nodes.len() != ws.members.len() {
        die(&format!(
            "{}: scanned {} crates but workspace Cargo.toml lists {}",
            repo.as_str(),
            nodes.len(),
            ws.members.len()
        ));
    }
    if nodes.len() != expected_table.len() {
        let on_disk: BTreeSet<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
        let listed: BTreeSet<&str> = expected_table.iter().map(|(n, _, _)| *n).collect();
        let missing: Vec<&str> = listed.difference(&on_disk).copied().collect();
        let extra: Vec<&str> = on_disk.difference(&listed).copied().collect();
        die(&format!(
            "{}: workspace crate mismatch (missing={missing:?}, extra={extra:?})",
            repo.as_str()
        ));
    }

    nodes.sort_by(|a, b| {
        a.repo
            .ecosystem_order()
            .cmp(&b.repo.ecosystem_order())
            .then_with(|| b.layer_rank.cmp(&a.layer_rank))
            .then_with(|| a.name.cmp(&b.name))
    });

    nodes
}

fn build_graph(
    view: &str,
    title: &str,
    subtitle: &str,
    repos: Vec<RepoId>,
    all_nodes: &[CrateNode],
    name_to_node: &BTreeMap<String, (String, RepoId)>,
) -> GraphIr {
    let repo_set: BTreeSet<RepoId> = repos.iter().copied().collect();
    let mut nodes: Vec<CrateNode> = all_nodes
        .iter()
        .filter(|n| repo_set.contains(&n.repo))
        .cloned()
        .collect();

    nodes.sort_by(|a, b| {
        a.repo
            .ecosystem_order()
            .cmp(&b.repo.ecosystem_order())
            .then_with(|| b.layer_rank.cmp(&a.layer_rank))
            .then_with(|| a.name.cmp(&b.name))
    });

    let included_ids: BTreeSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let mut edge_set = BTreeSet::new();

    for node in &nodes {
        for dep_name in &node.shipped_deps {
            if let Some((target_id, target_repo)) = name_to_node.get(dep_name) {
                if !included_ids.contains(target_id.as_str()) {
                    continue;
                }
                if target_id == &node.id {
                    die(&format!("self-dependency detected on {}", node.id));
                }
                let (kind, label) = if *target_repo == node.repo {
                    (String::from("intra"), String::from("workspace dep"))
                } else {
                    (
                        String::from("cross"),
                        format!("{} -> {}", node.repo.as_str(), target_repo.as_str()),
                    )
                };
                edge_set.insert(EdgeIr {
                    from: node.id.clone(),
                    to: target_id.clone(),
                    kind,
                    label,
                });
            }
        }
    }

    let mut layer_set = BTreeSet::new();
    for node in &nodes {
        layer_set.insert(LayerDef {
            repo: node.repo,
            rank: node.layer_rank,
            label: node.layer_label.clone(),
        });
    }
    let mut layers: Vec<LayerDef> = layer_set.into_iter().collect();
    layers.sort_by(|a, b| {
        a.repo
            .ecosystem_order()
            .cmp(&b.repo.ecosystem_order())
            .then_with(|| b.rank.cmp(&a.rank))
    });

    let graph = GraphIr {
        view: view.to_owned(),
        title: title.to_owned(),
        subtitle: subtitle.to_owned(),
        repos,
        layers,
        nodes,
        edges: edge_set.into_iter().collect(),
    };

    validate_graph(&graph);
    graph
}

fn validate_graph(graph: &GraphIr) {
    let node_ids: BTreeSet<&str> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
    if node_ids.len() != graph.nodes.len() {
        die(&format!("duplicate node IDs in graph `{}`", graph.view));
    }

    // 1. Verify zero missing node refs in edges.
    for edge in &graph.edges {
        if !node_ids.contains(edge.from.as_str()) {
            die(&format!(
                "graph `{}`: edge source `{}` missing from nodes",
                graph.view, edge.from
            ));
        }
        if !node_ids.contains(edge.to.as_str()) {
            die(&format!(
                "graph `{}`: edge target `{}` missing from nodes",
                graph.view, edge.to
            ));
        }
    }

    // 2. Verify zero cycles (both intra-repo and whole graph) via Kahn's algorithm.
    let mut in_deg: BTreeMap<&str, usize> = node_ids.iter().map(|&id| (id, 0)).collect();
    let mut adj: BTreeMap<&str, Vec<&str>> = node_ids.iter().map(|&id| (id, Vec::new())).collect();
    for edge in &graph.edges {
        if let Some(list) = adj.get_mut(edge.from.as_str()) {
            list.push(edge.to.as_str());
        }
        if let Some(deg) = in_deg.get_mut(edge.to.as_str()) {
            *deg += 1;
        }
    }

    let mut queue: Vec<&str> = in_deg
        .iter()
        .filter_map(|(&id, &deg)| (deg == 0).then_some(id))
        .collect();
    let mut visited = 0usize;
    while let Some(u) = queue.pop() {
        visited += 1;
        if let Some(neighbors) = adj.get(u) {
            for &v in neighbors {
                if let Some(deg) = in_deg.get_mut(v) {
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push(v);
                    }
                }
            }
        }
    }
    if visited != node_ids.len() {
        let cycle_nodes: Vec<&str> = in_deg
            .iter()
            .filter_map(|(&id, &deg)| (deg > 0).then_some(id))
            .collect();
        die(&format!(
            "graph `{}` contains a dependency cycle involving: {cycle_nodes:?}",
            graph.view
        ));
    }
}

fn json_escape(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_string_array(out: &mut String, items: &[String]) {
    out.push('[');
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        json_escape(out, item);
    }
    out.push(']');
}

fn serialize_graph_json(graph: &GraphIr) -> String {
    let intra_count = graph.edges.iter().filter(|e| e.kind == "intra").count();
    let cross_count = graph.edges.iter().filter(|e| e.kind == "cross").count();
    let module_count: usize = graph.nodes.iter().map(|n| n.file_count).sum();
    let total_loc: usize = graph.nodes.iter().map(|n| n.loc).sum();
    let no_std_count = graph.nodes.iter().filter(|n| n.no_std).count();
    let unsafe_forbid_count = graph
        .nodes
        .iter()
        .filter(|n| n.unsafe_policy == "forbid")
        .count();
    let unsafe_deny_count = graph
        .nodes
        .iter()
        .filter(|n| n.unsafe_policy == "deny")
        .count();
    let unsafe_allow_count = graph
        .nodes
        .iter()
        .filter(|n| n.unsafe_policy == "allow")
        .count();

    let mut out = String::with_capacity(64 * 1024);
    out.push_str("{\n");
    out.push_str("  \"schema_version\": 1,\n");
    out.push_str("  \"view\": ");
    json_escape(&mut out, &graph.view);
    out.push_str(",\n  \"title\": ");
    json_escape(&mut out, &graph.title);
    out.push_str(",\n  \"subtitle\": ");
    json_escape(&mut out, &graph.subtitle);
    out.push_str(",\n  \"stats\": {\n");
    let _ = writeln!(out, "    \"crate_count\": {},", graph.nodes.len());
    let _ = writeln!(out, "    \"edge_count\": {},", graph.edges.len());
    let _ = writeln!(out, "    \"intra_edge_count\": {},", intra_count);
    let _ = writeln!(out, "    \"cross_edge_count\": {},", cross_count);
    let _ = writeln!(out, "    \"module_count\": {},", module_count);
    let _ = writeln!(out, "    \"total_loc\": {},", total_loc);
    let _ = writeln!(out, "    \"no_std_count\": {},", no_std_count);
    let _ = writeln!(out, "    \"unsafe_forbid_count\": {},", unsafe_forbid_count);
    let _ = writeln!(out, "    \"unsafe_deny_count\": {},", unsafe_deny_count);
    let _ = writeln!(out, "    \"unsafe_allow_count\": {}", unsafe_allow_count);
    out.push_str("  },\n");

    // Repositories list
    out.push_str("  \"repos\": [\n");
    for (i, &repo) in graph.repos.iter().enumerate() {
        let count = graph.nodes.iter().filter(|n| n.repo == repo).count();
        out.push_str("    { \"id\": ");
        json_escape(&mut out, repo.as_str());
        out.push_str(", \"label\": ");
        json_escape(&mut out, repo.as_str());
        out.push_str(", \"role\": ");
        json_escape(&mut out, repo.role());
        let _ = write!(out, ", \"crate_count\": {count} }}");
        if i + 1 < graph.repos.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ],\n");

    // Ordered layers (top-down for layout)
    out.push_str("  \"layers\": [\n");
    for (i, layer) in graph.layers.iter().enumerate() {
        out.push_str("    { \"repo\": ");
        json_escape(&mut out, layer.repo.as_str());
        let _ = write!(out, ", \"rank\": {}, \"label\": ", layer.rank);
        json_escape(&mut out, &layer.label);
        out.push_str(" }");
        if i + 1 < graph.layers.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ],\n");

    // Crate nodes
    out.push_str("  \"nodes\": [\n");
    for (i, node) in graph.nodes.iter().enumerate() {
        out.push_str("    {\n");
        out.push_str("      \"id\": ");
        json_escape(&mut out, &node.id);
        out.push_str(",\n      \"name\": ");
        json_escape(&mut out, &node.name);
        out.push_str(",\n      \"rustdoc_ident\": ");
        json_escape(&mut out, &node.rustdoc_ident);
        out.push_str(",\n      \"repo\": ");
        json_escape(&mut out, node.repo.as_str());
        let _ = write!(out, ",\n      \"layer\": {{ \"rank\": {}, \"label\": ", node.layer_rank);
        json_escape(&mut out, &node.layer_label);
        out.push_str(" }");
        out.push_str(",\n      \"path\": ");
        json_escape(&mut out, &node.path);
        out.push_str(",\n      \"summary\": ");
        json_escape(&mut out, &node.summary);
        let _ = write!(out, ",\n      \"loc\": {}", node.loc);
        let _ = write!(out, ",\n      \"file_count\": {}", node.file_count);
        let _ = write!(out, ",\n      \"no_std\": {}", node.no_std);
        out.push_str(",\n      \"unsafe_policy\": ");
        json_escape(&mut out, &node.unsafe_policy);
        out.push_str(",\n      \"boundary_tags\": ");
        write_string_array(&mut out, &node.boundary_tags);
        out.push_str(",\n      \"rustdoc_url\": ");
        json_escape(&mut out, &node.rustdoc_url);
        out.push_str(",\n      \"modules\": [\n");
        for (m_idx, m) in node.modules.iter().enumerate() {
            out.push_str("        { \"name\": ");
            json_escape(&mut out, &m.name);
            out.push_str(", \"rel_path\": ");
            json_escape(&mut out, &m.rel_path);
            let _ = write!(
                out,
                ", \"loc\": {}, \"pub_items\": {}, \"boundary_tags\": ",
                m.loc, m.pub_items
            );
            write_string_array(&mut out, &m.boundary_tags);
            out.push_str(", \"summary\": ");
            json_escape(&mut out, &m.summary);
            out.push_str(" }");
            if m_idx + 1 < node.modules.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("      ]\n    }");
        if i + 1 < graph.nodes.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ],\n");

    // Edges
    out.push_str("  \"edges\": [\n");
    for (i, edge) in graph.edges.iter().enumerate() {
        out.push_str("    { \"from\": ");
        json_escape(&mut out, &edge.from);
        out.push_str(", \"to\": ");
        json_escape(&mut out, &edge.to);
        out.push_str(", \"kind\": ");
        json_escape(&mut out, &edge.kind);
        out.push_str(", \"label\": ");
        json_escape(&mut out, &edge.label);
        out.push_str(" }");
        if i + 1 < graph.edges.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ]\n");
    out.push_str("}\n");
    out
}

fn run(check_only: bool) {
    let protocol_dir = resolve_repo_dir("XCR_PROTOCOL_DIR", "../xcr-protocol", Some("../xcr-immutable"));
    let core_dir = resolve_repo_dir("XCR_CORE_DIR", "../xcr-core", None);
    let console_dir = resolve_repo_dir("XCR_CONSOLE_DIR", "../xcr-console", None);

    let protocol_nodes = scan_repo(RepoId::Protocol, &protocol_dir);
    let core_nodes = scan_repo(RepoId::Core, &core_dir);
    let console_nodes = scan_repo(RepoId::Console, &console_dir);

    let mut all_nodes = Vec::with_capacity(
        protocol_nodes.len() + core_nodes.len() + console_nodes.len(),
    );
    all_nodes.extend(console_nodes);
    all_nodes.extend(core_nodes);
    all_nodes.extend(protocol_nodes);

    let mut name_to_node: BTreeMap<String, (String, RepoId)> = BTreeMap::new();
    for node in &all_nodes {
        if let Some((prev_id, _)) =
            name_to_node.insert(node.name.clone(), (node.id.clone(), node.repo))
        {
            die(&format!(
                "duplicate crate name `{}` across `{prev_id}` and `{}`",
                node.name, node.id
            ));
        }
    }

    let graphs = vec![
        (
            "ecosystem.json",
            build_graph(
                "ecosystem",
                "Credits Ecosystem Architecture",
                "All 38 zero-dependency crates across xcr-console, xcr-core, and xcr-protocol. Dependencies flow strictly downward.",
                vec![RepoId::Console, RepoId::Core, RepoId::Protocol],
                &all_nodes,
                &name_to_node,
            ),
        ),
        (
            "xcr-protocol.json",
            build_graph(
                "xcr-protocol",
                "xcr-protocol — Deterministic Rules",
                "14 #![no_std] crates ordered across Layers 0–8 (xcr-contracts/tests/layers.rs). Zero OS I/O, zero floats, zero external crates.",
                vec![RepoId::Protocol],
                &all_nodes,
                &name_to_node,
            ),
        ),
        (
            "xcr-core.json",
            build_graph(
                "xcr-core",
                "xcr-core — Runtime, Node, SDK & Wallets",
                "18 runtime and verification crates spanning OS primitives, P2P, WAL, execution, node orchestration, wallets, CLI, and simulation suites.",
                vec![RepoId::Core],
                &all_nodes,
                &name_to_node,
            ),
        ),
        (
            "xcr-console.json",
            build_graph(
                "xcr-console",
                "xcr-console — Terminal Wallet & Node TUI",
                "6 crates powering the 40-FPS terminal wallet, compute/node TUI, and headless server (`xcr-console peer`).",
                vec![RepoId::Console],
                &all_nodes,
                &name_to_node,
            ),
        ),
    ];

    let out_dir = Path::new(OUT_DIR);
    if !check_only {
        fs::create_dir_all(out_dir)
            .unwrap_or_else(|e| die(&format!("mkdir {}: {e}", out_dir.display())));
    }

    let mut stale = Vec::new();
    for (filename, graph) in &graphs {
        let json = serialize_graph_json(graph);
        let path = out_dir.join(filename);
        let module_count: usize = graph.nodes.iter().map(|n| n.file_count).sum();
        let total_loc: usize = graph.nodes.iter().map(|n| n.loc).sum();

        if check_only {
            match fs::read_to_string(&path) {
                Ok(existing) if existing == json => {}
                Ok(_) => stale.push(format!("{} (out of date)", path.display())),
                Err(_) => stale.push(format!("{} (missing)", path.display())),
            }
        } else {
            fs::write(&path, &json)
                .unwrap_or_else(|e| die(&format!("write {}: {e}", path.display())));
            println!(
                "wrote {:<36} nodes={:<2} edges={:<3} modules={:<3} loc={}",
                path.display(),
                graph.nodes.len(),
                graph.edges.len(),
                module_count,
                total_loc
            );
        }
    }

    if check_only {
        if !stale.is_empty() {
            for s in &stale {
                eprintln!("arch-map check: {s}");
            }
            die("architecture map IR files are out of date; run `arch-map build`");
        }
        println!(
            "arch-map check: all {} JSON IR files are up to date",
            graphs.len()
        );
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("-C") {
        let dir = args
            .get(1)
            .cloned()
            .unwrap_or_else(|| die("missing path after -C"));
        std::env::set_current_dir(&dir)
            .unwrap_or_else(|e| die(&format!("can't chdir to {dir}: {e}")));
        args.drain(0..2);
    }
    match args.first().map(String::as_str).unwrap_or("build") {
        "build" => run(false),
        "check" => run(true),
        _ => die("usage: arch-map [-C <dir>] [build|check]"),
    }
}
