# MiRed - empaqueta dist\ y MiRed-windows-x64.zip para la release.
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\empaquetar.ps1
# Antes: npm run build (en frontend) y cargo build --release.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
Set-Location $root

$exe = Join-Path $root "target\release\mired.exe"
if (-not (Test-Path $exe)) { throw "Falta $exe. Ejecuta antes: cargo build --release" }
if (-not (Test-Path (Join-Path $root "frontend\dist\index.html"))) { throw "Falta frontend\dist. Ejecuta antes: npm run build en frontend" }

$dist = Join-Path $root "dist"
if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
New-Item -ItemType Directory $dist | Out-Null

Copy-Item $exe (Join-Path $dist "mired.exe")
foreach ($f in @("iniciar-mired.bat", "activar-inicio-automatico.bat", "desactivar-inicio-automatico.bat", "README.md", "LICENSE")) {
  Copy-Item (Join-Path $root $f) $dist
}
New-Item -ItemType Directory (Join-Path $dist "scripts") | Out-Null
foreach ($f in @("primer-arranque.ps1", "iniciar-oculto.ps1", "inicio-automatico.ps1")) {
  Copy-Item (Join-Path $root "scripts\$f") (Join-Path $dist "scripts")
}
New-Item -ItemType Directory -Force (Join-Path $dist "frontend") | Out-Null
Copy-Item -Recurse (Join-Path $root "frontend\dist") (Join-Path $dist "frontend\dist")

$requeridos = @(
  "mired.exe", "iniciar-mired.bat", "activar-inicio-automatico.bat", "desactivar-inicio-automatico.bat",
  "README.md", "LICENSE", "scripts\primer-arranque.ps1", "scripts\iniciar-oculto.ps1", "scripts\inicio-automatico.ps1",
  "frontend\dist\index.html", "frontend\dist\sw.js", "frontend\dist\manifest.webmanifest",
  "frontend\dist\icon-192.png", "frontend\dist\icon-512.png"
)
foreach ($r in $requeridos) {
  if (-not (Test-Path (Join-Path $dist $r))) { throw "Falta $r en el paquete" }
}

$zipPath = Join-Path $root "MiRed-windows-x64.zip"
if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
# tar (libarchive, incluido en Windows 10/11) escribe el ZIP con barras normales,
# compatible con cualquier descompresor. Compress-Archive usa barras invertidas.
$tar = Join-Path $env:SystemRoot "System32\tar.exe"
& $tar -a -c -f $zipPath -C $dist .
if ($LASTEXITCODE -ne 0) { throw "tar.exe fallo al crear el ZIP (codigo $LASTEXITCODE)" }

Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::OpenRead($zipPath)
$nombres = @($zip.Entries | ForEach-Object { ($_.FullName -replace '\\', '/') -replace '^\./', '' } | Where-Object { $_ -and -not $_.EndsWith('/') })
$zip.Dispose()
Write-Host "Contenido del ZIP ($($nombres.Count) archivos):"
$nombres | ForEach-Object { Write-Host "  $_" }

$obligatorios = @(
  "mired.exe", "iniciar-mired.bat", "activar-inicio-automatico.bat", "desactivar-inicio-automatico.bat",
  "scripts/primer-arranque.ps1", "scripts/iniciar-oculto.ps1", "scripts/inicio-automatico.ps1",
  "frontend/dist/index.html", "frontend/dist/sw.js", "frontend/dist/manifest.webmanifest",
  "frontend/dist/icon-192.png", "frontend/dist/icon-512.png"
)
foreach ($r in $obligatorios) {
  if ($nombres -notcontains $r) { throw "El ZIP no contiene $r" }
}
foreach ($patron in @("frontend/dist/assets/index-*.js", "frontend/dist/assets/index-*.css")) {
  if (-not ($nombres | Where-Object { $_ -like $patron })) { throw "El ZIP no contiene $patron" }
}
$tam = [math]::Round((Get-Item $zipPath).Length / 1MB, 2)
Write-Host "OK: $zipPath ($tam MB)" -ForegroundColor Green
