<#
.SYNOPSIS
    Script complet de mise a jour, correction et verification pour VODKA AMD Pro (Windows).

.DESCRIPTION
    A placer dans scripts\update-amd-pro.ps1 (ou a lancer depuis la racine du depot).
    Execute dans l'ordre :
      1. Verification de l'environnement (Git, Node, pnpm, Rust/Cargo, DXC, NSIS).
      2. Mise a jour optionnelle du depot Git (fetch + pull --ff-only).
      3. Verification de coherence des versions (Cargo.toml, tauri.conf.json, package.json, CHANGELOG.md).
      4. Correction automatique des workflows GitHub Actions (.github/workflows/amd-pro-experimental.yml et check.yml).
      5. Suppression optionnelle de vodka-amd-pro-experimental-source.zip.
      6. Execution des tests (issue-logs.test.mjs, build-release.ps1, check.ps1 -Scope Full).
      7. Compilation optionnelle des paquets de release Windows.

.EXAMPLE
    .\scripts\update-amd-pro.ps1
    .\scripts\update-amd-pro.ps1 -PullLatest -BuildRelease -RemoveSourceZip
    .\scripts\update-amd-pro.ps1 -DryRun
#>

[CmdletBinding()]
param(
    [switch]$PullLatest,
    [switch]$SkipWorkflowFixes,
    [switch]$RemoveSourceZip,
    [switch]$SkipTests,
    [switch]$BuildRelease,
    [switch]$AutoInstallTools,
    [switch]$AllowDirty,
    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Write-Step {
    param([string]$Message)
    $ts = Get-Date -Format 'HH:mm:ss'
    Write-Host "[$ts] ==> $Message" -ForegroundColor Cyan
}

function Write-Ok {
    param([string]$Message)
    $ts = Get-Date -Format 'HH:mm:ss'
    Write-Host "[$ts] [OK] $Message" -ForegroundColor Green
}

function Write-Warn {
    param([string]$Message)
    $ts = Get-Date -Format 'HH:mm:ss'
    Write-Host "[$ts] [WARN] $Message" -ForegroundColor Yellow
}

function Invoke-Checked {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [string[]]$Arguments = @()
    )
    if ($DryRun) {
        Write-Host "  [DRY-RUN] $FilePath $($Arguments -join ' ')" -ForegroundColor DarkGray
        return
    }
    & $FilePath @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Commande en echec (code $LASTEXITCODE) : $FilePath $($Arguments -join ' ')"
    }
}

function Test-CommandExists {
    param([string]$Name)
    return [bool](Get-Command $Name -ErrorAction SilentlyContinue)
}

function Find-DxcPath {
    $cmd = Get-Command dxc.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }

    $candidates = @()
    if ($env:VULKAN_SDK) {
        $candidates += Join-Path $env:VULKAN_SDK 'Bin\dxc.exe'
    }
    $winKits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    if (Test-Path $winKits) {
        $candidates += Get-ChildItem -Path $winKits -Recurse -Filter 'dxc.exe' -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match '\\x64\\' } |
            Sort-Object FullName -Descending |
            Select-Object -ExpandProperty FullName
    }
    return ($candidates | Where-Object { Test-Path $_ } | Select-Object -First 1)
}

function Find-RepoRoot {
    param([string]$StartDir)
    $current = Resolve-Path $StartDir
    while ($true) {
        if ((Test-Path (Join-Path $current 'Cargo.toml')) -and (Test-Path (Join-Path $current 'scripts\check.ps1'))) {
            return $current.Path
        }
        $parent = Split-Path -Parent $current.Path
        if (-not $parent -or $parent -eq $current.Path) {
            throw "Racine du depot vodka-amd-pro-experimental introuvable depuis $StartDir."
        }
        $current = Resolve-Path $parent
    }
}

$RepoRoot = Find-RepoRoot -StartDir $PSScriptRoot
Set-Location $RepoRoot
Write-Step "Racine du depot : $RepoRoot"

# 1. Verification de l'etat Git
Write-Step "Verification de l'etat Git"
if (-not (Test-CommandExists 'git')) {
    throw "Git est requis et introuvable dans le PATH."
}

$gitStatus = @(git status --porcelain)
$isDirty = $gitStatus.Count -gt 0
if ($isDirty -and -not $AllowDirty -and -not $DryRun) {
    if ($PullLatest) {
        throw "Le depot contient des modifications locales. Validez-les, utilisez git stash ou passez -AllowDirty."
    }
    Write-Warn "Modifications locales detectees ($($gitStatus.Count) entree(s)). Continue car -PullLatest n'est pas active."
}

if ($PullLatest) {
    Write-Step "Mise a jour du depot Git (fetch + pull --ff-only)"
    Invoke-Checked -FilePath 'git' -Arguments @('fetch', '--all', '--prune')
    Invoke-Checked -FilePath 'git' -Arguments @('pull', '--ff-only')
    Write-Ok "Depot Git mis a jour."
}

# 2. Verification des outils requis
Write-Step "Verification des outils requis"
$missing = @()

foreach ($tool in @('node', 'rustc', 'cargo', 'rustup')) {
    if (-not (Test-CommandExists $tool)) {
        $missing += $tool
    }
}

if (-not (Test-CommandExists 'pnpm')) {
    if ($AutoInstallTools -and (Test-CommandExists 'npm')) {
        Write-Step "Installation de pnpm@11.21.0"
        Invoke-Checked -FilePath 'npm' -Arguments @('install', '--global', 'pnpm@11.21.0')
    } else {
        $missing += 'pnpm'
    }
}

$dxcPath = Find-DxcPath
if (-not $dxcPath) {
    Write-Warn "dxc.exe introuvable (requis pour la compilation complete des shaders et du release)."
    $missing += 'dxc.exe'
} else {
    Write-Ok "DXC detecte : $dxcPath"
}

if ($BuildRelease -and -not (Test-CommandExists 'makensis')) {
    if ($AutoInstallTools -and (Test-CommandExists 'choco')) {
        Write-Step "Installation de NSIS via Chocolatey"
        Invoke-Checked -FilePath 'choco' -Arguments @('install', 'nsis', '--yes', '--no-progress')
    } else {
        $missing += 'makensis'
    }
}

if ($missing.Count -gt 0) {
    $list = $missing -join ', '
    if ($DryRun) {
        Write-Warn "Outils manquants (ignore en -DryRun) : $list"
    } else {
        throw "Outils manquants : $list. Installez-les (ou utilisez -AutoInstallTools pour pnpm/nsis)."
    }
} else {
    Write-Ok "Tous les outils requis sont disponibles."
}

# 3. Verification de la toolchain Rust epinglee
if (Test-Path (Join-Path $RepoRoot 'rust-toolchain.toml')) {
    Write-Step "Verification de la toolchain Rust (rust-toolchain.toml)"
    Invoke-Checked -FilePath 'rustup' -Arguments @('show', 'active-toolchain')
}

# 4. Verification de coherence des versions
Write-Step "Verification de la coherence des versions du launcher et du CHANGELOG"
$cargoTomlPath = Join-Path $RepoRoot 'launcher\src-tauri\Cargo.toml'
$tauriConfPath = Join-Path $RepoRoot 'launcher\src-tauri\tauri.conf.json'
$packageJsonPath = Join-Path $RepoRoot 'launcher\package.json'
$changelogPath = Join-Path $RepoRoot 'CHANGELOG.md'

$cargoContent = Get-Content -Path $cargoTomlPath -Raw
if ($cargoContent -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    throw "Impossible de lire la version dans $cargoTomlPath."
}
$cargoVersion = $Matches[1]

$tauriVersion = (Get-Content -Path $tauriConfPath -Raw | ConvertFrom-Json).version
$packageVersion = (Get-Content -Path $packageJsonPath -Raw | ConvertFrom-Json).version
$changelogFirst = (Get-Content -Path $changelogPath | Where-Object { $_.Trim().Length -gt 0 } | Select-Object -First 1)
if ($changelogFirst -notmatch '(\d+\.\d+\.\d+)') {
    throw "Impossible de lire la version en tete de $changelogPath."
}
$changelogVersion = $Matches[1]

if (($cargoVersion -ne $tauriVersion) -or ($cargoVersion -ne $packageVersion) -or ($cargoVersion -ne $changelogVersion)) {
    throw "Incoherence de versions : Cargo.toml=$cargoVersion, tauri.conf.json=$tauriVersion, package.json=$packageVersion, CHANGELOG.md=$changelogVersion"
}
Write-Ok "Versions coherentes : $cargoVersion"

# 5. Correction automatique des workflows GitHub Actions
if (-not $SkipWorkflowFixes) {
    Write-Step "Correction des workflows GitHub Actions"

    $amdWorkflowPath = Join-Path $RepoRoot '.github\workflows\amd-pro-experimental.yml'
    $amdWorkflowContent = @'
name: AMD Pro experimental release

on:
  workflow_dispatch:

permissions:
  contents: write

concurrency:
  group: amd-pro-experimental-release-${{ github.ref }}
  cancel-in-progress: false

env:
  FORCE_JAVASCRIPT_ACTIONS_TO_NODE24: 'true'

jobs:
  build-and-publish:
    runs-on: windows-2025
    timeout-minutes: 90
    defaults:
      run:
        shell: powershell
    steps:
      - uses: actions/checkout@v4
        with:
          persist-credentials: false
      - uses: actions/setup-node@v4
        with:
          node-version: '24'
      - name: Verify Rust toolchain and DXC
        run: |
          rustup show active-toolchain
          if ($LASTEXITCODE -ne 0) { throw "Rust toolchain introuvable." }
          $dxc = Get-Command dxc.exe -ErrorAction SilentlyContinue
          if (-not $dxc) {
            $winKits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
            $found = Get-ChildItem -Path $winKits -Recurse -Filter 'dxc.exe' -ErrorAction SilentlyContinue |
              Where-Object { $_.FullName -match '\\x64\\' } |
              Sort-Object FullName -Descending |
              Select-Object -First 1
            if (-not $found) { throw "dxc.exe introuvable sur le runner." }
            $dxcDir = Split-Path -Parent $found.FullName
            "$( $dxcDir )" | Out-File -FilePath $env:GITHUB_PATH -Encoding utf8 -Append
            Write-Host "DXC ajoute au PATH : $dxcDir"
          }
      - name: Install pnpm
        run: npm install --global pnpm@11.21.0
      - name: Install NSIS
        run: choco install nsis --yes --no-progress
      - name: Check issue attachment handling offline
        run: node --test scripts/tests/issue-logs.test.mjs
      - name: Test release packaging
        run: .\scripts\tests\build-release.ps1
      - name: Run project checks
        run: .\scripts\check.ps1 -Scope Full
      - name: Build and verify Windows packages
        run: .\scripts\build-release.ps1
      - name: Publish prerelease
        env:
          GH_TOKEN: ${{ github.token }}
        run: |
          $tag = "amd-pro-experimental-$($env:GITHUB_SHA.Substring(0, 12))"
          $assets = @(
            'dist\vodka-win64.zip',
            'dist\VODKA-Setup.exe',
            'dist\SHA256SUMS.txt'
          )
          gh release view $tag --repo $env:GITHUB_REPOSITORY *> $null
          if ($LASTEXITCODE -eq 0) {
            Write-Host "Release $tag deja existante : mise a jour des fichiers."
            gh release upload $tag @assets --repo $env:GITHUB_REPOSITORY --clobber
          } else {
            gh release create $tag @assets `
              --repo $env:GITHUB_REPOSITORY `
              --prerelease `
              --title "VODKA AMD Pro - EXPERIMENTAL" `
              --notes-file README-AMD-PRO.md
          }
          if ($LASTEXITCODE -ne 0) { throw "Publication GitHub release en echec (code $LASTEXITCODE)." }
'@

    $checkWorkflowPath = Join-Path $RepoRoot '.github\workflows\check.yml'
    $checkWorkflowContent = @'
name: Windows checks

on:
  pull_request:
    paths-ignore:
      - '**/*.md'
      - '.github/ISSUE_TEMPLATE/**'
      - '.github/assets/**'
  workflow_dispatch:

permissions:
  contents: read

concurrency:
  group: windows-checks-${{ github.event.pull_request.number || github.ref }}
  cancel-in-progress: true

env:
  FORCE_JAVASCRIPT_ACTIONS_TO_NODE24: 'true'

jobs:
  check:
    runs-on: windows-2025
    timeout-minutes: 45
    defaults:
      run:
        shell: powershell
    steps:
      - uses: actions/checkout@v4
        with:
          persist-credentials: false
      - uses: actions/setup-node@v4
        with:
          node-version: '24'
      - name: Install pnpm
        run: npm install --global pnpm@11.21.0
      - name: Check issue attachment handling offline
        run: node --test scripts/tests/issue-logs.test.mjs
      - name: Check packaging with temporary release files
        run: .\scripts\tests\build-release.ps1
      - name: Check runtime and launcher
        run: .\scripts\check.ps1 -Scope Full
'@

    if ($DryRun) {
        Write-Host "  [DRY-RUN] Ecriture de $amdWorkflowPath" -ForegroundColor DarkGray
        Write-Host "  [DRY-RUN] Ecriture de $checkWorkflowPath" -ForegroundColor DarkGray
    } else {
        $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
        [System.IO.File]::WriteAllText($amdWorkflowPath, ($amdWorkflowContent -replace "`r?`n", "`n"), $utf8NoBom)
        [System.IO.File]::WriteAllText($checkWorkflowPath, ($checkWorkflowContent -replace "`r?`n", "`n"), $utf8NoBom)
        Write-Ok "Workflows mis a jour (amd-pro-experimental.yml et check.yml)."
    }
}

# 6. Suppression optionnelle de l'archive source suivie a la racine
$sourceZip = Join-Path $RepoRoot 'vodka-amd-pro-experimental-source.zip'
if ($RemoveSourceZip -and (Test-Path $sourceZip)) {
    Write-Step "Suppression de vodka-amd-pro-experimental-source.zip du suivi Git"
    Invoke-Checked -FilePath 'git' -Arguments @('rm', '-f', 'vodka-amd-pro-experimental-source.zip')
    Write-Ok "Archive source retiree."
} elseif (Test-Path $sourceZip) {
    Write-Warn "Archive vodka-amd-pro-experimental-source.zip presente a la racine (utilisez -RemoveSourceZip pour la retirer)."
}

# 7. Execution des tests complets
if (-not $SkipTests) {
    Write-Step "Execution des tests offline (issue-logs.test.mjs)"
    Invoke-Checked -FilePath 'node' -Arguments @('--test', 'scripts/tests/issue-logs.test.mjs')

    Write-Step "Test du packaging de release (scripts\tests\build-release.ps1)"
    Invoke-Checked -FilePath 'powershell' -Arguments @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', '.\scripts\tests\build-release.ps1')

    Write-Step "Verification complete du projet (scripts\check.ps1 -Scope Full)"
    Invoke-Checked -FilePath 'powershell' -Arguments @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', '.\scripts\check.ps1', '-Scope', 'Full')
    Write-Ok "Toutes les verifications ont reussi."
}

# 8. Compilation release optionnelle
if ($BuildRelease) {
    Write-Step "Compilation des paquets Windows (scripts\build-release.ps1)"
    $buildArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', '.\scripts\build-release.ps1')
    if ($AllowDirty -or -not $SkipWorkflowFixes -or $RemoveSourceZip) {
        $buildArgs += '-AllowDirty'
    }
    Invoke-Checked -FilePath 'powershell' -Arguments $buildArgs
    Write-Ok "Paquets Windows compiles dans dist\."
}

Write-Step "Resume des modifications locales"
if (-not $DryRun) {
    git status --short
}
Write-Ok "Script termine avec succes. Pour annuler les modifications avant commit : git restore .github/workflows/"
