# Registro de cambios

## v2.0.1 — 2026-12-25

Arreglo: abrir MiRed con una instancia anterior ya abierta (por ejemplo la v0.1.0) ya no falla con el error de puerto ocupado (10048).

### Arreglado

- **Detección de instancia abierta**: al arrancar, si el puerto 18082 está ocupado, MiRed consulta `GET /api/status` para saber si responde otro MiRed y qué versión es.
- **Misma versión o más nueva**: no arranca otra copia; muestra un mensaje claro y abre el panel en el navegador (salvo con `--oculto`, que no abre nada).
- **Versión anterior (v0.1.0 o v2.0.0)**: pide el cierre ordenado con `POST /api/shutdown`; si la anterior no tiene esa ruta (v0.1.0), comprueba que el proceso que ocupa el puerto sea `mired.exe` y lo termina para dejar el paso libre. Después arranca, explica lo ocurrido y abre el panel. Si no se puede cerrar, lo dice y sugiere el Administrador de tareas o `--port`.
- **Puerto ocupado por otro programa**: no se toca; se muestra el nombre y el PID del programa y se sugiere `mired --port <otro>`.
- **Instancia anterior colgada** (no responde a `/api/status` pero el proceso es `mired.exe`): se termina y se arranca esta.
- `POST /api/shutdown` (nuevo): cierra MiRed de forma ordenada; solo escucha en `127.0.0.1`.
- El service worker pasa a la caché `mired-v2` para no servir restos de la versión anterior.

### Notas

- La terminación de la instancia antigua usa `taskkill` y solo actúa sobre procesos llamados `mired.exe`. No cierra ningún otro programa.

## v2.0.0 — 2026-12-25

Nueva sección **Wi-Fi** para mejorar la red de casa con datos reales y consejos honestos.

### Añadido

- **Análisis de canales y recomendación**: gráfica de ocupación por canal en 2,4, 5 y 6 GHz con las redes que Windows ve cerca y la ocupación que anuncia cada router; recomienda canal y ancho, o dice que el actual ya está bien.
- **Bandas 2,4 / 5 / 6 GHz y ancho de canal**: disponibilidad según el adaptador y las redes visibles, mejor opción por banda y aviso cuando Windows no expone el ancho actual.
- **Ubicación del router**: valoración de la señal real (RSSI, %, velocidad de enlace) desde donde estás y pautas de colocación.
- **Dispositivos que saturan**: prueba de saturación (bufferbloat) con 60 MB de descarga que mide la latencia en reposo y con carga, nota de A a F y latencia añadida. Los candidatos por tipo de aparato se marcan como tales: MiRed no ve el tráfico de cada uno.
- **Antes y después**: mediciones de velocidad, latencia y saturación guardadas en SQLite, con comparación por pares y diferencias marcadas como mejor, peor o igual.
- **Consejos accionables**: qué cambiar en el router, activar QoS si existe, recolocar el equipo y qué no esperar (sin promesas de milagro).
- Nuevos endpoints: `GET /api/wifi`, `POST /api/wifi/bufferbloat`, `POST /api/wifi/measure`, `GET /api/wifi/measurements` y `DELETE /api/wifi/measurements/{id}`.
- Capturas nuevas de la vista Wi-Fi (escritorio y móvil), sección `#wifi` en la landing y datos de ejemplo para `--sembrar-demo`.

### Notas

- MiRed no modifica la configuración del router: el cambio lo haces tú.
- El análisis de canales es una estimación basada en las redes visibles y en la carga anunciada por cada router; no es un escáner de espectro.
- «Medir ahora» y «Medir saturación» descargan hasta 60 MB y suben 3 MB de `speed.cloudflare.com`; solo al pulsarlos. En modo demostración están desactivados.

## v0.1.0 — 2026-12-25

Primera versión pública de MiRed.

### Añadido

- **Escaneo de red local** con ping en paralelo y comparación de la tabla ARP, con progreso en directo por SSE.
- **Ficha de dispositivo**: IP, MAC, fabricante por prefijo OUI, nombre de host, tipo estimado, última vez visto, router y «Este PC».
- **Reconocimiento persistido** en SQLite: de confianza, desconocido, sospechoso o invitado (con caducidad).
- **Alertas**: dispositivo nuevo, sospechoso conectado y dispositivo de confianza desaparecido; notificación de Windows y webhook de Discord opcional.
- **Historial** con gráficas por hora y por día, línea de tiempo de conexiones y exportación a CSV y JSON.
- **Salud de la red 0–100** con desglose por criterios y test de velocidad bajo petición.
- **Consejos de seguridad** y análisis del Wi-Fi (SSID de fábrica, tipo de cifrado, DNS).
- **Escaneo de puertos** limitado a dispositivos de confianza y previa confirmación.
- **Mapa visual animado** de la red.
- **Búsqueda, filtros, orden** y vista de tarjetas o lista.
- **Onboarding** con nombre y pantalla de bienvenida.
- **Inicio automático con Windows** (opcional) y arranque en segundo plano.
- **Copia de seguridad y restauración** sin secretos (el webhook nunca se incluye).
- **Interfaz oscura** con auroras y cristal, respeto a `prefers-reduced-motion` y PWA instalable.
- **Landing** estática en `landing/`.
- **Scripts** de inicio, arranque automático, empaquetado, verificación de la landing y capturas.
- **Integración continua** (clippy, tests, build) y flujo de publicación al crear un tag `v*`.

### Notas

- Solo Windows 10/11 x64.
- Sin app nativa para Android/iOS: se usa la PWA desde el móvil con Tailscale Serve.
- Sin icono en la bandeja del sistema.
