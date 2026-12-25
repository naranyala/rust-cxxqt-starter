@echo off
setlocal EnableExtensions
pushd "%~dp0" || exit /b 1

set "WIN_CMD=%CD%\scripts\run-windows.cmd"
set "WIN_PS1=%CD%\scripts\run-windows.ps1"

if not exist "%WIN_CMD%" (
  echo Missing Windows runner script: "%WIN_CMD%" 1>&2
  popd
  exit /b 1
)

set "QMAKE_HINT="
if defined QMAKE set "QMAKE_HINT=%QMAKE%"
if not defined QMAKE_HINT if defined QT_KIT set "QMAKE_HINT=%QT_KIT%\bin\qmake.exe"

if "%~1"=="" goto :no_args
set "FIRST=%~1"
if "%FIRST:~0,1%"=="-" goto :flags

rem Positional arguments (e.g. build --release, test) become CargoArgs.
call "%WIN_CMD%" -QmakePath "%QMAKE_HINT%" -CargoArgs "%*"
set "RESULT=%ERRORLEVEL%"
popd
exit /b %RESULT%

:flags
if defined QMAKE_HINT (
  call "%WIN_CMD%" -QmakePath "%QMAKE_HINT%" %*
) else (
  call "%WIN_CMD%" %*
)
set "RESULT=%ERRORLEVEL%"
popd
exit /b %RESULT%

:no_args
if defined QMAKE_HINT (
  call "%WIN_CMD%" -QmakePath "%QMAKE_HINT%"
) else (
  call "%WIN_CMD%"
)
set "RESULT=%ERRORLEVEL%"
popd
exit /b %RESULT%
