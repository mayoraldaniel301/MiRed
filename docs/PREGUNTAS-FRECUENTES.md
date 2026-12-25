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

## Móvil

### ¿Hay app para Android o iPhone? ¿Y un APK?

No. En la v0.1.0 no hay app nativa ni APK: no se dispone de firma ni de SDK de Android en este proyecto. La interfaz es una **PWA instalable**: se abre en el navegador y se añade a la pantalla de inicio.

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
- `speed.cloudflare.com`: solo si pulsas «Medir velocidad».
- Tu webhook de Discord, solo si lo configuras.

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

### ¿Cómo lo desinstalo del todo?

Desactiva el inicio automático si lo activaste, borra la carpeta que extrajiste y listo. No se escribe nada en el registro ni en otras carpetas del sistema.
