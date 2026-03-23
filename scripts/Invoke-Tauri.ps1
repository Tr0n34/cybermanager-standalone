param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("dev", "build")]
    [string]$TauriCommand
)

$ErrorActionPreference = "Stop"
$workspaceRoot = Split-Path -Parent $PSScriptRoot
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$vsDevCmdCandidates = @(
    (Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat"),
    "C:\BuildTools\Common7\Tools\VsDevCmd.bat"
)
$vsDevCmd = $vsDevCmdCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
$nodeRoot = Split-Path (Get-Command node).Source -Parent

$env:Path = "$cargoBin;$nodeRoot;$env:Path"

if ($vsDevCmd) {
    $capturedEnvironment = cmd /c "`"$vsDevCmd`" -no_logo -arch=x64 -host_arch=x64 && set"

    foreach ($line in $capturedEnvironment) {
        if ($line -match "^(.*?)=(.*)$") {
            [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
        }
    }
}

Push-Location $workspaceRoot
try {
    & .\node_modules\.bin\tauri $TauriCommand
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }
}
finally {
    Pop-Location
}
