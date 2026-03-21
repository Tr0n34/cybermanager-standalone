param(
    [string]$PostgresSource,
    [switch]$Clean
)

. (Join-Path $PSScriptRoot "Package-Helpers.ps1")

$workspaceRoot = Split-Path -Parent (Get-PackageRoot)
$packageRoot = Get-PackageRoot
$deployRoot = Get-DeployRoot
$appRoot = Join-Path $deployRoot "app"
$configRoot = Join-Path $deployRoot "config"
$runtimeRoot = Join-Path $deployRoot "runtime"
$scriptsRoot = Join-Path $deployRoot "scripts"
$installersRoot = Join-Path $deployRoot "installers"

if ($Clean -and (Test-Path $deployRoot)) {
    Remove-Item -Path $deployRoot -Recurse -Force
}

Ensure-Directory -Path $appRoot
Ensure-Directory -Path $configRoot
Ensure-Directory -Path $runtimeRoot
Ensure-Directory -Path $scriptsRoot
Ensure-Directory -Path $installersRoot
Ensure-Directory -Path (Join-Path $deployRoot "data")
Ensure-Directory -Path (Join-Path $deployRoot "logs")

Push-Location $workspaceRoot
try {
    npm run tauri:build
    if ($LASTEXITCODE -ne 0) {
        throw "Build Tauri impossible."
    }
}
finally {
    Pop-Location
}

$releaseRoot = Join-Path $workspaceRoot "src-tauri\\target\\release"
$exe = Get-ChildItem -Path $releaseRoot -Filter "CyberManager*.exe" -File |
    Where-Object { $_.Name -notlike "*_nsis*" -and $_.Name -notlike "*_x64-setup*" } |
    Select-Object -First 1

if (-not $exe) {
    throw "Executable CyberManager non trouve dans $releaseRoot"
}

Copy-Item -Path $exe.FullName -Destination (Join-Path $appRoot "CyberManager.exe") -Force
Copy-Item -Path (Join-Path $packageRoot "config\\cybermanager.conf") -Destination $configRoot -Force
Copy-Item -Path (Join-Path $packageRoot "config\\errors.json") -Destination $configRoot -Force
Copy-Item -Path (Join-Path $packageRoot "scripts\\*.ps1") -Destination $scriptsRoot -Force

$embeddedRuntimeSource = if ($PostgresSource) { $PostgresSource } else { Join-Path $packageRoot "runtime\\postgres" }
$embeddedRuntimeTarget = Join-Path $runtimeRoot "postgres"
if (Test-Path $embeddedRuntimeSource) {
    Copy-Item -Path $embeddedRuntimeSource -Destination $embeddedRuntimeTarget -Recurse -Force
}

$bundleRoot = Join-Path $releaseRoot "bundle"
if (Test-Path $bundleRoot) {
    Get-ChildItem -Path $bundleRoot -Recurse -File | ForEach-Object {
        Copy-Item -Path $_.FullName -Destination (Join-Path $installersRoot $_.Name) -Force
    }
}

Write-Host "Package assemble dans $deployRoot"
