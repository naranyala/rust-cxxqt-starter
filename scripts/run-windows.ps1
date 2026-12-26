<#
.SYNOPSIS
    Build and run the Windows Qt/CXX-Qt GUI with automatic toolchain and Qt setup.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File scripts/run-windows.ps1
.EXAMPLE
    powershell -ExecutionPolicy Bypass -File scripts/run-windows.ps1 -QmakePath "C:\Qt\6.8.3\msvc2022_64\bin\qmake.exe"
.EXAMPLE
    powershell -ExecutionPolicy Bypass -File scripts/run-windows.ps1 -CargoArgs "build --release --locked"
#>
param(
    [string]$QmakePath = $env:QMAKE,
    [string]$CargoArgs = "run --locked --bin rust_cxxqt_starter",
    [switch]$SkipMsvcEnv
)

$ErrorActionPreference = "Stop"
$ProjectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

function Write-Step([string]$Message) {
    Write-Host "==> $Message"
}

function Write-WarnLine([string]$Message) {
    Write-Host "WARNING: $Message" -ForegroundColor Yellow
}

function Split-CargoArgs([string]$ArgString) {
    # Quote-aware splitter for simple argument strings like `build --release`.
    $tokens = @()
    $current = ""
    $inQuotes = $false
    foreach ($ch in $ArgString.ToCharArray()) {
        if ($ch -eq '"') {
            $inQuotes = -not $inQuotes
            continue
        }
        if (($ch -eq ' ' -or $ch -eq "`t") -and -not $inQuotes) {
            if ($current.Length -gt 0) { $tokens += $current; $current = "" }
            continue
        }
        $current += $ch
    }
    if ($current.Length -gt 0) { $tokens += $current }
    return $tokens
}

function Test-RustToolchain {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -or
        -not (Get-Command rustc -ErrorAction SilentlyContinue)) {
        Write-Host "Rust toolchain (cargo/rustc) was not found on PATH." -ForegroundColor Red
        Write-Host "Install it from https://rustup.rs and retry."
        exit 1
    }

    $rustHost = (& rustc -vV | Where-Object { $_ -match '^host:' }) -replace '^host:\s*', ''
    if ($rustHost -and $rustHost -notmatch 'windows-msvc$') {
        Write-WarnLine "Rust host is '$rustHost'; an MSVC Qt kit needs the windows-msvc toolchain."
        Write-WarnLine "Switch with: rustup default stable-x86_64-pc-windows-msvc"
    }
}

function Initialize-MsvcEnvironment {
    if ((Get-Command cl.exe -ErrorAction SilentlyContinue) -and $env:PATH -match '\\VC\\Tools\\MSVC\\') {
        return
    }

    $vswhere = "C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe"
    $vcvars = $null
    if (Test-Path -LiteralPath $vswhere) {
        $vcvars = & $vswhere -latest -products * `
            -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 `
            -find VC\Auxiliary\Build\vcvars64.bat 2>$null | Select-Object -First 1
    }
    if (-not $vcvars) {
        Write-WarnLine "MSVC vcvars64.bat not found; C++ compilation may fail."
        Write-WarnLine "Install the 'Desktop development with C++' workload in Visual Studio Build Tools."
        return
    }

    Write-Step "Loading MSVC environment: $vcvars"
    $envDump = & cmd.exe /c "call `"$vcvars`" >nul 2>&1 && set"
    if ($LASTEXITCODE -ne 0) {
        Write-WarnLine "Failed to load vcvars64.bat; continuing with current environment."
        return
    }
    foreach ($line in $envDump) {
        if ($line -notmatch '^([^=]+)=(.*)$') { continue }
        $name = $Matches[1]
        if ($name.StartsWith('=')) { continue }
        Set-Item -Path "Env:$name" -Value $Matches[2]
    }
}

function Find-Qmake {
    param([string]$Hint, [string]$Root)

    $candidates = New-Object 'System.Collections.Generic.List[string]'

    if ($Hint -and (Test-Path -LiteralPath $Hint)) {
        $item = Get-Item -LiteralPath $Hint
        if ($item.PSIsContainer) {
            $candidates.Add((Join-Path $item.FullName "qmake.exe"))
        } else {
            $candidates.Add($item.FullName)
        }
    }

    $pathQmake = Get-Command qmake -ErrorAction SilentlyContinue
    if ($pathQmake) { $candidates.Add($pathQmake.Source) }

    # Local kits installed by requirements-install.bat or placed under ./.qt.
    foreach ($relativeRoot in @(".qt", "target\qt")) {
        $dir = Join-Path $Root $relativeRoot
        if (Test-Path -LiteralPath $dir) {
            Get-ChildItem -LiteralPath $dir -Recurse -Filter "qmake.exe" -ErrorAction SilentlyContinue |
                Where-Object { $_.FullName -match '\\bin\\qmake\.exe$' } |
                ForEach-Object { $candidates.Add($_.FullName) }
        }
    }

    # Standard Windows install locations.
    foreach ($systemRoot in @("C:\Qt", "C:\Program Files\Qt")) {
        if (Test-Path -LiteralPath $systemRoot) {
            Get-ChildItem -LiteralPath $systemRoot -Recurse -Filter "qmake.exe" -ErrorAction SilentlyContinue |
                Where-Object { $_.FullName -match '\\bin\\qmake\.exe$' } |
                ForEach-Object { $candidates.Add($_.FullName) }
        }
    }

    $unique = $candidates |
        Where-Object { $_ -and (Test-Path -LiteralPath $_) } |
        Select-Object -Unique

    # Prefer Qt 6 MSVC kits, then any Qt 6, then anything else.
    $preferred = $unique | Where-Object { $_ -match '\\6\.' -and $_ -match 'msvc' } | Select-Object -First 1
    if ($preferred) { return $preferred }
    $qt6 = $unique | Where-Object { $_ -match '\\6\.' } | Select-Object -First 1
    if ($qt6) { return $qt6 }
    return ($unique | Select-Object -First 1)
}

function Set-QtEnvironment {
    param([string]$Qmake)

    $env:QMAKE = $Qmake
    $qtBin = Split-Path -Parent $Qmake
    $qtRoot = Split-Path -Parent $qtBin

    if (($env:PATH -split ';') -notcontains $qtBin) {
        $env:PATH = "$qtBin;$env:PATH"
    }

    $paths = @{
        QT_PLUGIN_PATH   = "plugins"
        QML_IMPORT_PATH  = "qml"
        QML2_IMPORT_PATH = "qml"
    }
    foreach ($key in $paths.Keys) {
        $dir = Join-Path $qtRoot $paths[$key]
        if (Test-Path -LiteralPath $dir) {
            Set-Item -Path "Env:$key" -Value $dir
        }
    }

    # Some Windows images keep the Universal CRT API-set DLLs only in
    # System32\downlevel; MSVC-built Qt binaries need them at launch.
    $ucrtSystem = Join-Path $env:WINDIR "System32\api-ms-win-crt-locale-l1-1-0.dll"
    $ucrtDownlevel = Join-Path $env:WINDIR "System32\downlevel\api-ms-win-crt-locale-l1-1-0.dll"
    if (-not (Test-Path -LiteralPath $ucrtSystem) -and (Test-Path -LiteralPath $ucrtDownlevel)) {
        $downlevelDir = Split-Path -Parent $ucrtDownlevel
        if (($env:PATH -split ';') -notcontains $downlevelDir) {
            $env:PATH = "$downlevelDir;$env:PATH"
            Write-Step "Added Universal CRT downlevel directory to PATH: $downlevelDir"
        }
    }

    try {
        $qtVersion = (& $Qmake -query QT_VERSION 2>$null)
        if ($qtVersion -match '^(\d+)\.') {
            $env:QT_VERSION_MAJOR = $Matches[1]
        }
    } catch {
        # Version detection is advisory only.
    }
}

Set-Location -LiteralPath $ProjectRoot
$argList = @(Split-CargoArgs $CargoArgs)
Test-RustToolchain

if (-not $SkipMsvcEnv) {
    Initialize-MsvcEnvironment
}

$qmake = Find-Qmake -Hint $QmakePath -Root $ProjectRoot
if (-not $qmake) {
    Write-Host "Qt/qmake was not found." -ForegroundColor Red
    Write-Host @'

Install Qt 6 with Qt Quick/QML (MSVC 64-bit), then either:
  - run requirements-install.bat to download a project-local Qt 6.8.3 kit,
  - add qmake to PATH,
  - pass -QmakePath "C:\Qt\6.8.3\msvc2022_64\bin\qmake.exe", or
  - set the QMAKE environment variable.

Check your environment:
  powershell -ExecutionPolicy Bypass -File scripts/doctor-windows.ps1
'@ -ForegroundColor Red
    exit 1
}

Set-QtEnvironment -Qmake $qmake
Write-Step "Using QMAKE: $env:QMAKE"
if ($env:QT_VERSION_MAJOR) {
    Write-Step "Detected QT_VERSION_MAJOR: $env:QT_VERSION_MAJOR"
}
Write-Step "Running: cargo $($argList -join ' ')"

& cargo @argList
exit $LASTEXITCODE
