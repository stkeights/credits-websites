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

<#
.SYNOPSIS
    Generates `cargo doc --no-deps` across all 10 Credits (XCR) Rust repositories
    and stages the HTML output into `web/dev/rustdoc/crates/<repo>/`.

.DESCRIPTION
    Windows PowerShell 5.1 + Visual Studio 2022 MSVC (`vcvars64.bat`) generator for
    xcr-credits.dev/rustdoc/. Uses stable Rust only (no `-Z` flags, no private items)
    so the output stays compact and within Cloudflare Workers' 20,000-file asset limit.

    Usage:
      .\scripts\build-rustdoc.ps1
      .\scripts\build-rustdoc.ps1 -Repos xcr-protocol,xcr-keys
      .\scripts\build-rustdoc.ps1 -WorkspaceRoot D:\-XCR
#>
[CmdletBinding()]
param(
    [string]$WorkspaceRoot = (Split-Path -Parent (Split-Path -Parent $PSScriptRoot)),
    [string[]]$Repos = @(
        'xcr-protocol',
        'xcr-core',
        'xcr-console',
        'xcr-keys',
        'xcr-ui',
        'xcr-desktop',
        'xcr-mobile',
        'xcr-gateway',
        'xcr-web-wallet',
        'xcr-explorer'
    ),
    [string]$VcvarsPath = 'C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat',
    [switch]$OnlineFallback
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$siteRoot = Split-Path -Parent $PSScriptRoot
$rustdocRoot = Join-Path $siteRoot 'web\dev\rustdoc'
$cratesOutRoot = Join-Path $rustdocRoot 'crates'
New-Item -ItemType Directory -Force -Path $cratesOutRoot | Out-Null

$rustcVersion = (& rustc --version).Trim()
Write-Host "Credits rustdoc generator ($rustcVersion)"
Write-Host "Workspace root: $WorkspaceRoot"
Write-Host "Output root:    $cratesOutRoot"
Write-Host ""

function Escape-Html([string]$Text) {
    if ($null -eq $Text) { return '' }
    return $Text.Replace('&', '&amp;').Replace('<', '&lt;').Replace('>', '&gt;').Replace('"', '&quot;')
}

function Apply-RustdocTheme {
    param([string]$RepoOutDir)
    $staticDir = Join-Path $RepoOutDir 'static.files'
    if (-not (Test-Path $staticDir)) { return }

    $themeCssPath = Join-Path $rustdocRoot 'rustdoc-theme.css'
    $themeJsPath = Join-Path $rustdocRoot 'rustdoc-theme.js'
    $utf8NoBom = [System.Text.UTF8Encoding]::new($false)

    if (Test-Path $themeCssPath) {
        $themeCss = ([System.IO.File]::ReadAllText($themeCssPath, $utf8NoBom)).Trim()
        foreach ($cssFile in (Get-ChildItem -Path $staticDir -Filter 'rustdoc-*.css' -File)) {
            $raw = [System.IO.File]::ReadAllText($cssFile.FullName, $utf8NoBom)
            $cleaned = [regex]::Replace($raw, '(?s)\r?\n?/\* === XCR-RUSTDOC-THEME-BEGIN === \*/.*?/\* === XCR-RUSTDOC-THEME-END === \*/\r?\n?', '').TrimEnd()
            $out = "$cleaned`n/* === XCR-RUSTDOC-THEME-BEGIN === */`n$themeCss`n/* === XCR-RUSTDOC-THEME-END === */`n"
            [System.IO.File]::WriteAllText($cssFile.FullName, $out, $utf8NoBom)
        }
    }

    if (Test-Path $themeJsPath) {
        $themeJs = ([System.IO.File]::ReadAllText($themeJsPath, $utf8NoBom)).Trim()
        foreach ($jsFile in (Get-ChildItem -Path $staticDir -Filter 'storage-*.js' -File)) {
            $raw = [System.IO.File]::ReadAllText($jsFile.FullName, $utf8NoBom)
            $cleaned = [regex]::Replace($raw, '(?s)/\* === XCR-RUSTDOC-THEME-SYNC-BEGIN === \*/.*?/\* === XCR-RUSTDOC-THEME-SYNC-END === \*/\r?\n?', '').TrimStart("`r", "`n")
            $out = "/* === XCR-RUSTDOC-THEME-SYNC-BEGIN === */`n`"use strict`";`n$themeJs`n/* === XCR-RUSTDOC-THEME-SYNC-END === */`n$cleaned"
            [System.IO.File]::WriteAllText($jsFile.FullName, $out, $utf8NoBom)
        }
    }
}

function Write-RepoIndexHtml {
    param(
        [string]$RepoName,
        [string]$OutDir,
        [object[]]$Crates
    )
    $cards = New-Object System.Text.StringBuilder
    foreach ($c in $Crates) {
        $nameEsc = Escape-Html $c.name
        $verEsc = Escape-Html $c.version
        $identEsc = Escape-Html $c.ident
        $sumEsc = Escape-Html $c.summary
        $null = $cards.AppendLine("      <a class=`"crate-card`" href=`"$identEsc/index.html`">")
        $null = $cards.AppendLine("        <div class=`"crate-card-head`"><span class=`"crate-name`">$nameEsc</span><span class=`"crate-ver`">v$verEsc</span></div>")
        $null = $cards.AppendLine("        <p class=`"crate-desc`">$sumEsc</p>")
        $null = $cards.AppendLine("        <div class=`"crate-meta`"><span class=`"crate-ident`">$identEsc</span><span>API docs</span></div>")
        $null = $cards.AppendLine("      </a>")
    }
    $repoEsc = Escape-Html $RepoName
    $html = @"
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'self'; img-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; connect-src 'self'; object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'">
<meta name="referrer" content="no-referrer">
<meta name="color-scheme" content="light dark">
<title>$repoEsc · Rust API docs · Credits for developers</title>
<link rel="icon" href="../../../../shared/logo.svg" type="image/svg+xml">
<link rel="stylesheet" href="../../../../shared/credits.css">
<link rel="stylesheet" href="../../../assets/dev.css">
<link rel="stylesheet" href="../../rustdoc-index.css">
<script src="../../../../shared/theme.js"></script>
</head>
<body data-ambient="off">
<main class="repo-index-page">
  <a class="repo-index-back" href="../../index.html">&larr; All Credits Rust API docs</a>
  <h1><code>$repoEsc</code></h1>
  <p class="muted">Generated with <code>cargo doc --no-deps</code> ($($Crates.Count) documented crate$(if ($Crates.Count -ne 1) { 's' } else { '' })).</p>
  <div class="crate-grid">
$($cards.ToString().TrimEnd())
  </div>
</main>
</body>
</html>
"@
    [System.IO.File]::WriteAllText((Join-Path $OutDir 'index.html'), $html, [System.Text.UTF8Encoding]::new($false))
}

$manifestRepos = @()
$grandFiles = 0
$grandBytes = 0
$grandCrates = 0

$callerRustdocFlags = $env:RUSTDOCFLAGS
$callerTargetDir = $env:CARGO_TARGET_DIR

function Add-RemapFlag {
    param(
        [System.Collections.Generic.List[string]]$List,
        [string]$From,
        [string]$To
    )
    if ([string]::IsNullOrWhiteSpace($From) -or $From -match '\s') { return }
    $norm = $From.TrimEnd('\', '/')
    if ([string]::IsNullOrWhiteSpace($norm)) { return }
    $pair = "--remap-path-prefix=$norm=$To"
    if (-not $List.Contains($pair)) { $List.Add($pair) }
    if ($norm -match '^([A-Za-z]):(.*)$') {
        $drive = $Matches[1]
        $rest = $Matches[2]
        $altDrive = if ($drive -ceq $drive.ToUpperInvariant()) { $drive.ToLowerInvariant() } else { $drive.ToUpperInvariant() }
        $altPair = "--remap-path-prefix=${altDrive}:${rest}=$To"
        if (-not $List.Contains($altPair)) { $List.Add($altPair) }
    }
}

try {
foreach ($repo in $Repos) {
    $repoDir = Join-Path $WorkspaceRoot $repo
    $manifestPath = Join-Path $repoDir 'Cargo.toml'
    if (-not (Test-Path $manifestPath)) {
        throw "Missing repository manifest: $manifestPath"
    }

    Write-Host "=== Building $repo ==="
    $effectiveTargetDir = if (-not [string]::IsNullOrWhiteSpace($callerTargetDir)) {
        Join-Path $callerTargetDir $repo
    } else {
        Join-Path $repoDir 'target'
    }
    $docTargetDir = Join-Path $effectiveTargetDir 'doc'
    if (Test-Path $docTargetDir) {
        Remove-Item -Recurse -Force $docTargetDir
    }

    $flagParts = New-Object System.Collections.Generic.List[string]
    $baseFlags = if ($null -ne $callerRustdocFlags) { $callerRustdocFlags.Trim() } else { '' }
    if (-not [string]::IsNullOrWhiteSpace($baseFlags)) {
        $flagParts.Add($baseFlags)
    }
    if ($baseFlags -notmatch '(^|\s)-D\s*warnings(\s|$)') {
        $flagParts.Add('-D warnings')
    }
    if ($env:USERPROFILE) { Add-RemapFlag -List $flagParts -From $env:USERPROFILE -To '/user' }
    if ($env:CARGO_HOME) { Add-RemapFlag -List $flagParts -From $env:CARGO_HOME -To '/cargo' }
    Add-RemapFlag -List $flagParts -From $WorkspaceRoot -To '/xcr'
    Add-RemapFlag -List $flagParts -From $repoDir -To "/$repo"
    Add-RemapFlag -List $flagParts -From $effectiveTargetDir -To "/$repo/target"
    $env:RUSTDOCFLAGS = ($flagParts -join ' ').Trim()
    if (-not [string]::IsNullOrWhiteSpace($callerTargetDir)) {
        $env:CARGO_TARGET_DIR = $effectiveTargetDir
    } else {
        Remove-Item Env:\CARGO_TARGET_DIR -ErrorAction SilentlyContinue
    }

    $extraArgs = if ($repo -eq 'xcr-protocol') { '--workspace --all-features' } else { '--workspace' }
    $vcvarsPrefix = if (Test-Path $VcvarsPath) { "`"$VcvarsPath`" >nul && " } else { '' }
    $cmdOffline = "${vcvarsPrefix}cd /d `"$repoDir`" && cargo doc --no-deps $extraArgs --offline"
    & cmd /c $cmdOffline
    if ($LASTEXITCODE -ne 0) {
        if ($OnlineFallback) {
            Write-Warning "$repo offline build failed; retrying with CARGO_NET_GIT_FETCH_WITH_CLI=true"
            $cmdOnline = "${vcvarsPrefix}set `"CARGO_NET_GIT_FETCH_WITH_CLI=true`" && cd /d `"$repoDir`" && cargo doc --no-deps $extraArgs"
            & cmd /c $cmdOnline
            if ($LASTEXITCODE -ne 0) {
                throw "cargo doc failed for $repo (exit $LASTEXITCODE)"
            }
        } else {
            throw "cargo doc --offline failed for $repo (exit $LASTEXITCODE). Re-run with -OnlineFallback if git dependencies need fetching."
        }
    }

    $dstRepoDir = Join-Path $cratesOutRoot $repo
    if (Test-Path $dstRepoDir) {
        Remove-Item -Recurse -Force $dstRepoDir
    }
    New-Item -ItemType Directory -Force -Path $dstRepoDir | Out-Null

    $null = & robocopy $docTargetDir $dstRepoDir /E /XF .lock /NFL /NDL /NJH /NJS /NC /NS /NP
    if ($LASTEXITCODE -ge 8) {
        throw "robocopy failed for $repo (exit $LASTEXITCODE)"
    }

    $meta = & cargo metadata --manifest-path $manifestPath --no-deps --format-version 1 | ConvertFrom-Json
    $crateList = @()
    foreach ($pkg in $meta.packages) {
        $libTarget = $pkg.targets | Where-Object { $_.kind -contains 'lib' -or $_.kind -contains 'proc-macro' } | Select-Object -First 1
        if ($null -eq $libTarget) {
            $libTarget = $pkg.targets | Where-Object { $_.kind -contains 'bin' } | Select-Object -First 1
        }
        if ($null -eq $libTarget) { continue }
        $ident = $libTarget.name.Replace('-', '_')
        $crateIndex = Join-Path (Join-Path $dstRepoDir $ident) 'index.html'
        if (-not (Test-Path $crateIndex)) {
            throw "Expected rustdoc output not found: $crateIndex"
        }
        $crateList += [ordered]@{
            name    = $pkg.name
            version = $pkg.version
            ident   = $ident
            path    = "crates/$repo/$ident/index.html"
            summary = if ($pkg.description) { $pkg.description.Trim() } else { '' }
        }
    }

    Write-RepoIndexHtml -RepoName $repo -OutDir $dstRepoDir -Crates $crateList
    Apply-RustdocTheme -RepoOutDir $dstRepoDir

    $stagedFiles = Get-ChildItem -Path $dstRepoDir -Recurse -File
    $fileCount = $stagedFiles.Count
    $byteCount = ($stagedFiles | Measure-Object Length -Sum).Sum
    $mb = [math]::Round($byteCount / 1MB, 2)
    Write-Host ("  -> {0}: {1} crates, {2} files, {3} MB" -f $repo, $crateList.Count, $fileCount, $mb)

    $grandFiles += $fileCount
    $grandBytes += $byteCount
    $grandCrates += $crateList.Count

    $manifestRepos += [ordered]@{
        name        = $repo
        crate_count = $crateList.Count
        file_count  = $fileCount
        size_bytes  = [long]$byteCount
        crates      = $crateList
    }
}
} finally {
    if ($null -eq $callerRustdocFlags) {
        Remove-Item Env:\RUSTDOCFLAGS -ErrorAction SilentlyContinue
    } else {
        $env:RUSTDOCFLAGS = $callerRustdocFlags
    }
    if ($null -eq $callerTargetDir) {
        Remove-Item Env:\CARGO_TARGET_DIR -ErrorAction SilentlyContinue
    } else {
        $env:CARGO_TARGET_DIR = $callerTargetDir
    }
}

$manifest = [ordered]@{
    generated_at  = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    rustc_version = $rustcVersion
    total_repos   = $manifestRepos.Count
    total_crates  = $grandCrates
    total_files   = $grandFiles
    total_bytes   = [long]$grandBytes
    repos         = $manifestRepos
}

$manifestOut = Join-Path $rustdocRoot 'manifest.json'
$json = ($manifest | ConvertTo-Json -Depth 6).Replace("`r`n", "`n")
[System.IO.File]::WriteAllText($manifestOut, $json + "`n", [System.Text.UTF8Encoding]::new($false))

Write-Host ""
Write-Host ("Summary: {0} repos, {1} crates, {2} files, {3} MB" -f $manifestRepos.Count, $grandCrates, $grandFiles, [math]::Round($grandBytes / 1MB, 2))
if ($grandFiles -gt 19500) {
    Write-Warning "Staged rustdoc file count ($grandFiles) is close to Cloudflare Workers' 20,000-file asset cap!"
}
$LASTEXITCODE = 0
