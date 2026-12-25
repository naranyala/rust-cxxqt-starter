@echo off
setlocal EnableExtensions
pushd "%~dp0" || exit /b 1

where cargo >nul 2>nul || goto :missing_cargo

set "QT_VERSION=6.8.3"
set "QT_KIT=%CD%\target\qt\%QT_VERSION%\msvc2022_64"
set "PYTHON_TOOLS=%CD%\target\qt-tools"
set "PYTHON="

rem Prefer an explicit PYTHON override, then a system Python with aqtinstall.
if defined PYTHON if exist "%PYTHON%" goto :have_python
py -3 -c "import aqtinstall" >nul 2>nul
if not errorlevel 1 set "PYTHON=py -3"
if defined PYTHON goto :have_python
python -c "import aqtinstall" >nul 2>nul
if not errorlevel 1 set "PYTHON=python"
if defined PYTHON goto :have_python

rem No usable Python/aqtinstall found: bootstrap a project-local embeddable Python.
set "PY_HOME=%PYTHON_TOOLS%\python"
set "PY_EXE=%PY_HOME%\python.exe"
if not exist "%PY_EXE%" goto :bootstrap_python
set "PYTHON=%PY_EXE%"
goto :have_python

:bootstrap_python
echo Bootstrapping a project-local Python for aqtinstall...
if not exist "%PYTHON_TOOLS%" mkdir "%PYTHON_TOOLS%"
if not exist "%PY_HOME%" mkdir "%PY_HOME%"
curl.exe -fL -o "%PYTHON_TOOLS%\python.zip" "https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip" || goto :fail
rem Windows bsdtar treats drive-letter paths as remote hosts; use relative paths.
call :extract_zip "%PYTHON_TOOLS%\python.zip" "python" || goto :fail
(echo python312.zip & echo . & echo Lib\site-packages & echo import site) > "%PY_HOME%\python312._pth"
curl.exe -fL -o "%PYTHON_TOOLS%\get-pip.py" "https://bootstrap.pypa.io/get-pip.py" || goto :fail
"%PY_EXE%" "%PYTHON_TOOLS%\get-pip.py" --quiet || goto :fail
"%PY_EXE%" -m pip install --quiet aqtinstall==3.3.0 || goto :fail
set "PYTHON=%PY_EXE%"

:have_python
if exist "%QT_KIT%\bin\qmake.exe" goto :fetch
echo Installing Qt %QT_VERSION% MSVC x64 into target\qt...
%PYTHON% -m aqt install-qt windows desktop %QT_VERSION% win64_msvc2022_64 --archives qtbase qtdeclarative -O "%CD%\target\qt" || goto :fail

:fetch
set "CARGO_NET_OFFLINE=false"
cargo fetch --locked || goto :fail
echo.
echo Dependencies are ready. Next, run:
echo   .\run.bat
popd
exit /b 0

:missing_cargo
echo Rust and Cargo are required. Install the Windows MSVC toolchain first.
goto :fail

:fail
echo Dependency setup failed.
popd
exit /b 1

:extract_zip
pushd "%~dp1" || exit /b 1
"%SystemRoot%\System32\tar.exe" -xf "%~nx1" -C "%~2" || (popd & exit /b 1)
popd
exit /b 0
