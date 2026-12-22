Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$DbUser     = if ($env:POSTGRES_USER)     { $env:POSTGRES_USER }     else { "postgres" }
$DbPassword = if ($env:POSTGRES_PASSWORD) { $env:POSTGRES_PASSWORD } else { "password" }
$DbName     = if ($env:POSTGRES_DB)       { $env:POSTGRES_DB }       else { "ztp_newsletter" }
$DbPort     = if ($env:POSTGRES_PORT)     { $env:POSTGRES_PORT }     else { "5432" }

Write-Host "Starting Postgres on port $DbPort (db=$DbName, user=$DbUser)..."

docker run `
  -e "POSTGRES_USER=$DbUser" `
  -e "POSTGRES_PASSWORD=$DbPassword" `
  -e "POSTGRES_DB=$DbName" `
  -p "${DbPort}:5432" `
  -d postgres `
  postgres -N 1000