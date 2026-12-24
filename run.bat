@echo off
setlocal EnableExtensions
pushd "%~dp0" || exit /b 1

rem Detect shell/environment hints (useful when invoked from Git Bash/CMD/PowerShell).
set "SCRIPT_SHELL=cmd"
if defined MSYSTEM set "SCRIPT_SHELL=msys"
if defined BASH_VERSION set "SCRIPT_SHELL=bash"

where cargo >nul 2>nul || goto :missing_cargo

rem Explicit QMAKE wins.
if defined QMAKE goto :use_qmake

rem Explicit or conventional QT_KIT.
if defined QT_KIT goto :check_qt
if exist "%CD%\target\qt\6.8.3\msvc2022_64\bin\qmake.exe" set "QT_KIT=%CD%\target\qt\6.8.3\msvc2022_64"
if defined QT_KIT goto :check_qt

rem Try qmake from PATH.
for /f "delims=" %%I in ('where qmake.exe 2^>nul') do (
  set "QMAKE=%%I"
  goto :use_qmake
)
for /f "delims=" %%I in ('where qmake 2^>nul') do (
  set "QMAKE=%%I"
  goto :use_qmake
)

rem Common Windows Qt kit location.
if exist "C:\Qt\6.8.3\msvc2022_64\bin\qmake.exe" (
  set "QMAKE=C:\Qt\6.8.3\msvc2022_64\bin\qmake.exe"
  goto :use_qmake
)

set "QT_KIT=%CD%\target\qt\6.8.3\msvc2022_64"

:check_qt
if exist "%QT_KIT%\bin\qmake.exe" (
  set "QMAKE=%QT_KIT%\bin\qmake.exe"
  goto :use_qmake
)
if exist "%QT_KIT%\bin\qmake" (
  set "QMAKE=%QT_KIT%\bin\qmake"
  goto :use_qmake
)
goto :missing_qt

:use_qmake
if not exist "%QMAKE%" goto :missing_qt
for %%I in ("%QMAKE%") do set "QT_BIN=%%~dpI"
if "%QT_BIN:~-1%"=="\" set "QT_BIN=%QT_BIN:~0,-1%"

rem Add Qt bin first so the right DLLs/qml modules are found.
set "PATH=%QT_BIN%;%PATH%"
if not defined QT_VERSION_MAJOR set "QT_VERSION_MAJOR=6"

echo Using shell: %SCRIPT_SHELL%
echo Using QMAKE: %QMAKE%
echo.

rem Cargo rebuilds changed sources before launching the main desktop app.
cargo run --locked --bin monograph_rust_qt -- %*
set "RESULT=%ERRORLEVEL%"
popd
exit /b %RESULT%

:missing_cargo
echo Cargo was not found. Install the Rust MSVC toolchain first.
goto :fail

:missing_qt
echo Qt 6 with QML/Quick was not found.
echo Looked for QMAKE/QT_KIT, local target\qt\6.8.3\msvc2022_64, PATH, and C:\Qt\6.8.3\msvc2022_64.
echo.
echo Fix options:
echo   1. Run requirements-install.bat to download a project-local Qt kit.
echo   2. Set QT_KIT to your Qt kit directory.
echo   3. Set QMAKE to the full path of qmake.exe.
goto :fail

:fail
popd
exit /b 1