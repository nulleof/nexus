$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '../app')
try {
    if (!(Test-Path -LiteralPath 'node_modules/.bin/tauri.cmd')) {
        npm.cmd ci
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    npm.cmd run tauri:dev
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
