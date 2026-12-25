@echo off
setlocal
title MiRed - desactivar inicio automatico
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\inicio-automatico.ps1" -Desactivar
pause
