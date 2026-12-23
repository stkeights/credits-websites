#!/usr/bin/env bash
## ============================================================================================== ##
##                          ..::-----::..                                                         ##
##                    ..::--=============--::..                     CREDITS (XCR)                 ##
##              ..::--=========================--::..               ----------------------------- ##
##        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  ##
##  ..::--==================-------------==================--::..                                 ##
## :==================-------------------------==================:  INTEGRITY                     ##
## :==============---------------------------------==============:  INNOVATION                    ##
## :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           ##
## :=========--------###---------------------###--------=========:                                ##
## :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      ##
## :=========--------#####-----------------#####--------=========:  Apache-2.0                    ##
## :=================#####=================#####=================:  Copyright (c) 2026 Credits    ##
## :---------======###############################======---------:                                ##
## :---------======###############################======---------:  ----------------------------- ##
## :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci ##
## :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy ##
##  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe ##
##  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs ##
##  :----------=============######+######=============----------:   xgdo xgfu                     ##
##   :----------=============###########=============----------:    ----------------------------- ##
##    :----------=============#########=============----------:                                   ##
##     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  ##
##      :-----------============#####============-----------:                                     ##
##        :-----------===========###===========-----------:                                       ##
##         :------------==========#==========------------:                                        ##
##           :-------------===============-------------:                                          ##
##             ::---------------=====---------------::                                            ##
##                ::-------------------------------::                                             ##
##                   ::-------------------------::                                                ##
##                       :::---------------:::                                                    ##
##                            :::::::::::                                                         ##
## ============================================================================================== ##

# Generates `cargo doc --no-deps` across all 10 Credits (XCR) Rust repositories and stages the
# HTML output into web/dev/rustdoc/crates/<repo>/, along with per-repo index pages and
# web/dev/rustdoc/manifest.json.
#
# Usage:
#   scripts/build-rustdoc.sh                      # all 10 repositories
#   scripts/build-rustdoc.sh xcr-protocol xcr-ui  # selected repositories
#   XCR_WORKSPACE_ROOT=/path/to/xcr scripts/build-rustdoc.sh
#   XCR_ONLINE_FALLBACK=1 scripts/build-rustdoc.sh
set -euo pipefail

site_root="$(cd "$(dirname "$0")/.." && pwd)"
workspace_root="${XCR_WORKSPACE_ROOT:-$(cd "$site_root/.." && pwd)}"
rustdoc_root="$site_root/web/dev/rustdoc"
crates_out_root="$rustdoc_root/crates"

repos=("$@")
if [ ${#repos[@]} -eq 0 ]; then
  repos=(
    xcr-protocol
    xcr-core
    xcr-console
    xcr-keys
    xcr-ui
    xcr-desktop
    xcr-mobile
    xcr-gateway
    xcr-web-wallet
    xcr-explorer
  )
fi

mkdir -p "$crates_out_root"
rustc_version="$(rustc --version)"
echo "Credits rustdoc generator ($rustc_version)"
echo "Workspace root: $workspace_root"
echo "Output root:    $crates_out_root"
echo ""

caller_rustdocflags="${RUSTDOCFLAGS:-}"
caller_target_dir="${CARGO_TARGET_DIR:-}"

for repo in "${repos[@]}"; do
  repo_dir="$workspace_root/$repo"
  if [ ! -f "$repo_dir/Cargo.toml" ]; then
    echo "build-rustdoc: missing $repo_dir/Cargo.toml" >&2
    exit 1
  fi

  echo "=== Building $repo ==="
  if [ -n "$caller_target_dir" ]; then
    effective_target_dir="$caller_target_dir/$repo"
  else
    effective_target_dir="$repo_dir/target"
  fi
  rm -rf "$effective_target_dir/doc"

  repo_rustdocflags="$caller_rustdocflags"
  case " $repo_rustdocflags " in
    *" -D warnings "*|*" -Dwarnings "*) ;;
    *) repo_rustdocflags="${repo_rustdocflags:+$repo_rustdocflags }-D warnings" ;;
  esac
  if [ -n "${HOME:-}" ] && [ "${HOME#* }" = "$HOME" ]; then
    repo_rustdocflags="$repo_rustdocflags --remap-path-prefix=${HOME%/}=/user"
  fi
  if [ -n "${CARGO_HOME:-}" ] && [ "${CARGO_HOME#* }" = "$CARGO_HOME" ]; then
    repo_rustdocflags="$repo_rustdocflags --remap-path-prefix=${CARGO_HOME%/}=/cargo"
  fi
  if [ "${workspace_root#* }" = "$workspace_root" ]; then
    repo_rustdocflags="$repo_rustdocflags --remap-path-prefix=${workspace_root%/}=/xcr"
  fi
  if [ "${repo_dir#* }" = "$repo_dir" ]; then
    repo_rustdocflags="$repo_rustdocflags --remap-path-prefix=${repo_dir%/}=/$repo"
  fi
  if [ "${effective_target_dir#* }" = "$effective_target_dir" ]; then
    repo_rustdocflags="$repo_rustdocflags --remap-path-prefix=${effective_target_dir%/}=/$repo/target"
  fi

  doc_flags=(--no-deps --workspace)
  if [ "$repo" = "xcr-protocol" ]; then
    doc_flags+=(--all-features)
  fi

  if ! (cd "$repo_dir" && CARGO_TARGET_DIR="$effective_target_dir" RUSTDOCFLAGS="$repo_rustdocflags" cargo doc "${doc_flags[@]}" --offline); then
    if [ "${XCR_ONLINE_FALLBACK:-0}" = "1" ]; then
      echo "build-rustdoc: $repo offline build failed; retrying with CARGO_NET_GIT_FETCH_WITH_CLI=true" >&2
      (cd "$repo_dir" && CARGO_TARGET_DIR="$effective_target_dir" RUSTDOCFLAGS="$repo_rustdocflags" CARGO_NET_GIT_FETCH_WITH_CLI=true cargo doc "${doc_flags[@]}")
    else
      echo "build-rustdoc: cargo doc --offline failed for $repo (set XCR_ONLINE_FALLBACK=1 to allow git fetch)" >&2
      exit 1
    fi
  fi

  dst_repo="$crates_out_root/$repo"
  rm -rf "$dst_repo"
  mkdir -p "$dst_repo"
  cp -R "$effective_target_dir/doc/." "$dst_repo/"
  rm -f "$dst_repo/.lock"
done

# Generate per-repo index.html pages (so rustdoc's help.html/settings.html ./index.html links resolve),
# apply the Credits rustdoc theme into each repo's static.files/ assets, and write
# web/dev/rustdoc/manifest.json using python3.
python3 - "$workspace_root" "$rustdoc_root" "$rustc_version" "${repos[@]}" <<'PY'
import datetime
import glob
import html
import json
import os
import re
import subprocess
import sys

workspace_root = sys.argv[1]
rustdoc_root = sys.argv[2]
rustc_version = sys.argv[3]
repos = sys.argv[4:]
crates_out_root = os.path.join(rustdoc_root, "crates")

theme_css_path = os.path.join(rustdoc_root, "rustdoc-theme.css")
theme_js_path = os.path.join(rustdoc_root, "rustdoc-theme.js")
theme_css = open(theme_css_path, encoding="utf-8").read().strip() if os.path.isfile(theme_css_path) else ""
theme_js = open(theme_js_path, encoding="utf-8").read().strip() if os.path.isfile(theme_js_path) else ""

CSS_RE = re.compile(r"\n?/\* === XCR-RUSTDOC-THEME-BEGIN === \*/.*?/\* === XCR-RUSTDOC-THEME-END === \*/\n?", re.S)
JS_RE = re.compile(r"/\* === XCR-RUSTDOC-THEME-SYNC-BEGIN === \*/.*?/\* === XCR-RUSTDOC-THEME-SYNC-END === \*/\n?", re.S)

def apply_rustdoc_theme(dst_repo: str) -> None:
    if theme_css:
        for css_file in glob.glob(os.path.join(dst_repo, "static.files", "rustdoc-*.css")):
            raw = open(css_file, encoding="utf-8").read()
            cleaned = CSS_RE.sub("", raw).rstrip()
            out = (
                f"{cleaned}\n/* === XCR-RUSTDOC-THEME-BEGIN === */\n"
                f"{theme_css}\n"
                f"/* === XCR-RUSTDOC-THEME-END === */\n"
            )
            with open(css_file, "w", encoding="utf-8", newline="\n") as f:
                f.write(out)
    if theme_js:
        for js_file in glob.glob(os.path.join(dst_repo, "static.files", "storage-*.js")):
            raw = open(js_file, encoding="utf-8").read()
            cleaned = JS_RE.sub("", raw).lstrip("\r\n")
            out = (
                '/* === XCR-RUSTDOC-THEME-SYNC-BEGIN === */\n"use strict";\n'
                f"{theme_js}\n"
                "/* === XCR-RUSTDOC-THEME-SYNC-END === */\n"
                f"{cleaned}"
            )
            with open(js_file, "w", encoding="utf-8", newline="\n") as f:
                f.write(out)

manifest_repos = []
grand_files = 0
grand_bytes = 0
grand_crates = 0

for repo in repos:
    manifest_path = os.path.join(workspace_root, repo, "Cargo.toml")
    meta = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--manifest-path", manifest_path, "--no-deps", "--format-version", "1"],
            text=True,
        )
    )
    dst_repo = os.path.join(crates_out_root, repo)
    crates = []
    cards = []
    for pkg in meta["packages"]:
        targets = pkg.get("targets", [])
        lib_target = next(
            (t for t in targets if "lib" in t.get("kind", []) or "proc-macro" in t.get("kind", [])),
            None,
        )
        if lib_target is None:
            lib_target = next((t for t in targets if "bin" in t.get("kind", [])), None)
        if lib_target is None:
            continue
        ident = lib_target["name"].replace("-", "_")
        crate_index = os.path.join(dst_repo, ident, "index.html")
        if not os.path.isfile(crate_index):
            raise SystemExit(f"Expected rustdoc output not found: {crate_index}")
        summary = (pkg.get("description") or "").strip()
        crates.append(
            {
                "name": pkg["name"],
                "version": pkg["version"],
                "ident": ident,
                "path": f"crates/{repo}/{ident}/index.html",
                "summary": summary,
            }
        )
        cards.append(
            f'      <a class="crate-card" href="{html.escape(ident)}/index.html">\n'
            f'        <div class="crate-card-head"><span class="crate-name">{html.escape(pkg["name"])}</span>'
            f'<span class="crate-ver">v{html.escape(pkg["version"])}</span></div>\n'
            f'        <p class="crate-desc">{html.escape(summary)}</p>\n'
            f'        <div class="crate-meta"><span class="crate-ident">{html.escape(ident)}</span><span>API docs</span></div>\n'
            f'      </a>'
        )

    plural = "s" if len(crates) != 1 else ""
    repo_esc = html.escape(repo)
    index_html = (
        "<!doctype html>\n"
        '<html lang="en">\n'
        "<head>\n"
        '<meta charset="utf-8">\n'
        '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
        '<meta http-equiv="Content-Security-Policy" content="default-src \'self\'; img-src \'self\'; script-src \'self\'; style-src \'self\'; font-src \'self\'; connect-src \'self\'; object-src \'none\'; frame-src \'none\'; base-uri \'none\'; form-action \'none\'">\n'
        '<meta name="referrer" content="no-referrer">\n'
        '<meta name="color-scheme" content="light dark">\n'
        f"<title>{repo_esc} · Rust API docs · Credits for developers</title>\n"
        '<link rel="icon" href="../../../../shared/logo.svg" type="image/svg+xml">\n'
        '<link rel="stylesheet" href="../../../../shared/credits.css">\n'
        '<link rel="stylesheet" href="../../../assets/dev.css">\n'
        '<link rel="stylesheet" href="../../rustdoc-index.css">\n'
        '<script src="../../../../shared/theme.js"></script>\n'
        "</head>\n"
        '<body data-ambient="off">\n'
        '<main class="repo-index-page">\n'
        '  <a class="repo-index-back" href="../../index.html">&larr; All Credits Rust API docs</a>\n'
        f"  <h1><code>{repo_esc}</code></h1>\n"
        f'  <p class="muted">Generated with <code>cargo doc --no-deps</code> ({len(crates)} documented crate{plural}).</p>\n'
        '  <div class="crate-grid">\n'
        + "\n".join(cards)
        + "\n  </div>\n</main>\n</body>\n</html>\n"
    )
    with open(os.path.join(dst_repo, "index.html"), "w", encoding="utf-8") as f:
        f.write(index_html)
    apply_rustdoc_theme(dst_repo)

    file_count = 0
    byte_count = 0
    for root_dir, _, files in os.walk(dst_repo):
        for fn in files:
            file_count += 1
            byte_count += os.path.getsize(os.path.join(root_dir, fn))

    mb = byte_count / (1024 * 1024)
    print(f"  -> {repo}: {len(crates)} crates, {file_count} files, {mb:.2f} MB")

    grand_files += file_count
    grand_bytes += byte_count
    grand_crates += len(crates)
    manifest_repos.append(
        {
            "name": repo,
            "crate_count": len(crates),
            "file_count": file_count,
            "size_bytes": byte_count,
            "crates": crates,
        }
    )

manifest = {
    "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "rustc_version": rustc_version,
    "total_repos": len(manifest_repos),
    "total_crates": grand_crates,
    "total_files": grand_files,
    "total_bytes": grand_bytes,
    "repos": manifest_repos,
}
with open(os.path.join(rustdoc_root, "manifest.json"), "w", encoding="utf-8") as f:
    json.dump(manifest, f, indent=2)
    f.write("\n")

print(f"\nSummary: {len(manifest_repos)} repos, {grand_crates} crates, {grand_files} files, {grand_bytes / (1024 * 1024):.2f} MB")
if grand_files > 19500:
    print(f"WARNING: staged rustdoc file count ({grand_files}) is close to Cloudflare Workers' 20,000-file asset cap!", file=sys.stderr)
PY
