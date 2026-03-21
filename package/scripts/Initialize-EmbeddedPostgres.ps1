param(
    [string]$DeployRoot = (Join-Path (Split-Path -Parent $PSScriptRoot) "deploy\\CyberManager")
)

. (Join-Path $PSScriptRoot "Package-Helpers.ps1")

$configPath = Join-Path $DeployRoot "config\\cybermanager.conf"
$config = Read-KeyValueConfig -Path $configPath

$runtimeRoot = Join-Path $DeployRoot "runtime\\postgres"
$binRoot = Join-Path $runtimeRoot "bin"
$dataRoot = Join-Path $DeployRoot "data\\postgres"
$logsRoot = Join-Path $DeployRoot "logs"
$logPath = Join-Path $logsRoot "postgres.log"

Ensure-Directory -Path $logsRoot

$initdb = Join-Path $binRoot "initdb.exe"
$pgCtl = Join-Path $binRoot "pg_ctl.exe"
$pgIsReady = Join-Path $binRoot "pg_isready.exe"
$psql = Join-Path $binRoot "psql.exe"
$createDb = Join-Path $binRoot "createdb.exe"

Assert-FileExists -Path $initdb -Message "PostgreSQL embarque incomplet: initdb.exe manquant."
Assert-FileExists -Path $pgCtl -Message "PostgreSQL embarque incomplet: pg_ctl.exe manquant."
Assert-FileExists -Path $pgIsReady -Message "PostgreSQL embarque incomplet: pg_isready.exe manquant."
Assert-FileExists -Path $psql -Message "PostgreSQL embarque incomplet: psql.exe manquant."
Assert-FileExists -Path $createDb -Message "PostgreSQL embarque incomplet: createdb.exe manquant."

$dbHost = $config["CYBERMANAGER_DATABASE_HOST"]
$dbPort = $config["CYBERMANAGER_DATABASE_PORT"]
$dbName = $config["CYBERMANAGER_DATABASE_NAME"]
$dbUser = $config["CYBERMANAGER_DATABASE_USER"]
$dbPassword = $config["CYBERMANAGER_DATABASE_PASSWORD"]

if ([string]::IsNullOrWhiteSpace($dbPort) -or [string]::IsNullOrWhiteSpace($dbName) -or [string]::IsNullOrWhiteSpace($dbUser) -or [string]::IsNullOrWhiteSpace($dbPassword)) {
    throw "Configuration PostgreSQL incomplete dans $configPath"
}

$env:PGHOST = if ([string]::IsNullOrWhiteSpace($dbHost)) { "127.0.0.1" } else { $dbHost }
$env:PGPORT = $dbPort
$env:PGUSER = $dbUser
$env:PGPASSWORD = $dbPassword

if (-not (Test-Path (Join-Path $dataRoot "PG_VERSION"))) {
    Ensure-Directory -Path (Split-Path -Parent $dataRoot)
    $passwordFile = Join-Path $env:TEMP "cybermanager-pg-pass.txt"
    Set-Content -Path $passwordFile -Value $dbPassword -NoNewline -Encoding ascii
    try {
        & $initdb -D $dataRoot --username=$dbUser --pwfile=$passwordFile -A scram-sha-256 -E UTF8 | Out-Null
        if ($LASTEXITCODE -ne 0) {
            throw "Initialisation PostgreSQL embarque impossible."
        }
    }
    finally {
        if (Test-Path $passwordFile) {
            Remove-Item $passwordFile -Force
        }
    }
}

& $pgCtl -D $dataRoot -l $logPath -o "-p $dbPort" start | Out-Null
if ($LASTEXITCODE -ne 0) {
    throw "Demarrage PostgreSQL embarque impossible."
}

for ($attempt = 0; $attempt -lt 20; $attempt++) {
    & $pgIsReady -h $env:PGHOST -p $env:PGPORT | Out-Null
    if ($LASTEXITCODE -eq 0) {
        break
    }
    Start-Sleep -Milliseconds 500
}

& $pgIsReady -h $env:PGHOST -p $env:PGPORT | Out-Null
if ($LASTEXITCODE -ne 0) {
    throw "PostgreSQL embarque ne repond pas apres demarrage."
}

$databaseExists = & $psql -d postgres -tAc "SELECT 1 FROM pg_database WHERE datname = '$dbName'"
if (-not ($databaseExists -match "1")) {
    & $createDb $dbName | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "Creation de la base $dbName impossible."
    }
}
