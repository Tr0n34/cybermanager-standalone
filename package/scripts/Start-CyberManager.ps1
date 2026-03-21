param(
    [string]$DeployRoot = (Join-Path (Split-Path -Parent $PSScriptRoot) "deploy\\CyberManager")
)

. (Join-Path $PSScriptRoot "Package-Helpers.ps1")

$appRoot = Join-Path $DeployRoot "app"
$configRoot = Join-Path $DeployRoot "config"
$exePath = Join-Path $appRoot "CyberManager.exe"

Assert-FileExists -Path $exePath -Message "Executable CyberManager introuvable dans $appRoot"
Assert-FileExists -Path (Join-Path $configRoot "cybermanager.conf") -Message "Configuration cybermanager.conf introuvable."
Assert-FileExists -Path (Join-Path $configRoot "errors.json") -Message "Catalogue errors.json introuvable."

& (Join-Path $PSScriptRoot "Initialize-EmbeddedPostgres.ps1") -DeployRoot $DeployRoot

Push-Location $DeployRoot
try {
    Start-Process -FilePath $exePath -WorkingDirectory $DeployRoot
}
finally {
    Pop-Location
}
