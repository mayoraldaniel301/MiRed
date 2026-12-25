# MiRed - arranque en segundo plano, sin ventana (lo usa el inicio automatico con Windows).
# La salida se guarda en mired-servidor.log dentro de la carpeta de MiRed.
$root = if ($PSScriptRoot) { Split-Path $PSScriptRoot -Parent } else { (Get-Location).Path }
Set-Location $root

$exe = @((Join-Path $root "mired.exe"), (Join-Path $root "target\release\mired.exe")) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $exe) { exit 1 }
if (-not (Test-Path (Join-Path $root "frontend\dist\index.html"))) { exit 1 }

$log = Join-Path $root "mired-servidor.log"
& $exe --oculto *>> $log
