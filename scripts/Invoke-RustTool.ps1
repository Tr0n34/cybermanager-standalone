param(
    [Parameter(Mandatory = $true)]
    [string]$CargoCommand
)

$ErrorActionPreference = "Stop"
$workspaceRoot = Split-Path -Parent $PSScriptRoot
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$vsDevCmdCandidates = @(
    (Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat"),
    "C:\BuildTools\Common7\Tools\VsDevCmd.bat"
)
$vsDevCmd = $vsDevCmdCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1

if (-not (Test-Path $cargoBin)) {
    throw "Cargo n'est pas disponible dans $cargoBin."
}

$env:Path = "$cargoBin;$env:Path"

if ($vsDevCmd) {
    $capturedEnvironment = cmd /c "`"$vsDevCmd`" -no_logo -arch=x64 -host_arch=x64 && set"

    foreach ($line in $capturedEnvironment) {
        if ($line -match "^(.*?)=(.*)$") {
            [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
        }
    }
}

Push-Location (Join-Path $workspaceRoot "src-tauri")
try {
    & cargo $CargoCommand
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }
}
finally {
    Pop-Location
}
