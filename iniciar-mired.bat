@echo off
setlocal
title MiRed - iniciar
cd /d "%~dp0"

rem Comprobaciones previas: si falta algo, lo decimos claro en vez de fallar en silencio.
if not exist "%~dp0scripts\primer-arranque.ps1" (
  echo ERROR: falta scripts\primer-arranque.ps1 en "%~dp0"
  echo.
  echo  1. Descomprime el ZIP completo de la release en una carpeta.
  echo  2. No ejecutes este .bat desde dentro del ZIP sin descomprimir.
  echo  3. Vuelve a intentarlo desde la carpeta descomprimida.
  pause
  exit /b 1
)
if not exist "%~dp0mired.exe" if not exist "%~dp0target\release\mired.exe" (
  echo ERROR: falta mired.exe en "%~dp0"
  echo Descarga el ZIP completo de la release o compila con cargo build --release.
  pause
  exit /b 1
)
if not exist "%~dp0frontend\dist\index.html" (
  echo ERROR: falta frontend\dist\index.html en "%~dp0"
  echo Descarga el ZIP completo de la release, que ya incluye la interfaz compilada.
  pause
  exit /b 1
)

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\primer-arranque.ps1"
set "mired_rc=%errorlevel%"
if "%mired_rc%" neq "0" echo.
if "%mired_rc%" neq "0" echo MiRed termino con errores ^(codigo %mired_rc%^). Revisa los mensajes de arriba.
pause
exit /b %mired_rc%
