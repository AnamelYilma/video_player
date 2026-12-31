# Builds the release exe and target\installer\SunPlayerSetup.exe. Needs Inno Setup 6.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 not found. Install it: winget install JRSoftware.InnoSetup" }
Push-Location $root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    & $iscc /Qp "installer\sun-player.iss"
    if ($LASTEXITCODE -ne 0) { throw "installer build failed" }
} finally { Pop-Location }
Get-Item "$root\target\installer\SunPlayerSetup.exe" | Select-Object FullName, Length
