<div align="center">

<img src="src-tauri/icons/icon.svg" width="112" alt="">

# Tapewind

**Guarda un video de YouTube, o solo su audio, en tu computador.**

[![Última versión](https://img.shields.io/github/v/release/TheArsenalz4/TapeWind?label=versi%C3%B3n&color=0e5468)](https://github.com/TheArsenalz4/TapeWind/releases/latest)
[![Descargas](https://img.shields.io/github/downloads/TheArsenalz4/TapeWind/total?label=descargas&color=0e5468)](https://github.com/TheArsenalz4/TapeWind/releases)
[![Licencia](https://img.shields.io/github/license/TheArsenalz4/TapeWind?label=licencia&color=0e5468)](LICENSE)
![Sistema: Windows](https://img.shields.io/badge/sistema-Windows-0e5468)

[**Descargar para Windows**](https://github.com/TheArsenalz4/TapeWind/releases/latest/download/Tapewind-windows-x64-setup.exe) &nbsp;|&nbsp; [Cómo se usa](#cómo-se-usa) &nbsp;|&nbsp; [Preguntas](#preguntas) &nbsp;|&nbsp; [English](README.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/downloading-es-dark.png">
  <img src="docs/images/downloading-es-light.png" width="640" alt="Tapewind descargando un video: la cinta de un casete pasa del carrete izquierdo al derecho">
</picture>

</div>

Pega un link, elige una calidad y descarga. No hay que instalar nada más ni configurar nada.

El casete no es solo un adorno. Mientras más pesa el archivo, más cinta hay en el carrete izquierdo, y la cinta pasa al derecho a medida que avanza la descarga.

## Funciones

- **Solo las calidades que existen.** Desde 144p hasta 4K, con el peso aproximado de cada una antes de descargar.
- **Video o audio.** MP4 para video, MP3 o M4A para audio.
- **Archivos que se reproducen.** Hasta 1080p prefiere H.264 con sonido estéreo, que funciona en casi todo.
- **Cancela cuando quieras.** No quedan archivos a medias. Si el computador se apaga en la mitad, Tapewind limpia al volver a abrirse.
- **Errores claros.** Te dice si un video es privado, está en vivo, fue eliminado o está bloqueado en tu país.
- **Sigue funcionando cuando YouTube cambia.** Si las descargas empiezan a fallar, un botón actualiza el motor.
- **Cómodo de usar.** Tema claro y oscuro, español e inglés, y se maneja completo con el teclado.
- **Privado.** Sin cuentas, sin anuncios y sin seguimiento.

## Descarga

| Sistema | Archivo |
|---|---|
| Windows 11 de 64 bits | [Tapewind-windows-x64-setup.exe](https://github.com/TheArsenalz4/TapeWind/releases/latest/download/Tapewind-windows-x64-setup.exe) (unos 110 MB) |
| macOS | Planificado |

Se instala solo para tu usuario, sin pedir administrador, y ocupa unos 320 MB. No se ha probado en Windows 10.

### "Windows protegió su PC"

Windows puede mostrar este aviso porque el instalador no tiene una firma digital pagada. Si lo descargaste desde esta página, elige **Más información** y luego **Ejecutar de todas formas**.

Para confirmar que el archivo es el original, compara su huella con la que aparece en las [notas de la versión](https://github.com/TheArsenalz4/TapeWind/releases/latest):

```powershell
Get-FileHash .\Tapewind-windows-x64-setup.exe
```

## Cómo se usa

1. Copia el link de un video de YouTube y pégalo en Tapewind. La búsqueda empieza sola.
2. Elige una calidad, o **MP3** o **M4A** si solo quieres el audio.
3. Revisa dónde se va a guardar. Con **Cambiar carpeta** eliges otro lugar, y Tapewind lo recuerda.
4. Presiona **Descargar**. Al terminar, **Abrir carpeta** te muestra el archivo.

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/ready-es-dark.png">
  <img src="docs/images/ready-es-light.png" width="520" alt="Tapewind con un video encontrado y sus calidades, cada una con su peso">
</picture>
</div>

## Preguntas

<details>
<summary><b>El video en 1440p o 4K no se reproduce</b></summary>

YouTube solo ofrece esas calidades en formatos nuevos que algunos reproductores no abren. Usa [VLC](https://www.videolan.org), o descárgalo en 1080p.
</details>

<details>
<summary><b>La descarga falla</b></summary>

YouTube cambia seguido. Si Tapewind muestra **Actualizar motor**, presiónalo y vuelve a intentar. Si sigue fallando, [abre un issue](https://github.com/TheArsenalz4/TapeWind/issues/new/choose) con el texto de **Ver detalle**.
</details>

<details>
<summary><b>¿Descarga playlists, videos privados o videos que piden iniciar sesión?</b></summary>

No. Tapewind descarga un video público a la vez, y nunca pide tu cuenta.
</details>

<details>
<summary><b>¿Por qué ocupa 320 MB?</b></summary>

Incluye los programas que hacen el trabajo, para que no tengas que instalarlos: yt-dlp, FFmpeg y Deno.
</details>

<details>
<summary><b>¿A qué se conecta?</b></summary>

A YouTube, para buscar y descargar el video y mostrar su miniatura. Al presionar **Actualizar motor**, también a GitHub. Tapewind no recopila ni envía datos sobre ti.
</details>

<details>
<summary><b>¿Cómo se desinstala?</b></summary>

Desde **Configuración > Aplicaciones** en Windows. Lo que descargaste se queda donde está.
</details>

## Uso responsable

Descarga solo videos que sean tuyos, que tengan licencia libre o que tengas permiso para guardar. Es tu responsabilidad respetar los derechos de autor y las condiciones de YouTube.

Tapewind no tiene relación con YouTube ni con Google.

## Para programadores

Cómo funciona por dentro y cómo compilarlo está en el [README en inglés](README.md#how-it-works) y en [CONTRIBUTING.md](CONTRIBUTING.md). Puedes escribir en español en los [issues](https://github.com/TheArsenalz4/TapeWind/issues).

## Créditos

- [yt-dlp](https://github.com/yt-dlp/yt-dlp), [FFmpeg](https://ffmpeg.org) y [Deno](https://deno.com) hacen el trabajo difícil.
- La app está hecha con [Tauri](https://tauri.app) y [Svelte](https://svelte.dev).
- Las capturas muestran [Big Buck Bunny](https://peach.blender.org), de la Blender Foundation, [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).

## Licencia

[GPL-3.0](LICENSE). Los programas incluidos en el instalador tienen [sus propias licencias](THIRD_PARTY_NOTICES.md).
