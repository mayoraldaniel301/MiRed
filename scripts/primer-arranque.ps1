# MiRed - arranque normal (lo llama iniciar-mired.bat).
# Abre el panel en el navegador y deja el servidor en esta ventana.
$ErrorActionPreference = "Stop"
$root = if ($PSScriptRoot) { Split-Path $PSScriptRoot -Parent } else { (Get-Location).Path }
Set-Location $root

$exe = @((Join-Path $root "mired.exe"), (Join-Path $root "target\release\mired.exe")) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $exe) {
  Write-Host "ERROR: no encuentro mired.exe en $root" -ForegroundColor Red
  Write-Host "Descarga el ZIP completo de la release o compila con: cargo build --release"
  exit 1
}
if (-not (Test-Path (Join-Path $root "frontend\dist\index.html"))) {
  Write-Host "ERROR: falta frontend\dist\index.html en $root" -ForegroundColor Red
  Write-Host "Descomprime el ZIP completo de la release."
  exit 1
}

Write-Host "Arrancando MiRed... el panel se abrira solo en tu navegador." -ForegroundColor Cyan
& $exe --abrir
exit $LASTEXITCODE
