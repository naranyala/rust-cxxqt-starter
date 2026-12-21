@echo off
setlocal
pushd "%~dp0" || exit /b 1

where cargo >nul 2>nul || goto :missing_cargo
where cmake >nul 2>nul
if errorlevel 1 (
    set "PATH=C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;%PATH%"
)
where cmake >nul 2>nul || goto :missing_cmake

if defined QT_KIT goto :check_qt
if defined CMAKE_PREFIX_PATH set "QT_KIT=%CMAKE_PREFIX_PATH%"
if not defined QT_KIT set "QT_KIT=%CD%\target\qt\6.8.3\msvc2022_64"

:check_qt
if not exist "%QT_KIT%\lib\cmake\Qt6\Qt6Config.cmake" goto :missing_qt
set "CMAKE_PREFIX_PATH=%QT_KIT%"
set "PATH=%QT_KIT%\bin;%PATH%"

rem Cargo rebuilds changed sources before launching the main desktop app.
cargo run --locked --bin monograph_rust_qt -- %*
set "RESULT=%ERRORLEVEL%"
popd
exit /b %RESULT%

:missing_cargo
echo Cargo was not found. Install the Rust MSVC toolchain first.
goto :fail
:missing_cmake
echo CMake was not found. Install it or add it to PATH.
goto :fail
:missing_qt
echo Qt 6 MSVC x64 was not found at "%QT_KIT%".
echo Run requirements-install.bat or set QT_KIT to your Qt kit directory.
goto :fail
:fail
popd
exit /b 1
