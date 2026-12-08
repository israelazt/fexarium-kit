# Everything that must be green before a commit: generated tokens, format, lints, tests (guards
# included), documentation and no personal data in what is tracked.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

function Invoke-Step($what, [scriptblock]$step) {
    & $step
    if ($LASTEXITCODE -ne 0) { Write-Host "FAILED: $what"; exit 1 }
}

if (Test-Path tools/tokens.py) { Invoke-Step 'tokens' { python tools/tokens.py --check } }
Invoke-Step 'format' { cargo fmt --all -- --check }
Invoke-Step 'clippy' { cargo clippy --workspace --all-targets --all-features -- -D warnings }
# Production code (not tests or examples) never unwraps: a failure is an error or a log.
Invoke-Step 'unwrap' { cargo clippy --workspace --lib --bins -- -D clippy::unwrap_used }
Invoke-Step 'tests' { cargo test --workspace --all-features }
$env:RUSTDOCFLAGS = '-D warnings'
Invoke-Step 'docs' { cargo doc --workspace --no-deps --all-features }

# Paths with a user folder, personal mail or the author's name. The public handle is fine.
# Third-party licence texts are kept verbatim, with the addresses of their authors.
$found = git grep -n -I -i -E 'users[\\/]+israel|@gmail\.|israel([^a]|$)' -- . ':!tools/check.ps1' ':!**/LICENSE-*.txt'
if ($found) { Write-Host 'FAILED: personal data in tracked files'; $found; exit 1 }
Write-Host 'ALL GREEN'
