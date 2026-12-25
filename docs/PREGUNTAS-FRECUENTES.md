# Preguntas frecuentes

Respuestas directas sobre MiRed. Si falta algo, abre un issue en GitHub.

## Uso

### ¿Cómo lo arranco?

Descomprime `MiRed-windows-x64.zip` y haz doble clic en `iniciar-mired.bat`. Se abre el panel en tu navegador en `http://127.0.0.1:18082`. Para cerrarlo, cierra la ventana negra que se abre (o termina `mired.exe` desde el Administrador de tareas si lo iniciaste en segundo plano).

### ¿Necesito permisos de administrador?

Para usar MiRed, no. Windows puede pedir confirmación del firewall la primera vez; MiRed solo escucha en `127.0.0.1`, así que puedes denegar el acceso a redes públicas sin problema. El inicio automático con Windows se registra en tu usuario y tampoco necesita administrador.

### ¿Por qué no veo todos los dispositivos de mi casa?

MiRed hace ping a toda la subred y compara la tabla ARP. Un dispositivo que está conectado pero tiene el firewall activo y no responde al ping puede no aparecer hasta que hable con tu PC o el router. Los aislados por «aislamiento de clientes» del router tampoco se ven. No es magia: se ve lo que la red deja ver.

### ¿Cuánto tarda un escaneo?

En una red /24 típica, entre 5 y 20 segundos. El progreso se muestra en vivo.

### ¿Qué significa cada estado?

- **De confianza**: lo conoces y quieres que te avise si desaparece.
- **Desconocido**: aún no lo has clasificado. Un dispositivo nuevo genera alerta una vez.
- **Sospechoso**: no te fías de él. Genera alerta cada vez que se conecta.
- **Invitado**: permitido temporalmente; no genera alertas hasta que caduca.

### ¿Por qué me avisa de que un dispositivo «desapareció»?

Solo para dispositivos **de confianza**, cuando llevan más de N horas sin verse (24 por defecto, configurable entre 1 y 720). Se avisa una sola vez hasta que el dispositivo vuelve a aparecer.

### ¿Cómo recibo alertas en el móvil?

Configura un webhook de Discord en Ajustes (Canal → Integraciones → Webhooks → copiar URL) y pulsa «Probar». Cada alerta llegará como mensaje a ese canal. También verás las alertas dentro del panel.

### ¿Qué pasa si activo el inicio automático?

Se crea una tarea en tu usuario que lanza MiRed en segundo plano al iniciar sesión (sin ventana ni navegador). Para desactivarlo, ejecuta `desactivar-inicio-automatico.bat`.

## Mejorar el Wi-Fi (v2.0)

### ¿MiRed cambia la configuración de mi router o me sube la velocidad?

No. MiRed no toca el router: te dice qué canal, banda o ancho conviene poner según lo que mide, y el cambio lo haces tú desde el panel del router. Cambiar de canal o de banda reduce interferencias y cortes si los hay, pero no sube la velocidad que contrataste ni arregla una señal que no llega.

### ¿Cómo elige el mejor canal?

Lee con `netsh wlan` las redes que Windows ve cerca y, si el router las anuncia, su uso del canal y sus estaciones. Con eso estima cuánta interferencia tiene cada canal (por solapamiento y por señal) y recomienda canal y ancho. En 5 GHz evita los canales radar (DFS) cuando puede. Es una estimación, no una medición del espectro: si Windows solo muestra tu red, MiRed te lo dice y no inventa. Windows refresca la lista de redes cada cierto tiempo; si acabas de abrir MiRed, espera unos segundos y pulsa «Analizar» otra vez.

### ¿Por qué no veo el ancho de canal actual?

Windows no lo expone en la mayoría de equipos con `netsh wlan`. Si tu controlador lo da, se muestra; si no, MiRed lo dice y te recomienda uno (20 MHz en 2,4 GHz; 80 MHz en 5 GHz). Para ver el actual, mira el panel de tu router.

### ¿Puedo saber qué dispositivo me está gastando el ancho de banda?

No directamente: tu router no le cuenta a MiRed cuánto gasta cada aparato. Lo que sí mide es si la línea se atasca con carga (saturación o bufferbloat): descarga 60 MB de prueba midiendo la latencia antes y durante la descarga, y da una nota de A a F. Los aparatos que aparecen como candidatos (TV, consolas, PCs) lo son por su tipo, no por tráfico medido.

### ¿Qué significa la nota de saturación?

A: la latencia casi no cambia con la línea ocupada. B: sube algo. C: se nota en videollamadas o juegos con carga. D y F: la red va a saltos cuando alguien descarga o ve vídeo. Si tu router tiene «QoS», «SQM» o control de congestión, actívalo. La latencia contra la que se compara se mide en el mismo test.

### ¿Cómo uso «Antes y después»?

Pulsa «Medir ahora» (descarga 60 MB y sube 3 MB; unos 15 s). Cambia el canal o la banda en el router, espera a que el PC se reconecte y vuelve a pulsar «Medir ahora». En «Antes y después» elige las dos mediciones y verás el cambio en velocidad, latencia, saturación, pérdida, señal y uso del canal. Una sola medición puede variar por la hora o por lo que usen otros en casa: repite la comparación si quieres fiarte del resultado.

### ¿Puedo analizar 6 GHz?

Solo si tu adaptador y tu router son Wi-Fi 6E o Wi-Fi 7. MiRed muestra la banda de 6 GHz cuando el adaptador la admite (lo lee de `netsh wlan show drivers`) o cuando Windows ve redes en esa banda. Si no aparece, lo dice claramente. En modo demostración (`--sembrar-demo`) las mediciones están desactivadas para no mezclar datos reales con los de ejemplo.

## Móvil

### ¿Hay app para Android o iPhone? ¿Y un APK?

No. En la v2.0 no hay app nativa ni APK: no se dispone de firma ni de SDK de Android en este proyecto. La interfaz es una **PWA instalable**: se abre en el navegador y se añade a la pantalla de inicio.

### ¿Cómo lo uso desde el móvil?

Con **Tailscale Serve**, sin abrir puertos en el router:

1. Instala Tailscale en el PC y en el móvil e inicia sesión con la misma cuenta.
2. En el PC: `tailscale serve --bg 18082`.
3. Copia la URL HTTPS de `tailscale serve status` y ábrela en el móvil.
4. «Añadir a la pantalla de inicio» para tenerla como una app.

### ¿Y si quiero usarlo desde otro PC de mi casa sin Tailscale?

MiRed solo escucha en `127.0.0.1` a propósito. Para otro equipo, usa Tailscale (u otra VPN) o un proxy inverso con autenticación que tú controles; MiRed no trae autenticación propia.

## Privacidad y seguridad

### ¿MiRed manda mis datos a algún sitio?

No. Dispositivos, alertas e historial viven en `datos/mired.db` en tu PC. No hay cuentas, nube ni telemetría. Las únicas conexiones a internet son:

- `ipify.org`: consultar tu IP pública para mostrarla en Salud.
- `1.1.1.1`: pings para medir la latencia a internet.
- `speed.cloudflare.com`: solo si pulsas «Medir velocidad», «Medir ahora» o «Medir saturación» (hasta 60 MB de bajada y 3 MB de subida).
- Tu webhook de Discord, solo si lo configuras.

El análisis de canales y bandas no usa internet: lee lo que Windows ve de tu Wi-Fi.

### ¿Qué lleva la copia de seguridad?

Los dispositivos (con su reconocimiento, nombre propio, notas y caducidad de invitado) y los ajustes. **No** incluye alertas, historial ni la URL del webhook. Al restaurar, el webhook actual no se toca y las alertas existentes se conservan.

### ¿El escaneo de puertos es peligroso o ilegal?

Solo se ofrece en dispositivos que tú marcaste como de confianza, solo si lo pides y tras confirmar, y prueba unos pocos puertos habituales. Escanear equipos que no son tuyos puede ser ilegal en tu país. No lo hagas.

### ¿MiRed sirve para vigilar a otras personas?

No. Es una herramienta para administrar tu propia red doméstica. No accede a otros equipos, no lee archivos ajenos y no descifra contraseñas.

### ¿Dónde están mis datos si quiero borrarlos?

En `datos/` (o la carpeta que pasaste con `--data-dir`). Cierra MiRed y borra esa carpeta.

## Problemas

### SmartScreen o el antivirus me avisa al abrir el ejecutable

Es normal en ejecutables sin firma de código. El código es abierto: puedes revisarlo y compilarlo tú mismo (`cargo build --release`). Si tu antivirus bloquea el archivo, añade una exclusión solo si confías en el origen (este repositorio y su release oficial).

### El panel no carga o dice que no se puede conectar

Comprueba que la ventana de MiRed sigue abierta y que abres `http://127.0.0.1:18082`. Si cambiaste el puerto con `--port`, usa ese. Revisa también si otro programa ocupa el puerto 18082.

### La salud de la red tarda unos segundos

La primera medición hace pings, consulta DNS y pide tu IP pública; tarda unos segundos. Después queda en caché un rato.

### ¿Por qué la puntuación de salud no es 100?

Solo resta puntos lo que se mide: latencia, pérdida, proporción de dispositivos reconocidos y seguridad del Wi-Fi (SSID de fábrica, cifrado débil). El desglose muestra exactamente cuánto quita cada cosa.

### He cambiado de red Wi-Fi y los dispositivos antiguos siguen ahí

El historial guarda lo visto antes. Los dispositivos que ya no aparecen pasan a «desconectado»; los de confianza pueden generar el aviso de desaparecido. Puedes ajustar el umbral en Ajustes.

### Al abrir MiRed con una versión anterior abierta salía el error 10048 (puerto ocupado). ¿Está arreglado?

Sí, desde la v2.0.1. MiRed mira si el puerto 18082 ya está ocupado por otro MiRed. Si es la misma versión o una más nueva, no arranca otra copia: lo dice y abre el panel que ya está en marcha. Si es más antigua (como la v0.1.0), le pide un cierre ordenado y, si no lo tiene, comprueba que el proceso del puerto sea `mired.exe` y lo termina; después arranca la versión nueva y lo explica. Si el puerto lo ocupa otro programa, no se cierra nada: se muestra su nombre y el PID, y se sugiere `mired --port 18083`.

### ¿Cómo lo desinstalo del todo?

Desactiva el inicio automático si lo activaste, borra la carpeta que extrajiste y listo. No se escribe nada en el registro ni en otras carpetas del sistema.
