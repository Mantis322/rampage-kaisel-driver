# dist\Kaisel-Setup-<version>.exe (needs Inno Setup 6)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
cargo build --release
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
$iscc = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 not found.' }
& $iscc /Qp "/DVersion=$version" packaging\windows.iss
exit $LASTEXITCODE
