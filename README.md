<div align="center">

<img src="docs/capturas/escritorio-inicio.png" alt="MiRed en escritorio" width="820" />

# MiRed

**Mira quién está en tu Wi-Fi. Sin nube. Sin cuentas. Sin telemetría.**

Escáner de red Wi-Fi local para Windows: dispositivos, salud de la red, alertas, historial y mapa visual.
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

| Móvil (390 px) | | | |
| --- | --- | --- | --- |
| ![Inicio móvil](docs/capturas/movil-inicio.png) | ![Mapa móvil](docs/capturas/movil-mapa.png) | ![Dispositivos móvil](docs/capturas/movil-dispositivos.png) | ![Salud móvil](docs/capturas/movil-salud.png) |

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

## Cómo empezar

1. Descarga **[MiRed-windows-x64.zip](https://github.com/mayoraldaniel301/MiRed/releases/latest)** y descomprímelo en una carpeta.
2. Abre **`iniciar-mired.bat`**. Se arranca MiRed y se abre el panel en tu navegador.
3. Pulsa **«Escanear ahora»** y, en unos segundos, verás los dispositivos del mapa y de la lista.

El ZIP incluye el ejecutable y la interfaz; no necesitas instalar Rust, Node ni nada más.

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
  - `speed.cloudflare.com`: descarga y subida de prueba, **solo** al pulsar «Medir velocidad».
  - El **webhook** que configures (por ejemplo, Discord), solo al generarse una alerta.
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

Los tests cubren, entre otras cosas: clasificación y normalización de dispositivos, fabricantes OUI, cálculo de salud y banda de velocidad, generación y resolución de alertas (incluido el umbral de horas y el modo invitado), copia de seguridad sin webhook y restauración, exportación CSV, saneado de nombre en onboarding y ajustes.

## Estructura del proyecto

```
MiRed/
├─ src/                 Motor en Rust (axum)
│  ├─ main.rs           CLI, arranque y resumen diario
│  ├─ api.rs            Rutas HTTP, SSE y estado compartido
│  ├─ net.rs            Detección de red, ping y tabla ARP
│  ├─ db.rs             SQLite (esquema y consultas)
│  ├─ health.rs         Latencia, pérdida, DNS, IP pública y velocidad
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
