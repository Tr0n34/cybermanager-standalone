param(
    [switch]$IncludeDocker,
    [switch]$CheckOnly
)

$ErrorActionPreference = "Stop"

function Write-Step {
    param([string]$Message)
    Write-Host ""
    Write-Host "==> $Message" -ForegroundColor Cyan
}

function Test-Command {
    param([string]$Name)

    return $null -ne (Get-Command $Name -ErrorAction SilentlyContinue)
}

function Get-UserPathEntries {
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ([string]::IsNullOrWhiteSpace($userPath)) {
        return @()
    }

    return $userPath.Split(";") | Where-Object { -not [string]::IsNullOrWhiteSpace($_) }
}

function Add-UserPathEntry {
    param([string]$PathEntry)

    $entries = Get-UserPathEntries
    if ($entries -contains $PathEntry) {
        return
    }

    $updatedEntries = @($entries + $PathEntry)
    [Environment]::SetEnvironmentVariable("Path", ($updatedEntries -join ";"), "User")
    $env:Path = "$PathEntry;$env:Path"
}

function Install-WingetPackage {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Id,
        [string]$Override
    )

    $arguments = @(
        "install",
        "--id", $Id,
        "-e",
        "--accept-package-agreements",
        "--accept-source-agreements"
    )

    if ($Override) {
        $arguments += @("--override", $Override)
    }

    & winget @arguments
    if ($LASTEXITCODE -ne 0) {
        throw "L'installation du package winget '$Id' a echoue."
    }
}

function Ensure-Winget {
    if (-not (Test-Command "winget")) {
        throw "winget est requis pour installer les prerequis."
    }
}

function Ensure-RustToolchain {
    Write-Step "Verification de Rust"

    $cargoExe = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
    $rustcExe = Join-Path $env:USERPROFILE ".cargo\bin\rustc.exe"

    if (-not (Test-Path $cargoExe) -or -not (Test-Path $rustcExe)) {
        if ($CheckOnly) {
            throw "Rust n'est pas installe."
        }

        Write-Host "Installation de rustup et de la toolchain Rust..." -ForegroundColor Yellow
        Install-WingetPackage -Id "Rustlang.Rustup"
    }

    Add-UserPathEntry -PathEntry (Join-Path $env:USERPROFILE ".cargo\bin")

    & $cargoExe --version
    & $rustcExe --version
}

function Ensure-BuildTools {
    Write-Step "Verification des Build Tools C++"

    $vsDevCmdCandidates = @(
        (Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat"),
        "C:\BuildTools\Common7\Tools\VsDevCmd.bat"
    )
    $vsDevCmd = $vsDevCmdCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1

    if (-not $vsDevCmd) {
        if ($CheckOnly) {
            throw "Visual Studio Build Tools 2022 n'est pas installe."
        }

        Write-Host "Installation de Visual Studio Build Tools 2022..." -ForegroundColor Yellow
        Install-WingetPackage -Id "Microsoft.VisualStudio.2022.BuildTools" -Override "--quiet --wait --norestart --nocache --installPath C:\BuildTools --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
        $vsDevCmd = "C:\BuildTools\Common7\Tools\VsDevCmd.bat"
    }

    if (-not (Test-Path $vsDevCmd)) {
        throw "VsDevCmd.bat est introuvable apres installation."
    }

    Write-Host "Build Tools detectes: $vsDevCmd" -ForegroundColor Green
}

function Ensure-WebView2 {
    Write-Step "Verification de WebView2 Runtime"

    $webViewRegPath = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
    $installed = Test-Path $webViewRegPath

    if (-not $installed) {
        if ($CheckOnly) {
            throw "Microsoft Edge WebView2 Runtime n'est pas installe."
        }

        Write-Host "Installation de Microsoft Edge WebView2 Runtime..." -ForegroundColor Yellow
        Install-WingetPackage -Id "Microsoft.EdgeWebView2Runtime"
        $installed = Test-Path $webViewRegPath
    }

    if (-not $installed) {
        throw "WebView2 Runtime reste introuvable apres installation."
    }

    Write-Host "WebView2 Runtime detecte." -ForegroundColor Green
}

function Ensure-Node {
    Write-Step "Verification de Node.js et npm"

    if (-not (Test-Command "node")) {
        if ($CheckOnly) {
            throw "Node.js n'est pas installe."
        }

        Write-Host "Installation de Node.js LTS..." -ForegroundColor Yellow
        Install-WingetPackage -Id "OpenJS.NodeJS.LTS"
    }

    if (-not (Test-Command "npm")) {
        throw "npm est introuvable alors que Node.js semble installe."
    }

    $nodeVersion = (& node --version).Trim()
    $npmVersion = (& npm --version).Trim()
    $major = [int]($nodeVersion.TrimStart("v").Split(".")[0])

    Write-Host "node $nodeVersion" -ForegroundColor Green
    Write-Host "npm $npmVersion" -ForegroundColor Green

    if ($major % 2 -eq 1) {
        Write-Warning "La version Node.js detectee est impaire et non-LTS. Une version LTS est recommandee pour Tauri."
    }
}

function Ensure-Docker {
    Write-Step "Verification de Docker Desktop"

    if (Test-Command "docker") {
        & docker --version
        return
    }

    if ($CheckOnly) {
        throw "Docker Desktop n'est pas installe."
    }

    Write-Host "Installation de Docker Desktop..." -ForegroundColor Yellow
    Install-WingetPackage -Id "Docker.DockerDesktop"
    & docker --version
}

Ensure-Winget
Ensure-Node
Ensure-RustToolchain
Ensure-BuildTools
Ensure-WebView2

if ($IncludeDocker) {
    Ensure-Docker
}

Write-Step "Resume"
Write-Host "Les prerequis Windows pour le build Tauri sont installes ou verifies." -ForegroundColor Green
Write-Host "Redemarre le terminal pour recharger completement le PATH si necessaire." -ForegroundColor Yellow

if (-not $IncludeDocker) {
    Write-Host "Docker n'a pas ete installe. Relance avec -IncludeDocker si tu veux la base PostgreSQL locale via docker compose." -ForegroundColor Yellow
}
