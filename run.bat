@echo off
setlocal
pushd "%~dp0" || exit /b 1

where cargo >nul 2>nul || goto :missing_cargo

if defined QT_KIT goto :check_qt
if defined QMAKE goto :use_qmake
set "QT_KIT=%CD%\target\qt\6.8.3\msvc2022_64"

:check_qt
if not exist "%QT_KIT%\bin\qmake.exe" goto :missing_qt
set "QMAKE=%QT_KIT%\bin\qmake.exe"

:use_qmake
if not exist "%QMAKE%" goto :missing_qt
for %%I in ("%QMAKE%") do set "QT_BIN=%%~dpI"
set "PATH=%QT_BIN%;%PATH%"
set "QT_VERSION_MAJOR=6"

rem Cargo rebuilds changed sources before launching the main desktop app.
cargo run --locked --bin monograph_rust_qt -- %*
set "RESULT=%ERRORLEVEL%"
popd
exit /b %RESULT%

:missing_cargo
echo Cargo was not found. Install the Rust MSVC toolchain first.
goto :fail
:missing_qt
echo Qt 6 MSVC x64 with QML was not found at "%QT_KIT%".
echo Run requirements-install.bat or set QT_KIT to your Qt kit directory.
goto :fail
:fail
popd
exit /b 1
