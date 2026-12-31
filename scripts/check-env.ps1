# Checks every tool required by this project.
# Prints OK or MISSING for each tool, plus the fix command when missing.
# Exits 0 if everything is OK, or 1 if anything is missing.

$ErrorActionPreference = 'Continue'
$missing = 0

function Report-Ok {
    param([string]$Name, [string]$Version)
    Write-Host ("[OK]      {0,-28} {1}" -f $Name, $Version) -ForegroundColor Green
}

function Report-Missing {
    param([string]$Name, [string]$Fix)
    $script:missing++
    Write-Host ("[MISSING] {0,-28} Fix: {1}" -f $Name, $Fix) -ForegroundColor Red
}

# 1. Git
if (Get-Command git -ErrorAction SilentlyContinue) {
    $v = (& git --version 2>&1 | Select-Object -First 1)
    Report-Ok 'Git' $v
} else {
    Report-Missing 'Git' 'winget install --id Git.Git --exact'
}

# 2. Microsoft C++ Build Tools + Windows SDK
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vcPath = $null
if (Test-Path $vswhere) {
    $vcPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
}
$sdkLibRoot = "${env:ProgramFiles(x86)}\Windows Kits\10\Lib"
$sdkVer = $null
if (Test-Path $sdkLibRoot) {
    $sdkVer = Get-ChildItem $sdkLibRoot -Directory -ErrorAction SilentlyContinue |
        Where-Object { Test-Path (Join-Path $_.FullName 'um\x64\kernel32.lib') } |
        Sort-Object Name -Descending |
        Select-Object -First 1 -ExpandProperty Name
}
if ($vcPath -and $sdkVer) {
    $vcVer = (& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property catalog_productDisplayVersion 2>$null)
    Report-Ok 'MSVC Build Tools' "$vcVer ($vcPath)"
    Report-Ok 'Windows SDK' $sdkVer
} else {
    if (-not $vcPath) {
        Report-Missing 'MSVC Build Tools' 'winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --override "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"'
    } else {
        Report-Ok 'MSVC Build Tools' $vcPath
    }
    if (-not $sdkVer) {
        Report-Missing 'Windows SDK' 'Install "Windows 11 SDK" via Visual Studio Installer (included with VCTools --includeRecommended)'
    } else {
        Report-Ok 'Windows SDK' $sdkVer
    }
}

# 3. Rust stable (x86_64-pc-windows-msvc)
if (Get-Command rustc -ErrorAction SilentlyContinue) {
    $rv = (& rustc --version 2>&1 | Select-Object -First 1)
    $hostTriple = (& rustc -vV 2>&1 | Select-String '^host: ' | Select-Object -First 1)
    if ($hostTriple -match 'x86_64-pc-windows-msvc') {
        Report-Ok 'Rust (rustc)' "$rv [x86_64-pc-windows-msvc]"
    } else {
        Report-Missing 'Rust (msvc target)' 'rustup default stable-x86_64-pc-windows-msvc'
    }
} else {
    Report-Missing 'Rust (rustc)' 'winget install --id Rustlang.Rustup --exact'
}

# 4. Cargo
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    $cv = (& cargo --version 2>&1 | Select-Object -First 1)
    Report-Ok 'Cargo' $cv
} else {
    Report-Missing 'Cargo' 'winget install --id Rustlang.Rustup --exact'
}

# 5. rustfmt
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    $fmtLines = @(& cargo fmt --version 2>&1)
    if ($LASTEXITCODE -eq 0 -and $fmtLines.Count -gt 0) {
        Report-Ok 'rustfmt' ($fmtLines[0].ToString().Trim())
    } else {
        Report-Missing 'rustfmt' 'rustup component add rustfmt'
    }
} else {
    Report-Missing 'rustfmt' 'rustup component add rustfmt'
}

# 6. clippy
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    $clippyLines = @(& cargo clippy --version 2>&1)
    if ($LASTEXITCODE -eq 0 -and $clippyLines.Count -gt 0) {
        Report-Ok 'clippy' ($clippyLines[0].ToString().Trim())
    } else {
        Report-Missing 'clippy' 'rustup component add clippy'
    }
} else {
    Report-Missing 'clippy' 'rustup component add clippy'
}

# 7. libmpv (64-bit DLL + headers in %LOCALAPPDATA%\player-dev\mpv)
$mpvRoot = Join-Path $env:LOCALAPPDATA 'player-dev\mpv'
$libmpvDll = Join-Path $mpvRoot 'libmpv-2.dll'
$libmpvHeader = Join-Path $mpvRoot 'include\mpv\client.h'
if ((Test-Path $libmpvDll) -and (Test-Path $libmpvHeader)) {
    $sizeMB = [math]::Round((Get-Item $libmpvDll).Length / 1MB, 1)
    Report-Ok 'libmpv (DLL + headers)' "$libmpvDll ($sizeMB MB)"
} else {
    Report-Missing 'libmpv (DLL + headers)' "Download mpv-dev-lgpl-x86_64-*.7z from zhongfly/mpv-winbuild (linked on mpv.io/installation) and extract into $mpvRoot"
}

# 8. Plain mpv (same version, in %LOCALAPPDATA%\player-dev\mpv\reference)
$refMpv = Join-Path $mpvRoot 'reference\mpv.com'
if (-not (Test-Path $refMpv)) {
    $refMpv = Join-Path $mpvRoot 'reference\mpv.exe'
}
if (Test-Path $refMpv) {
    $mv = (& $refMpv --version 2>&1 | Select-Object -First 1)
    Report-Ok 'Plain mpv' "$mv ($refMpv)"
} elseif (Get-Command mpv -ErrorAction SilentlyContinue) {
    $mv = (& mpv --version 2>&1 | Select-Object -First 1)
    Report-Ok 'Plain mpv' "$mv (PATH)"
} else {
    Report-Missing 'Plain mpv' "Download mpv-x86_64-*.7z (same commit as libmpv) and extract into $(Join-Path $mpvRoot 'reference')"
}

# 9. FFmpeg
if (Get-Command ffmpeg -ErrorAction SilentlyContinue) {
    $fv = (& ffmpeg -version 2>&1 | Select-Object -First 1)
    Report-Ok 'FFmpeg' $fv
} else {
    Report-Missing 'FFmpeg' 'winget install --id Gyan.FFmpeg --exact'
}

Write-Host ''
if ($missing -gt 0) {
    Write-Host "Result: $missing item(s) missing." -ForegroundColor Red
    exit 1
} else {
    Write-Host 'Result: ALL OK.' -ForegroundColor Green
    exit 0
}
