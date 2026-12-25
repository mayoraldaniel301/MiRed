@echo off
setlocal
title MiRed - activar inicio automatico
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\inicio-automatico.ps1" -Activar
pause
