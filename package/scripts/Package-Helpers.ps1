Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Get-PackageRoot {
    return Split-Path -Parent $PSScriptRoot
}

function Get-DeployRoot {
    return Join-Path (Get-PackageRoot) "deploy\\CyberManager"
}

function Read-KeyValueConfig {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Path
    )

    if (-not (Test-Path $Path)) {
        throw "Fichier de configuration introuvable: $Path"
    }

    $values = @{}
    foreach ($line in Get-Content -Path $Path) {
        $trimmed = $line.Trim()
        if ([string]::IsNullOrWhiteSpace($trimmed) -or $trimmed.StartsWith("#")) {
            continue
        }

        $pair = $trimmed.Split("=", 2)
        if ($pair.Length -ne 2) {
            continue
        }

        $key = $pair[0].Trim()
        $value = $pair[1].Trim().Trim("'").Trim('"')
        $values[$key] = $value
    }

    return $values
}

function Ensure-Directory {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Path
    )

    if (-not (Test-Path $Path)) {
        New-Item -ItemType Directory -Path $Path | Out-Null
    }
}

function Assert-FileExists {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Path,
        [Parameter(Mandatory = $true)]
        [string]$Message
    )

    if (-not (Test-Path $Path)) {
        throw $Message
    }
}
