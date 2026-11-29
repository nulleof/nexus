$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '../app')
try {
    if (!(Test-Path -LiteralPath 'node_modules/.bin/tauri.cmd')) {
        npm.cmd ci
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    npm.cmd run tauri:build -- --target x86_64-pc-windows-msvc --bundles nsis
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
