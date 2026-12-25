<div align="center">

<img src="docs/capturas/escritorio-inicio.png" alt="MiRed en escritorio" width="820" />

# MiRed

**Mira quién está en tu Wi-Fi. Sin nube. Sin cuentas. Sin telemetría.**

Escáner de red Wi-Fi local para Windows: dispositivos, salud de la red, alertas, historial y mapa visual.
Desde la **v2.0** también analiza los canales y las bandas para ayudarte a **mejorar tu Wi-Fi**, con datos reales y sin prometer milagros.
Todo se queda en tu PC.

[![CI](https://github.com/mayoraldaniel301/MiRed/actions/workflows/ci.yml/badge.svg)](https://github.com/mayoraldaniel301/MiRed/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/mayoraldaniel301/MiRed?display_name=tag&sort=semver)](https://github.com/mayoraldaniel301/MiRed/releases/latest)
[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-22d3ee.svg)](LICENSE)
![Plataforma: Windows 10/11 x64](https://img.shields.io/badge/plataforma-Windows%2010%2F11%20x64-60a5fa.svg)
![Rust](https://img.shields.io/badge/Rust-1.75%2B-f97316?logo=rust&logoColor=white)
![React + TypeScript](https://img.shields.io/badge/React%2018%20%2B%20TypeScript-5-3178c6?logo=typescript&logoColor=white)

[Descargar](https://github.com/mayoraldaniel301/MiRed/releases/latest) · [Vídeo](https://mired-51d.pages.dev/#video) · [Web](https://mired-51d.pages.dev) · [Landing](landing/index.html) · [Preguntas frecuentes](docs/PREGUNTAS-FRECUENTES.md) · [Cambios](CHANGELOG.md) · [Seguridad](SECURITY.md)

</div>

---

## Qué es

MiRed es una app de escritorio con interfaz web que escanea **tu propia red local** y te enseña lo que hay en ella de forma clara: qué dispositivos están conectados, cuáles conoces, cuáles no, cómo va tu Wi-Fi y qué puedes hacer para mejorarlo.

- Motor en **Rust** (axum + SQLite), que escucha solo en `127.0.0.1:18082`.
- Interfaz en **React + TypeScript**, instalable como PWA.
- Sin instalar runtime: el ZIP lleva el ejecutable y la interfaz ya compilada.

## Capturas

Todas las capturas están hechas con MiRed en marcha sobre un conjunto de datos de demostración (`--sembrar-demo`), para no publicar la red de nadie. Son capturas reales, no montajes.

| Escritorio | |
| --- | --- |
| ![Dispositivos](docs/capturas/escritorio-dispositivos.png) **Dispositivos**: búsqueda, filtros, orden y tarjetas | ![Salud](docs/capturas/escritorio-salud.png) **Salud**: 0–100 explicada punto por punto |
| ![Historial](docs/capturas/escritorio-historial.png) **Historial**: gráficas, exportación y línea de tiempo | ![Inicio](docs/capturas/escritorio-inicio.png) **Inicio**: salud, mapa y últimas alertas |
| ![Wi-Fi](docs/capturas/escritorio-wifi.png) **Wi-Fi (v2.0)**: recomendación de canal, bandas, ubicación del router y saturación | |

| Móvil (390 px) | | | | |
| --- | --- | --- | --- | --- |
| ![Inicio móvil](docs/capturas/movil-inicio.png) | ![Mapa móvil](docs/capturas/movil-mapa.png) | ![Dispositivos móvil](docs/capturas/movil-dispositivos.png) | ![Salud móvil](docs/capturas/movil-salud.png) | ![Wi-Fi móvil](docs/capturas/movil-wifi.png) |

> Las capturas de la vista Wi-Fi muestran el modo demostración (`--sembrar-demo`), con una red y unas mediciones inventadas. En el uso normal se ven tu red y tus mediciones reales; en modo demostración «Medir ahora» está desactivado.

## Funciones

| | Función | Qué hace |
| --- | --- | --- |
| 1 | **Escaneo con progreso SSE** | Ping en paralelo a la subred y comparación de la tabla ARP; cada IP aparece en vivo mientras se escanea. |
| 2 | **Ficha de dispositivo** | IP, MAC, fabricante (prefijo OUI), nombre de host, tipo estimado, primera y última vez visto, router y «Este PC». |
| 3 | **Reconocimiento persistido** | De confianza, desconocido, sospechoso o invitado. Se guarda en SQLite y sobrevive a reinicios. |
| 4 | **Alertas** | Nuevo, sospechoso, y de confianza desaparecido más de N horas. Aviso en Windows y webhook de Discord opcional. |
| 5 | **Historial** | Gráficas por hora y por día, conexiones por dispositivo y exportación real a CSV y JSON. |
| 6 | **Salud 0–100** | Latencia al router e internet, pérdida de paquetes, dispositivos reconocidos y seguridad del Wi-Fi, con el desglose de cada punto. |
| 7 | **Consejos reales** | Qué hacer según lo que se encuentra; análisis del SSID (nombre de fábrica) y del cifrado. |
| 8 | **Escaneo de puertos** | Solo en dispositivos de confianza, solo si lo pides y tras confirmar; unos pocos puertos habituales. |
| 9 | **Mapa visual animado** | Router en el centro, dispositivos alrededor, color según su estado; clic para abrir la ficha. |
| 10 | **Modo invitado** | Un dispositivo invitado deja de generar alertas hasta que caduca (horas configurables). |
| 11 | **Buscar, filtrar y ordenar** | Por nombre, IP, MAC o fabricante; filtros por estado y tipo; tarjetas o lista. |
| 12 | **Onboarding** | Primer arranque con tu nombre y una explicación breve; sin registro. |

| 13 | **Inicio con Windows** | Arranque automático opcional, en segundo plano, con «Escanear ahora» al abrir el panel. |
| 14 | **Copia y restauración** | Backup JSON de dispositivos y ajustes (reconocimiento, nombres, notas, invitados) para pasar tu red a otro PC. No incluye alertas, historial ni el webhook. |
| 15 | **Tema oscuro premium y PWA** | Auroras, cristal, acento configurable, respeto a `prefers-reduced-motion`, instalable en móvil. |

### Mejora del Wi-Fi (v2.0)

| | Función | Qué hace |
| --- | --- | --- |
| 16 | **Análisis de canales y recomendación** | Gráfica de ocupación por canal en 2,4, 5 y 6 GHz con las redes que Windows ve cerca (señal, canal y uso del canal que anuncia cada router). Recomienda canal y ancho, o dice que el actual ya está bien. Es una estimación, no un escáner de espectro. |
| 17 | **Bandas 2,4 / 5 / 6 GHz y ancho** | Disponibilidad según el adaptador (`netsh wlan show drivers`) y las redes visibles, mejor opción por banda y aviso cuando Windows no expone el ancho actual. |
| 18 | **Ubicación del router** | Valora la señal real desde donde estás (RSSI, %, velocidad de enlace) y da pautas de colocación. MiRed no busca el router físicamente. |
| 19 | **Dispositivos que saturan** | Prueba de bufferbloat: descarga 60 MB de Cloudflare y compara la latencia en reposo y con carga (nota A–F y latencia añadida). Los candidatos (TV, consola, PC) son por tipo: MiRed no ve el tráfico de cada aparato. |
| 20 | **Antes y después** | «Medir ahora» guarda velocidad, latencia y saturación en SQLite; eliges dos mediciones y ves el cambio en cada medida, marcado como mejor, peor o igual. |
| 21 | **Consejos accionables y honestos** | Qué poner en el router, activar QoS si existe, recolocar el equipo y qué no esperar. MiRed no modifica tu router. |

## Cómo empezar

1. Descarga **[MiRed-windows-x64.zip](https://github.com/mayoraldaniel301/MiRed/releases/latest)** y descomprímelo en una carpeta.
2. Abre **`iniciar-mired.bat`**. Se arranca MiRed y se abre el panel en tu navegador.
3. Pulsa **«Escanear ahora»** y, en unos segundos, verás los dispositivos del mapa y de la lista.
4. Entra en **Wi-Fi** para ver canales, bandas, señal y saturación, y pulsa **«Medir ahora»** antes y después de cambiar algo en el router.

El ZIP incluye el ejecutable y la interfaz; no necesitas instalar Rust, Node ni nada más.

### Si ya tenías MiRed abierto (v2.0.1)

Abrir una versión nueva con una anterior en marcha ya no da el error de puerto ocupado (10048):

- **Misma versión o una más nueva abierta**: MiRed no arranca otra copia, lo dice y abre el panel de la que ya funciona.
- **Versión anterior abierta (por ejemplo la v0.1.0)**: le pide que se cierre; si no tiene cierre ordenado, comprueba que el proceso del puerto sea `mired.exe` y lo termina. Luego arranca esta versión, lo explica en pantalla y abre el panel. Si tenías el panel abierto, recárgalo.
- **Puerto ocupado por otro programa**: no se cierra nada; se muestra el nombre y el PID del programa y se sugiere `mired --port 18083`.

Con `--oculto` (inicio automático) no se abre el navegador, pero se aplica la misma lógica.

### Desde el móvil, con Tailscale Serve

MiRed solo escucha en `127.0.0.1`, así que no queda expuesto a tu red Wi-Fi. Para usarlo desde el móvil sin abrir puertos en el router:

```powershell
# 1. Instala Tailscale en el PC y en el móvil e inicia sesión con la misma cuenta.
# 2. En el PC:
tailscale serve --bg 18082
# 3. Mira la URL HTTPS que te da y ábrela en el móvil:
tailscale serve status
```

Abre esa URL en el navegador del móvil y usa **«Añadir a la pantalla de inicio»**: MiRed es una PWA instalable.

### Inicio automático con Windows

- Doble clic en **`activar-inicio-automatico.bat`** y confirma. MiRed se iniciará en segundo plano al entrar en tu sesión, sin abrir ventana ni navegador.
- Para desactivarlo, **`desactivar-inicio-automatico.bat`**.

<a id="cli"></a>
## Línea de comandos

```
mired [opciones]

  --port <puerto>       Puerto local (por defecto 18082). Siempre escucha en 127.0.0.1.
  --data-dir <carpeta>  Carpeta de datos (por defecto ./datos o la variable MIRED_DATA_DIR).
  --abrir               Abre el panel en el navegador al arrancar.
  --oculto              Modo silencioso (lo usa el inicio automático; no abre el navegador).
  --sembrar-demo        Crea datos de ejemplo (solo para capturas/pruebas) y arranca.
  --version             Muestra la versión.
  --help                Muestra esta ayuda.
```

Los datos viven en `datos/mired.db` (SQLite), dentro de la carpeta de MiRed o de la que indique `--data-dir`. Para empezar de cero, cierra MiRed y borra esa carpeta.

## Privacidad

- **Sin cuentas, sin nube, sin telemetría.**
- El servidor solo acepta conexiones locales (`127.0.0.1`).
- Las únicas conexiones salientes son:
  - `ipify.org`: tu IP pública, para mostrarla en Salud.
  - `1.1.1.1`: pings para medir la latencia a internet.
  - `speed.cloudflare.com`: descarga y subida de prueba, **solo** al pulsar «Medir velocidad», «Medir ahora» o «Medir saturación» (hasta 60 MB de bajada y 3 MB de subida).
  - El **webhook** que configures (por ejemplo, Discord), solo al generarse una alerta.
- El análisis de canales y bandas usa solo `netsh wlan` de Windows: no sale a internet ni toca la configuración del router.
- Las copias de seguridad nunca incluyen el webhook y restaurarlas no lo modifica.

Más detalle en [SECURITY.md](SECURITY.md).

## Compilar desde el código

Requisitos: [Rust](https://rustup.rs) 1.75 o superior (con MSVC en Windows) y Node 20 o superior.

```powershell
# 1. Interfaz
cd frontend
npm ci
npm run build

# 2. Ejecutable
cd ..
cargo build --release

# 3. Paquete de la release (dist\ y MiRed-windows-x64.zip)
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\empaquetar.ps1
```

Para desarrollar con recarga en caliente:

```powershell
cd frontend && npm run dev     # http://localhost:5173, con proxy /api a 127.0.0.1:18082
cargo run                      # motor en http://127.0.0.1:18082
```

### Comprobaciones

```powershell
cargo clippy --all-targets -- -D warnings
cargo test
node scripts\verificar-landing.mjs
```

Los tests cubren, entre otras cosas: clasificación y normalización de dispositivos, fabricantes OUI, cálculo de salud y banda de velocidad, generación y resolución de alertas (incluido el umbral de horas y el modo invitado), copia de seguridad sin webhook y restauración, exportación CSV, saneado de nombre en onboarding y ajustes. De la v2.0: lectura de `netsh wlan` en español e inglés (interfaz, redes, drivers), recomendación de canal en 2,4/5/6 GHz, aviso de canales DFS, detección de 6 GHz según el adaptador, valoración de la señal, notas de saturación, almacenamiento de mediciones y datos de demostración. De la v2.0.1: lectura de la versión en `/api/status`, comparación de versiones y detección del proceso que escucha en el puerto a partir de `netstat` y `tasklist`.

## Estructura del proyecto

```
MiRed/
├─ src/                 Motor en Rust (axum)
│  ├─ main.rs           CLI, arranque y resumen diario
│  ├─ instance.rs       Detecta y cierra una instancia anterior en el mismo puerto (v2.0.1)
│  ├─ api.rs            Rutas HTTP, SSE y estado compartido
│  ├─ net.rs            Detección de red, ping y tabla ARP
│  ├─ db.rs             SQLite (esquema y consultas)
│  ├─ health.rs         Latencia, pérdida, DNS, IP pública y velocidad
│  ├─ wifi.rs           Canales, bandas, ubicación, saturación y mediciones (v2.0)
│  ├─ alerts.rs         Reglas de alertas
│  ├─ notify.rs         Notificación de Windows
│  ├─ webhook.rs        Webhook de Discord
│  ├─ stats.rs          Historial y agregados
│  ├─ backup.rs         Copia y restauración
│  ├─ oui.rs            Prefijos de fabricante
│  ├─ models.rs         Tipos compartidos
│  └─ demo.rs           Datos de demostración
├─ frontend/            React 18 + TypeScript + Vite (PWA)
│  ├─ src/              Componentes, vistas y estilos
│  └─ public/           Manifest, service worker e iconos
├─ landing/             Landing estática (HTML + CSS, sin JS)
├─ docs/capturas/       Capturas reales usadas en README y landing
├─ scripts/             Arranque, inicio automático, empaquetado, capturas y verificación
├─ .github/workflows/   CI y publicación de releases
└─ iniciar-mired.bat    Lanzador para Windows
```

## API local

Todo lo que hace la interfaz se puede usar desde `http://127.0.0.1:18082/api`:

| Método y ruta | Uso |
| --- | --- |
| `GET /api/status` | Estado general, contadores e información de red. |
| `POST /api/shutdown` | Cierra MiRed de forma ordenada (lo usa una versión nueva al reemplazar una anterior). |
| `GET /api/network` | Datos de la red actual (SSID, IP, puerta de enlace, subred). |
| `POST /api/onboarding` | Guarda el nombre del usuario y cierra la bienvenida. |
| `PATCH /api/settings` | Ajustes: umbral de horas, invitados, webhook, sonido, velocidad. |
| `POST /api/scan` | Lanza un escaneo. |
| `GET /api/events` | Flujo SSE con el progreso del escaneo y avisos. |
| `GET /api/devices` · `PATCH /api/devices/{id}` | Lista y reconocimiento de dispositivos. |
| `POST /api/devices/{id}/portscan` | Escaneo de puertos (solo de confianza y con confirmación). |
| `GET /api/alerts` · `POST /api/alerts/read` | Alertas y marcado como leídas. |
| `GET /api/history` | Historial y series para las gráficas. |
| `GET /api/health/network` · `POST /api/health/speed` | Salud de la red y test de velocidad. |
| `GET /api/security` | Análisis del Wi-Fi y consejos. |
| `GET /api/wifi` | Análisis Wi-Fi: conexión actual, redes, canales, bandas, ubicación, saturación, consejos y mediciones. |
| `POST /api/wifi/bufferbloat` | Prueba de saturación (descarga 60 MB y mide latencia con carga). |
| `POST /api/wifi/measure` | Medición completa (canales + latencia + saturación + velocidad) y la guarda. |
| `GET /api/wifi/measurements` · `DELETE /api/wifi/measurements/{id}` | Lista y borrado de mediciones para comparar antes/después. |
| `GET /api/export/devices.csv\|json` · `history.csv\|json` | Exportaciones. |
| `GET\|POST /api/backup` | Descargar copia y restaurarla. |
| `GET\|POST /api/autostart` | Consultar y activar el inicio automático. |
| `POST /api/webhook/test` | Enviar un mensaje de prueba al webhook. |

## Límites honestos

- **Solo Windows 10/11 x64.** El escaneo usa `ping` y la tabla ARP de Windows; macOS y Linux no están probados ni soportados.
- **No hay app nativa para Android ni iPhone** (ni APK). Se usa la PWA desde el navegador del móvil.
- **No hay icono en la bandeja del sistema.** El inicio automático corre en segundo plano y se cierra desde el Administrador de tareas o desactivando el inicio automático.
- **El escaneo de puertos es básico**: unos pocos puertos habituales en dispositivos de confianza, con confirmación. No es un escáner de vulnerabilidades.
- **El ejecutable no está firmado.** Windows SmartScreen puede avisar la primera vez; el código está a la vista para compilarlo tú mismo.
- **La salud de la red es orientativa**: mide lo que puede medir desde tu PC (latencia, pérdida, DNS, cifrado del Wi-Fi) y no sustituye a una herramienta profesional.
- **MiRed no cambia la configuración de tu router**: recomienda canal, banda y ancho; el cambio lo haces tú.
- **El análisis de canales es una estimación**: se basa en las redes que Windows ve cerca y en la ocupación que anuncia cada router. No mide el espectro. Si Windows solo muestra tu red, la app lo avisa y la recomendación es menos fiable; espera unos segundos y pulsa «Analizar» otra vez.
- **Windows no siempre expone el ancho de canal actual**: si tu controlador no lo da, MiRed lo indica y recomienda uno; el valor real se ve en el router.
- **No se ve el tráfico de cada dispositivo**: «Dispositivos que saturan» mide la saturación de la línea con carga y ordena candidatos por tipo de aparato, no por datos gastados.
- **La velocidad y la saturación varían con el momento**: una sola medición no demuestra una mejora; compara dos o tres veces en condiciones parecidas. Solo se puede analizar 6 GHz si el adaptador y el router son Wi-Fi 6E o Wi-Fi 7.
- **No «entra» en otros dispositivos**: MiRed lee lo que tu propia red deja ver. No descifra contraseñas ni accede a equipos ajenos.

¿Dudas? Están casi todas en [docs/PREGUNTAS-FRECUENTES.md](docs/PREGUNTAS-FRECUENTES.md).

## Landing

La landing está en [`landing/`](landing/index.html): HTML y CSS estáticos, sin JavaScript ni dependencias externas. Está publicada en Cloudflare Pages: <https://mired-51d.pages.dev>. Para actualizarla, sube esa carpeta como directorio de salida (sin comando de compilación):

```powershell
npx wrangler pages deploy landing --project-name mired --branch main
```

`node scripts/verificar-landing.mjs` comprueba que no haya enlaces ni imágenes rotas.

## Contribuir

Los issues y las pull requests son bienvenidos. Antes de enviar un cambio:

1. `cargo clippy --all-targets -- -D warnings` sin warnings.
2. `cargo test` en verde.
3. `npm run build` en `frontend/` sin errores.
4. Si tocas la landing, `node scripts/verificar-landing.mjs` en verde.

Para problemas de seguridad, sigue [SECURITY.md](SECURITY.md) en lugar de abrir un issue público.

## Licencia

[MIT](LICENSE) © 2026 Daniel Mayoral.
