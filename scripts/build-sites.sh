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

# Assembles the four Credits websites for deployment.
#
#   scripts/build-sites.sh            # all four
#   scripts/build-sites.sh com net    # just these
#
# Each site in web/<tld>/ is copied to target/sites/<tld>/ with web/shared/ copied in as
# shared/, because every page loads its stylesheet, fonts and logo from /shared/ on its own
# domain. Source-only files (READMEs, the .org generator's src/ and tools/, the header/footer
# snippet) are left out, and a _headers file adds the security headers Cloudflare serves with
# every response. The output is static: upload a folder to any static host, or let
# .github/workflows/sites.yml publish it.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/target/sites"
sites=("$@")
[ ${#sites[@]} -eq 0 ] && sites=(com org dev net)

for site in "${sites[@]}"; do
  src="$root/web/$site"
  dst="$out/$site"
  [ -d "$src" ] || { echo "no such site: web/$site" >&2; exit 1; }

  rm -rf "$dst"
  mkdir -p "$dst"
  cp -R "$src/." "$dst/"
  rm -rf "$dst/README.md" "$dst/src" "$dst/tools"

  cp -R "$root/web/shared" "$dst/shared"
  rm -f "$dst/shared/partials.html"

  # xcr-credits.org is generated from xcr-core's documents (web/org/tools/build.rs), so its pages
  # get the same HTML check as xcr-credits.dev's (scripts/dev-site.rs): balanced and correctly
  # nested tags, unique ids, the required head elements, no download from a moving branch.
  # The check needs a Rust compiler (edition 2024). Cloudflare's Workers Builds image has none,
  # and every org build there failed until this was made conditional; the check gates every push
  # in .github/workflows/sites.yml, which sets XCR_REQUIRE_HTML_CHECK=1 so it can't be skipped
  # there.
  if [ "$site" = org ]; then
    mkdir -p "$root/target"
    if command -v rustc >/dev/null 2>&1 \
        && rustc --edition 2024 -O "$root/scripts/dev-site.rs" -o "$root/target/dev-site"; then
      "$root/target/dev-site" lint "$dst"
    elif [ "${XCR_REQUIRE_HTML_CHECK:-}" = 1 ]; then
      echo "build-sites: can't compile scripts/dev-site.rs for the org HTML check" >&2
      exit 1
    else
      echo "build-sites: notice: no Rust 2024 compiler here, so the org HTML check was skipped (sites.yml runs it on every push)" >&2
    fi
  fi

  # Security headers, sent with every response. The full Content-Security-Policy goes out as a
  # header, so it applies before the page is parsed and covers what a <meta> tag can't
  # (frame-ancestors). The pages keep their own <meta> policy too, for hosts that serve the
  # files without this _headers file; a browser enforces both, so neither may be looser than the
  # page needs. Each site gets exactly what it loads:
  #   - everything (scripts, styles, fonts, images) comes from the site itself; there are no
  #     inline scripts, inline styles or event-handler attributes, so no 'unsafe-inline';
  #   - only xcr-credits.net fetches from elsewhere: the network snapshot, one file
  #     (SNAPSHOT_URL in web/net/assets/data.js), and only it has a form (the explorer search).
  connect="'self'"
  form="'none'"
  script_src="'self'"
  img_src="'self'"
  if [ "$site" = net ]; then
    snapshot_url="$(sed -nE 's/^const SNAPSHOT_URL = "([^"]+)";$/\1/p' "$src/assets/data.js")"
    case "$snapshot_url" in
      https://raw.githubusercontent.com/stkeights/credits/*[!A-Za-z0-9._/-]*)
        echo "web/net/assets/data.js: SNAPSHOT_URL has characters a policy can't carry: '$snapshot_url'" >&2; exit 1 ;;
      https://raw.githubusercontent.com/stkeights/credits/*) ;;
      *) echo "web/net/assets/data.js: SNAPSHOT_URL is missing or not the stkeights/credits explorer snapshot: '$snapshot_url'" >&2; exit 1 ;;
    esac
    gateway_url="$(sed -nE 's/^const GATEWAY = "([^"]+)";$/\1/p' "$src/assets/data.js")"
    if [ -n "$gateway_url" ]; then
      case "$gateway_url" in
        https://*[!A-Za-z0-9.:/_-]*)
          echo "web/net/assets/data.js: GATEWAY has characters a policy can't carry: '$gateway_url'" >&2; exit 1 ;;
        https://*) ;;
        *) echo "web/net/assets/data.js: GATEWAY must be an https:// origin: '$gateway_url'" >&2; exit 1 ;;
      esac
      connect="'self' $gateway_url $snapshot_url"
    else
      connect="'self' $snapshot_url"
    fi
    form="'self'"
  elif [ "$site" = wallet ]; then
    script_src="'self' 'wasm-unsafe-eval'"
    img_src="'self' data:"
    connect="'self' https://live.xcr-credits.net"
    form="'self'"
  fi
  csp="default-src 'self'; script-src $script_src; style-src 'self'; img-src $img_src; font-src 'self'; connect-src $connect; object-src 'none'; base-uri 'none'; form-action $form; frame-ancestors 'none'; frame-src 'none'"
  cat > "$dst/_headers" <<EOF
/*
  Content-Security-Policy: $csp
  Strict-Transport-Security: max-age=31536000; includeSubDomains
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Referrer-Policy: no-referrer
  Cross-Origin-Opener-Policy: same-origin
  Cross-Origin-Resource-Policy: same-origin
  Permissions-Policy: accelerometer=(), browsing-topics=(), camera=(), geolocation=(), gyroscope=(), magnetometer=(), microphone=(), payment=(), usb=()
EOF

  if [ "$site" = net ]; then
    if command -v node >/dev/null 2>&1 && [ -f "$root/scripts/build-status-feed.mjs" ]; then
      node "$root/scripts/build-status-feed.mjs" --out "$dst/status/feed.atom"
    fi
    cat >> "$dst/_headers" <<EOF

/status/summary.json
  Content-Type: application/json; charset=utf-8
  Access-Control-Allow-Origin: *
  Cross-Origin-Resource-Policy: cross-origin
  Cache-Control: public, max-age=60

/status/feed.atom
  Content-Type: application/atom+xml; charset=utf-8
  Access-Control-Allow-Origin: *
  Cross-Origin-Resource-Policy: cross-origin
  Cache-Control: public, max-age=60
EOF
  fi

  # Raw `cargo doc` HTML under /rustdoc/crates/* uses rustdoc's self-hosted inline font-preload
  # script and inline style attributes; scope that relaxation strictly to /rustdoc/crates/* so
  # every other page on xcr-credits.dev (including /rustdoc/ and /maps/) stays zero-'unsafe-inline'.
  # Also prune source-mirror (`src/`) and per-bundle `search.index/` shards from the staged build
  # so `target/sites/dev` stays under Cloudflare Workers Free's 20,000 static-asset limit while
  # preserving every API doc page and cross-link (remove these two lines if on Workers Paid 100k).
  # Also ensure the Credits rustdoc theme CSS/JS is idempotently applied to every staged crate set.
  if [ "$site" = dev ] && [ -d "$dst/rustdoc/crates" ]; then
    rm -rf "$dst"/rustdoc/crates/*/src "$dst"/rustdoc/crates/*/search.index
    theme_css="$dst/rustdoc/rustdoc-theme.css"
    theme_js="$dst/rustdoc/rustdoc-theme.js"
    if [ -f "$theme_css" ]; then
      for css_file in "$dst"/rustdoc/crates/*/static.files/rustdoc-*.css; do
        [ -f "$css_file" ] || continue
        awk '
          /\/\* === XCR-RUSTDOC-THEME-BEGIN === \*\// { skip=1; next }
          /\/\* === XCR-RUSTDOC-THEME-END === \*\// { skip=0; next }
          !skip { print }
        ' "$css_file" > "$css_file.tmp"
        {
          cat "$css_file.tmp"
          printf '\n/* === XCR-RUSTDOC-THEME-BEGIN === */\n'
          cat "$theme_css"
          printf '\n/* === XCR-RUSTDOC-THEME-END === */\n'
        } > "$css_file"
        rm -f "$css_file.tmp"
      done
    fi
    if [ -f "$theme_js" ]; then
      for js_file in "$dst"/rustdoc/crates/*/static.files/storage-*.js; do
        [ -f "$js_file" ] || continue
        awk '
          /\/\* === XCR-RUSTDOC-THEME-SYNC-BEGIN === \*\// { skip=1; next }
          /\/\* === XCR-RUSTDOC-THEME-SYNC-END === \*\// { skip=0; next }
          !skip { print }
        ' "$js_file" > "$js_file.tmp"
        {
          printf '/* === XCR-RUSTDOC-THEME-SYNC-BEGIN === */\n"use strict";\n'
          cat "$theme_js"
          printf '\n/* === XCR-RUSTDOC-THEME-SYNC-END === */\n'
          cat "$js_file.tmp"
        } > "$js_file"
        rm -f "$js_file.tmp"
      done
    fi
    cat >> "$dst/_headers" <<EOF

/rustdoc/crates/*
  Content-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; frame-src 'none'
EOF
  fi

  # Where to report a vulnerability (RFC 9116). The file is web/<tld>/.well-known/security.txt
  # and the copy above publishes it. Contact is the private channel named in xcr-core's
  # docs/SECURITY.md; Expires and Policy are fixed in that file, so this build must not rewrite it.
  sec="$dst/.well-known/security.txt"
  if [ "$site" = wallet ]; then
    canonical="https://wallet.xcr-credits.net/.well-known/security.txt"
  else
    canonical="https://xcr-credits.$site/.well-known/security.txt"
  fi
  if [ ! -f "$sec" ] || ! grep -qxF "Canonical: $canonical" "$sec"; then
    echo "web/$site: .well-known/security.txt must be present and contain Canonical: $canonical" >&2
    exit 1
  fi

  # xcr-credits.com's app-link files (.well-known/apple-app-site-association, assetlinks.json),
  # generated from web/com/src/well-known.conf. Each is left out, with a notice, until its input
  # (the Apple Team ID, the Android release key's fingerprint) is set; a malformed or
  # placeholder-looking input, or a hand-copied file, stops the build.
  if [ "$site" = com ]; then
    perl "$root/web/com/tools/well-known.pl" build "$dst"
    if [ -f "$dst/.well-known/apple-app-site-association" ]; then
      # Apple reads this file only as JSON, and it has no extension to say so.
      cat >> "$dst/_headers" <<EOF
/.well-known/apple-app-site-association
  Content-Type: application/json
EOF
    fi
  fi

  # Every internal link must resolve inside the built site, the way a browser resolves it on the
  # live domain: relative to the page's URL, with ".." stopping at the site root (so the
  # "../shared/" the pages use in the repository becomes /shared/). Raw `cargo doc` HTML under
  # `rustdoc/crates/` is pruned here (its own `help.html`/`settings.html` carry `javascript:` links
  # and ~15k crate pages), while `rustdoc/index.html` and `maps/index.html` are link-checked in full
  # so every crate root and map target is verified on disk.
  missing=0
  while IFS= read -r -d '' page; do
    urldir="/$(dirname "${page#"$dst"/}")"
    while IFS= read -r ref; do
      case "$ref" in
        http:*|https:*|mailto:*|data:*|\#*|"") continue ;;
      esac
      path="${ref%%[#?]*}"
      [ -z "$path" ] && continue
      if [ "${path#/}" != "$path" ]; then url="$path"; else url="$urldir/$path"; fi
      target="$dst$(realpath -m -s "$url")"
      [ -d "$target" ] && target="$target/index.html"
      if [ ! -e "$target" ]; then
        echo "  $site: ${page#$dst/} links to missing $ref" >&2
        missing=1
      fi
    done < <(grep -oE '[[:space:]](href|src)="[^"]*"' "$page" | sed -E 's/^[[:space:]](href|src)="//; s/"$//')
  done < <(find "$dst" \( -path "$dst/rustdoc/crates" \) -prune -o -name '*.html' -print0)
  if [ "$missing" -ne 0 ]; then
    echo "web/$site has broken links; fix them before deploying" >&2
    exit 1
  fi

  # Strict zero-third-party-script / zero-inline-code CSP regression gate across every built page
  # outside raw `cargo doc` output (`rustdoc/crates/*`). Fails the build immediately if any
  # inline <script>, <style>, style= attribute, on*= event handler, external script/stylesheet,
  # or unsafe JS sink (eval / new Function / document.write / .innerHTML =) is introduced.
  csp_fail=0
  if awk '/^\/\*$/{in_root=1; next} /^$/{in_root=0} in_root {print}' "$dst/_headers" | grep -qE "'unsafe-inline'|'unsafe-eval'"; then
    echo "  $site: root _headers CSP must never allow unsafe-inline or unsafe-eval" >&2
    csp_fail=1
  fi
  while IFS= read -r -d '' page; do
    if grep -qE '<style\b|[[:space:]]style=|[[:space:]]on(click|load|error|change|input|submit|focus|blur|keydown|keyup)=|<script[^>]*>[^<]|<(script|link[^>]+rel="stylesheet")[^>]+(src|href)="https?://' "$page"; then
      echo "  $site: ${page#$dst/} violates strict zero-inline / zero-third-party CSP policy" >&2
      csp_fail=1
    fi
  done < <(find "$dst" \( -path "$dst/rustdoc/crates" \) -prune -o -name '*.html' -print0)
  while IFS= read -r -d '' js; do
    if grep -qE '\beval\(|new Function\(|document\.write\(|\.innerHTML[[:space:]]*=' "$js"; then
      echo "  $site: ${js#$dst/} uses a forbidden dynamic code/HTML sink" >&2
      csp_fail=1
    fi
  done < <(find "$dst" \( -path "$dst/rustdoc/crates" \) -prune -o -name '*.js' -print0)
  if [ "$csp_fail" -ne 0 ]; then
    echo "web/$site failed strict CSP / zero-inline security check; aborting build" >&2
    exit 1
  fi

  count=$(find "$dst" -type f | wc -l | tr -d ' ')
  size=$(du -sh "$dst" | cut -f1)
  echo "built target/sites/$site: $count files, $size"
done
