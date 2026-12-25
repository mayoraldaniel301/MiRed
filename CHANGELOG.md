# Registro de cambios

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
