@echo off
setlocal
pushd "%~dp0" || exit /b 1

where cargo >nul 2>nul || goto :missing_cargo
where cmake >nul 2>nul
if errorlevel 1 (
    set "PATH=C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;%PATH%"
)
where cmake >nul 2>nul || goto :missing_cmake

set "QT_KIT=%CD%\target\qt\6.8.3\msvc2022_64"
set "PYTHON=%CD%\target\qt-tools\venv\Scripts\python.exe"
if exist "%QT_KIT%\lib\cmake\Qt6\Qt6Config.cmake" goto :fetch
if exist "%PYTHON%" goto :install_qt

where py >nul 2>nul
if errorlevel 1 goto :use_python
py -3 -m venv "target\qt-tools\venv" || goto :fail
goto :install_qt

:use_python
where python >nul 2>nul || goto :missing_python
python -m venv "target\qt-tools\venv" || goto :fail

:install_qt
"%PYTHON%" -m pip install "aqtinstall==3.3.0" || goto :fail
"%PYTHON%" -m aqt install-qt windows desktop 6.8.3 win64_msvc2022_64 --archives qtbase qttools -O "%CD%\target\qt" || goto :fail

:fetch
set "CARGO_NET_OFFLINE=false"
cargo fetch --locked || goto :fail
echo.
echo Dependencies are ready. In PowerShell, run
echo $env:CMAKE_PREFIX_PATH = '%QT_KIT%'
echo $env:PATH = "$env:CMAKE_PREFIX_PATH\bin;$env:PATH"
echo cargo run
popd
exit /b 0

:missing_cargo
echo Rust and Cargo are required. Install the Windows MSVC Rust toolchain first.
goto :fail
:missing_cmake
echo CMake is required. Install CMake and add it to PATH.
goto :fail
:missing_python
echo Python 3 with venv is required to download Qt.
goto :fail
:fail
echo Dependency setup failed.
popd
exit /b 1
