# MiRed - activar o quitar el arranque automatico con Windows (sin ventana).
# Usa la clave Run del usuario actual (HKCU): no necesita administrador.
# Uso:
#   inicio-automatico.ps1 -Activar     activa y arranca MiRed ahora en segundo plano
#   inicio-automatico.ps1 -Desactivar  quita el arranque automatico
#   inicio-automatico.ps1             muestra el estado actual
#   inicio-automatico.ps1 -Activar -Simular   muestra que haria sin cambiar nada
param(
  [switch]$Activar,
  [switch]$Desactivar,
  [switch]$Simular
)
$ErrorActionPreference = "Stop"

$root = if ($PSScriptRoot) { Split-Path $PSScriptRoot -Parent } else { (Get-Location).Path }
$runKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$nombre = "MiRed"
$launcher = Join-Path $root "scripts\iniciar-oculto.ps1"
$comando = "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$launcher`""

function Get-MiRedInicio {
  try {
    $prop = Get-ItemProperty -Path $runKey -Name $nombre -ErrorAction Stop
    return $prop.$nombre
  } catch {
    return $null
  }
}

if ($Activar -and $Desactivar) {
  Write-Host "ERROR: elige -Activar o -Desactivar, no los dos." -ForegroundColor Red
  exit 2
}

if ($Desactivar) {
  $actual = Get-MiRedInicio
  if (-not $actual) {
    Write-Host "MiRed no estaba en el inicio automatico de Windows." -ForegroundColor Yellow
    exit 0
  }
  if ($Simular) {
    Write-Host "[simulacion] Quitaria la entrada '$nombre' de $runKey"
    exit 0
  }
  Remove-ItemProperty -Path $runKey -Name $nombre
  Write-Host "Inicio automatico desactivado. MiRed ya no arrancara solo con Windows." -ForegroundColor Green
  Write-Host "Si MiRed esta corriendo ahora mismo, sigue encendido hasta que lo cierres o reinicies el PC."
  exit 0
}

if ($Activar) {
  if (-not (Test-Path $launcher)) {
    Write-Host "ERROR: falta scripts\iniciar-oculto.ps1 en $root" -ForegroundColor Red
    Write-Host "Descomprime el ZIP completo de la release en una carpeta."
    exit 1
  }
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
  if ($Simular) {
    Write-Host "[simulacion] Registro: $runKey -> $nombre"
    Write-Host "[simulacion] Comando: $comando"
    exit 0
  }
  if (-not (Test-Path $runKey)) { New-Item -Path $runKey -Force | Out-Null }
  Set-ItemProperty -Path $runKey -Name $nombre -Value $comando
  Write-Host "Inicio automatico activado: MiRed arrancara solo al iniciar sesion en Windows." -ForegroundColor Green
  # Arranca ya en segundo plano, sin ventana, para no tener que reiniciar.
  Start-Process -FilePath "powershell.exe" -WindowStyle Hidden `
    -ArgumentList @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "`"$launcher`"")
  Start-Sleep -Milliseconds 800
  Write-Host "MiRed se esta abriendo en segundo plano. Entra en http://127.0.0.1:18082 en este PC."
  exit 0
}

$actual = Get-MiRedInicio
if ($actual) {
  Write-Host "Inicio automatico: ACTIVADO" -ForegroundColor Green
  Write-Host "  $actual"
} else {
  Write-Host "Inicio automatico: desactivado" -ForegroundColor Yellow
  Write-Host "  Ejecuta activar-inicio-automatico.bat para activarlo."
}
exit 0
