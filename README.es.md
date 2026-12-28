<h1 align="center">
  <img src="docs/logo.svg" alt="Calyx" width="400">
</h1>

<p align="center">
  <a href="README.md">English</a> · <b>Español</b>
</p>

<p align="center">
  <a href="https://github.com/hector-horta/calyx/releases/latest"><img src="https://img.shields.io/github/v/release/hector-horta/calyx?label=versi%C3%B3n&color=blue" alt="Versión"></a>
  <img src="https://img.shields.io/badge/lenguaje-Rust-orange.svg" alt="Rust">
  <img src="https://img.shields.io/badge/plataformas-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg" alt="Plataformas">
  <img src="https://img.shields.io/badge/licencia-MIT-green.svg" alt="Licencia">
</p>

> **Un reproductor de Apple Music elegante, rápido y sin distracciones para tu terminal.**

<p align="center">
  <img src="docs/screenshots/calyx.gif" alt="Calyx reproduciendo una canción en la terminal: biblioteca, carátula pixelada, título grande, visualizador de espectro y un bailarín" width="800">
</p>

Calyx te permite escuchar todo el catálogo y tu biblioteca personal de Apple Music directamente desde la consola, con carátulas en arte ASCII, visualizador de audio en tiempo real, letras animadas sincronizadas y control total con el teclado.

---

## ✨ Características

- 🎧 **Audio de Alta Fidelidad**: Reproducción fluida en calidad AAC 256 kbps sin publicidad ni interrupciones.
- ⚡ **Reproducción Continua (Gapless)**: Cambios de canción instantáneos con prefetching en segundo plano, sin baches de silencio.
- 🎤 **Letras en Tiempo Real**: Las letras avanzan e iluminan cada sílaba en TrueColor al compás de la voz (estilo karaoke).
- 🈳 **Pronunciación Fonética (`y`)**: Transliteración automática a alfabeto latino (Romaji) para canciones en japonés (Kanji/Kana) o coreano (Hangul).
- 🌈 **Visualizador de Espectro**: Reproductor equilibrado de dos cajas con animación de frecuencias retroiluminada de 48 pasos.
- 📁 **Biblioteca y Playlists**: Accede a tus listas guardadas, añade canciones (<kbd>m</kbd>), guarda álbumes (<kbd>f</kbd>) o crea listas nuevas al instante.
- 🌐 **Bilingüe (Español / English)**: Detecta el idioma de tu sistema y permite alternar en caliente con la tecla <kbd>L</kbd>.
- 📡 **Reproduciendo ahora y teclas multimedia**: Muestra lo que escuchas en los controles multimedia del sistema (el panel de Windows, MPRIS en Linux, "Reproduciendo" en macOS), para que apps como [ListeningTo](https://github.com/hector-horta/ListeningTo) lo compartan en Discord. Las teclas de reproducir/pausa, siguiente y anterior de tu teclado controlan Calyx.
- 💻 **Multiplataforma**: Rendimiento nativo en Windows, macOS y Linux.

---

## 🚀 Instalación y Uso Rápido

### 1. Descarga

Baja el archivo de tu sistema desde la **[última versión publicada](https://github.com/hector-horta/calyx/releases/latest)**:

| Sistema | Archivo |
| :--- | :--- |
| Windows (x64) | `calyx-windows-x86_64.zip` |
| macOS (Apple Silicon) | `calyx-macos-arm64.tar.gz` |
| macOS (Intel) | `calyx-macos-x86_64.tar.gz` |
| Linux (x64) | `calyx-linux-x86_64.tar.gz` |

Cada archivo tiene al lado un `.sha256` por si quieres verificar la descarga.

### 2. Ejecuta

Descomprímelo y abre `calyx` desde una terminal:

```sh
# Windows (PowerShell)
Expand-Archive calyx-windows-x86_64.zip -DestinationPath calyx
.\calyx\calyx.exe

# macOS / Linux
mkdir calyx && tar -xzf calyx-*.tar.gz -C calyx
./calyx/calyx
```

- **macOS:** el binario no está notarizado, así que la primera vez macOS puede bloquearlo. Quita la marca de descarga una vez con `xattr -d com.apple.quarantine ./calyx/calyx`.
- **Linux:** el audio usa ALSA; instala `libasound2` (Debian/Ubuntu) o `alsa-lib` (Fedora/Arch) si no lo tienes.

Después Calyx se actualiza solo: cuando la barra superior anuncie una versión nueva, presiona <kbd>V</kbd> dos veces.

> 💡 **Consejo regional**: Si quieres explorar recomendaciones y novedades de un país específico, pasa su código de 2 letras al arrancar (por ejemplo: `calyx mx` para México, `calyx es` para España o `calyx ar` para Argentina).

### Compilar desde el código

Con [Rust y Cargo](https://rustup.rs/) instalados:

```sh
git clone https://github.com/hector-horta/calyx.git
cd calyx
cargo run --release -p calyx-tui      # agrega un país con: -- mx
```

---

## 🔑 Iniciar Sesión (Apple Music)

Para escuchar tus canciones completas, tus playlists y tu biblioteca personal:

1. Abre Calyx y presiona la tecla <kbd>u</kbd>.
2. Se abrirá automáticamente tu navegador habitual con la página oficial de Apple Music.
3. Inicia sesión normalmente. Calyx detectará tu cuenta y volverá a la terminal listo para reproducir.

> [!WARNING]
> **Safari en macOS: usa otro navegador para iniciar sesión.** Safari envía los enlaces de `music.apple.com` a la app Música: la pestaña queda en blanco y el inicio de sesión nunca ocurre. Si Safari es tu navegador predeterminado, inicia Calyx con otro navegador que tengas instalado:
>
> ```bash
> calyx -u chrome     # o firefox, edge, brave…
> ```

**Elegir el navegador:** `calyx -u <navegador>` abre Calyx e inicia sesión de inmediato en ese navegador, aunque no sea el predeterminado. Opciones: `chrome`, `chromium`, `edge`, `brave`, `arc`, `firefox`, `librewolf`, `zen`, `safari`, `orion`, `epiphany`.

*(Si necesitas configurarlo en servidores remotos o entornos SSH sin navegador gráfico, presiona <kbd>?</kbd> dentro de Calyx para ver la guía de configuración manual).*

---

## ⌨️ Atajos de Teclado

### 🧭 Navegación y Búsqueda
| **Tecla** | **Acción** |
|:---:|:---|
| <kbd>/</kbd> | **Buscar** canciones, artistas o álbumes en el catálogo |
| <kbd>Esc</kbd> / <kbd>Ctrl</kbd>+<kbd>U</kbd> | **Limpiar la búsqueda** mientras escribes (<kbd>Esc</kbd> con la barra vacía sale de ella) |
| <kbd>1</kbd> a <kbd>5</kbd> | **Secciones**: `1` Recientes, `2` Novedades, `3` Radio, `4` Tu Biblioteca, `5` Playlists |
| <kbd>o</kbd> | **Ver Álbum**: Abre el álbum de la canción seleccionada (pulsar de nuevo para volver) |
| <kbd>Tab</kbd> | **Alternar vista**: Cambia entre la lista que estás explorando y tu Cola activa |
| <kbd>?</kbd> | **Pantalla de Ayuda** con guía de controles integrada |

### 🎵 Reproducción y Sonido
| **Tecla** | **Acción** |
|:---:|:---|
| <kbd>Enter</kbd> | **Reproducir** la canción seleccionada |
| <kbd>Espacio</kbd> | **Pausar / Reanudar** |
| <kbd>&lt;</kbd> / <kbd>&gt;</kbd> *(o <kbd>,</kbd> / <kbd>.</kbd>)* | **Pista Anterior / Siguiente** |
| <kbd>←</kbd> / <kbd>→</kbd> | **Retroceder / adelantar** 10 s (también desde las teclas multimedia y los controles del sistema) |
| <kbd>+</kbd> / <kbd>-</kbd> | **Subir / Bajar volumen** (±5%) |
| <kbd>s</kbd> | **Modo Aleatorio** (`🔀 ON` / `OFF`) |
| <kbd>r</kbd> | **Modo Repetir** (`🔁 Todo` ➔ `🔂 Una canción` ➔ `Off`) |
| <kbd>p</kbd> | **Tocar lista**: Reproduce la lista o playlist completa |

### 📋 Gestión de Canciones y Listas
| **Tecla** | **Acción** |
|:---:|:---|
| <kbd>a</kbd> | **Encolar al final** de la reproducción |
| <kbd>n</kbd> | **Encolar a continuación** (*Play Next*) |
| <kbd>A</kbd> | **Encolar Toda la Lista** actual |
| <kbd>f</kbd> | **Favorito / Guardar**: Añade el álbum completo a tu Biblioteca |
| <kbd>m</kbd> | **Añadir a Playlist**: Abre el menú para guardarla en una lista existente o crear una nueva |
| <kbd>d</kbd> | **Quitar**: Quita de la Cola; en una Playlist abierta, presionar dos veces para borrarla |
| <kbd>c</kbd> | **Limpiar**: Vacía la cola activa o el historial |

### ⚙️ Preferencias
| **Tecla** | **Acción** |
|:---:|:---|
| <kbd>y</kbd> | **Letras**: Alterna entre letra original, romaji o modo dual |
| <kbd>L</kbd> | **Cambiar Idioma**: Alterna al instante entre Español e Inglés |
| <kbd>u</kbd> | **Iniciar sesión** con tu cuenta de Apple Music |
| <kbd>V</kbd> | **Nueva versión**: Abre la página de descarga cuando la barra superior muestra `→ vX.Y.Z disponible` |
| <kbd>q</kbd> | **Salir** de Calyx |

---

## 💡 Preguntas Frecuentes

- **¿Dónde se guarda mi sesión y configuración?**
  Calyx almacena tu sesión en las carpetas estándar de usuario de tu sistema (`%APPDATA%\calyx` en Windows, `~/.config/calyx` en Linux, `~/Library/Application Support/calyx` en macOS).
- **¿Calyx guarda música en mi disco?**
  Para que la música suene fluida y sin cortes, Calyx mantiene una pequeña caché temporal de audio en tu carpeta personal (`~/.cache/calyx/audio/`), la cual se autolimpia de forma automática mediante política LRU para no exceder los 2 GB.
- **¿Puedo usarlo en modo portátil?**
  Sí, si defines la variable de entorno `CALYX_HOME=/ruta/carpeta`, Calyx guardará todos sus datos en esa ubicación sin tocar el resto de tu equipo.
- **¿Cómo sé si hay una versión nueva?**
  La barra superior muestra tu versión (`Calyx v0.1.15`). Cada vez que arranca, Calyx consulta en segundo plano la última versión publicada en GitHub; si hay una más nueva, agrega `→ v0.1.16 disponible`. Presiona `V` dos veces para instalarla: Calyx descarga la release, verifica su SHA-256 y reemplaza su propio ejecutable; la nueva versión corre al reiniciar. Si no puede (instalado con cargo, scoop, winget, Homebrew o Nix, o sin permiso de escritura en su carpeta), abre la página de descarga. Nunca se actualiza sin que se lo pidas. Usa `--no-update-check` para que no se conecte nunca a GitHub.
- **¿Por qué Calyx escribe archivos en `~/.local/share` en Linux?**
  Para que GNOME, KDE y otros escritorios muestren el ícono de Calyx en sus controles multimedia: lo toman de la entrada `.desktop` que indica el reproductor MPRIS. KDE Plasma muestra en su lugar la carátula de la canción cuando la hay, así que ahí el ícono aparece cuando una canción no tiene carátula, o en las pestañas de reproductores cuando hay más de uno abierto. Cuando se registra en los controles multimedia, Calyx escribe `~/.local/share/applications/calyx.desktop` (oculta en los menús de aplicaciones) y `~/.local/share/icons/hicolor/scalable/apps/calyx.svg`, solo si no existen o son copias antiguas suyas. Una entrada sin la línea `X-Calyx-Managed=true` (tuya, o de un paquete) nunca se toca, y no se escribe nada si un paquete instaló `calyx.desktop` para todo el sistema. Para conservar tus cambios en la entrada, borra esa línea; para no usarlo, ejecuta con `--no-now-playing` (también apaga los controles multimedia) y borra ambos archivos. En Windows y macOS los controles multimedia vienen de [souvlaki](https://github.com/Sinono3/souvlaki); gracias a sus desarrolladores.
- **¿Calyx recuerda mi cola?**
  Sí. La cola (con la canción que sonaba al principio), el volumen y los modos aleatorio y repetir se guardan en `listening.json`, en la carpeta de datos, mientras escuchas, y vuelven al siguiente inicio. No suena nada hasta que lo pidas: presiona <kbd>&gt;</kbd> para seguir, o <kbd>Tab</kbd> para ver la cola.
- **¿Dónde veo qué salió mal?**
  Calyx escribe un registro en `calyx.log`, en su carpeta de datos (`%LOCALAPPDATA%\calyx`, `~/.local/share/calyx`, `~/Library/Application Support/calyx`): cada inicio, los errores que muestra en pantalla con su motivo y los updates que fallan. Al pasar de 1 MB se aparta como `calyx.log.1`. Usa `CALYX_LOG=calyx=debug` para más detalle. Calyx nunca escribe tus tokens en él; evita el nivel `trace` en las librerías de red, que pueden registrar los encabezados de las peticiones.
- **¿Cómo ven otras apps lo que estoy escuchando?**
  Mientras una canción suena o está en pausa, Calyx la publica en los controles multimedia del sistema y la escribe en `now_playing.json`, en su carpeta de datos (`%LOCALAPPDATA%\calyx`, `~/.local/share/calyx`, `~/Library/Application Support/calyx`): `schema`, `player`, `state` (`playing`/`paused`), `title`, `artist`, `album`, `artwork_url`, `duration_ms`, `position_ms` y `updated_at_ms`. El archivo se reescribe con cada cambio y al menos cada 15 s, y se borra cuando se detiene la reproducción; si tiene más de 45 s, considéralo inexistente. Sin sesión de escritorio (por ejemplo, por SSH) solo se escribe el archivo. Usa `--no-now-playing` para desactivar ambas cosas.

---

## 🗺️ Hoja de ruta

El camino a la 1.0, etapa por etapa, está en [ROADMAP.md](ROADMAP.md) (en inglés); cada punto es un issue de GitHub.

---

## 📄 Licencia

Este proyecto está bajo la [Licencia MIT](LICENSE).
