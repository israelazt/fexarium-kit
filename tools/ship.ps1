# Commits what is staged, only if everything is green. Add files by name first.
# Usage: powershell -File tools/ship.ps1 -Message "type(scope): what changed" [-Push]
param(
    [Parameter(Mandatory = $true)][string]$Message,
    [switch]$Push
)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
& powershell -File tools/check.ps1
if ($LASTEXITCODE -ne 0) { Write-Error 'check failed: nothing committed'; exit 1 }
git commit -m $Message
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
if ($Push) { git push }
