# Seguridad

MiRed es una herramienta local para mirar **tu propia red**. Esta guía explica cómo informar de un problema y qué se puede esperar.

## Versiones con soporte

| Versión | Soporte |
| ------- | ------- |
| 2.0.1   | Sí      |
| 2.0.0   | Sí      |
| 0.1.x   | Sin soporte |

## Cómo informar de una vulnerabilidad

No abras un issue público para problemas de seguridad.

1. Abre un **aviso privado de seguridad** en GitHub: pestaña *Security* → *Report a vulnerability* del repositorio <https://github.com/mayoraldaniel301/MiRed>.
2. Incluye: versión de MiRed, versión de Windows, pasos para reproducir, impacto y, si puedes, una prueba de concepto.

Qué esperar:

- Confirmación de recepción en un plazo de 7 días.
- Una respuesta con la valoración inicial en un plazo de 14 días.
- Si el aviso es válido, se corrige y se te acredita en el registro de cambios, salvo que prefieras lo contrario.

Este es un proyecto personal mantenido en tiempo libre; no hay recompensas económicas ni un acuerdo de nivel de servicio.

## Límites de seguridad conocidos (por diseño)

- El servidor escucha **solo en `127.0.0.1`**. No hay autenticación porque no hay acceso remoto: cualquier proceso del mismo PC puede hablar con la API local.
- Para usar MiRed desde otro equipo, el usuario debe montar **Tailscale Serve** a propósito. La autenticación, en ese caso, la pone Tailscale; MiRed no añade una propia.
- El **webhook de Discord** se guarda en claro en `datos/mired.db`. Las copias de seguridad nunca lo incluyen.
- El **escaneo de puertos** solo se ofrece en dispositivos de confianza, requiere confirmación y prueba unos pocos puertos habituales. No es un escáner de vulnerabilidades.
- Los archivos de la interfaz se sirven desde `frontend/dist`; MiRed no ejecuta código de usuario ni carga contenido remoto.
- Las conexiones salientes se limitan a `ipify.org`, `speed.cloudflare.com` (solo al pulsar «Medir velocidad», «Medir ahora» o «Medir saturación»: hasta 60 MB de bajada y 3 MB de subida), `1.1.1.1` (ping) y el webhook configurado.
- El análisis de canales y bandas usa solo `netsh wlan` de Windows y no sale a internet. No modifica la configuración del router.

## Buenas prácticas para el usuario

- No publiques capturas con tu IP pública, tu SSID real o las MAC de tus dispositivos.
- Usa `--sembrar-demo` y una carpeta de datos temporal si quieres hacer pruebas o capturas.
- Si compartes una copia de seguridad, recuerda que contiene nombres e IP de tu red, aunque no el webhook.
