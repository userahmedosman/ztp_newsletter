Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

# Check dependencies
if (-not (Get-Command psql -ErrorAction SilentlyContinue)) {
  Write-Error "Error: psql is not installed."
  exit 1
}

if (-not (Get-Command sqlx -ErrorAction SilentlyContinue)) {
  Write-Error "Error: sqlx is not installed. Use:`ncargo install --version='~0.7' sqlx-cli --no-default-features --features rustls,postgres"
  exit 1
}

# Read configuration from environment or fall back to defaults
$DbUser     = if ($env:POSTGRES_USER)     { $env:POSTGRES_USER }     else { "postgres" }
$DbPassword = if ($env:POSTGRES_PASSWORD) { $env:POSTGRES_PASSWORD } else { "password" }
$DbName     = if ($env:POSTGRES_DB)       { $env:POSTGRES_DB }       else { "newsletter" }
$DbPort     = if ($env:POSTGRES_PORT)     { $env:POSTGRES_PORT }     else { "5432" }
$DbHost = if ($env:POSTGRES_HOST) { $env:POSTGRES_HOST } else { "127.0.0.1" }

# Launch postgres using Docker (unless SKIP_DOCKER is set)
if (-not $env:SKIP_DOCKER) {
  docker run `
      -e "POSTGRES_USER=$DbUser" `
      -e "POSTGRES_PASSWORD=$DbPassword" `
      -e "POSTGRES_DB=$DbName" `
      -p "${DbPort}:5432" `
      -d postgres `
      postgres -N 1000
}

# Keep pinging Postgres until it's ready to accept commands
$env:PGPASSWORD = $DbPassword
while ($true) {
    $ready = $false
    try {
        $prevEap = $ErrorActionPreference
        $ErrorActionPreference = "Continue"
        & psql -h $DbHost -U $DbUser -p $DbPort -d "postgres" -c "\q" *> $null
        $code = $LASTEXITCODE
        $ErrorActionPreference = $prevEap
        if ($code -eq 0) { $ready = $true }
    } catch {
        $ErrorActionPreference = $prevEap
        $ready = $false
    }
    if ($ready) { break }
    [Console]::Error.WriteLine("Postgres is still unavailable - sleeping")
    Start-Sleep -Seconds 1
}

[Console]::Error.WriteLine("Postgres is up and running on port $DbPort - running migrations now!")

$env:DATABASE_URL = "postgres://${DbUser}:${DbPassword}@${DbHost}:${DbPort}/${DbName}"
sqlx database create
sqlx migrate run

[Console]::Error.WriteLine("Postgres has been migrated, ready to go!")