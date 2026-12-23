# YouTube Music — Micro (Rust)

[English](#english) · [Español](#español)

---

## English

Minimalist micro-browser for Windows written in Rust, dedicated exclusively to **YouTube Music** (compatible with Google accounts and YouTube Music Premium). Designed to keep RAM footprint low and CPU usage minimal.

### Features

- **Exclusive scope:** Only allows secure (`https://`) navigation on `music.youtube.com` and domains required for Google sign-in (`accounts.google.*`, `consent.*`, etc.).
- **Persistent session:** Stores cookies and credentials locally in `%LOCALAPPDATA%\YoutubeMusicMicro\profile` so you don't have to sign in every time.
- **System tray integration:** Closing the window (`X`) hides it to the tray without interrupting playback. Quick tray controls include:
  - **Show / Hide** (also via left-click on the tray icon)
  - **Play / Pause**
  - **Next / Previous track**
  - **Back to YouTube Music**
  - **Free RAM now** (immediately trims cold pages from the process tree)
  - **Reload** (releases RAM accumulated by the web session)
  - **Always minimum memory mode** (enabled by default)
  - **Exit**
- **RAM & CPU optimizations:**
  - **Windows EcoQoS (Efficiency Mode):** Enabled on the Rust host process (`SetProcessInformation` / `ProcessPowerThrottling`).
  - **Automatic & manual memory trimming:** Applies `SetProcessWorkingSetSize` exclusively to the host process and its `msedgewebview2.exe` child processes, with a 15-second cooldown to prevent CPU thrashing.
  - **Stable audio:** Keeps WebView2's standard audio service and site isolation (`AudioServiceOutOfProcess` and `SitePerProcess`) active to prevent audio dropouts or freezes.
  - **No dedicated GPU or WebGL:** Launches with `--disable-gpu`, `--disable-software-rasterizer`, `--disable-accelerated-2d-canvas`, `--disable-accelerated-video-decode`, `--disable-webgl`, `--disable-webgl2`, `--disable-renderer-accessibility`, `--num-raster-threads=1`, and `--disable-smooth-scrolling`.
  - **Tuned V8 & caches:** Uses `--js-flags=--optimize-for-size` (prioritizes memory savings and early GC without a hard cap that causes Out of Memory errors during playback), caps disk and media caches to 20 MB, and enables `--enable-aggressive-domstorage-flushing`.
  - **Compact cover art:** Script injected exclusively into `music.youtube.com` that intercepts `HTMLImageElement.src` and `setAttribute('src', ...)` to request thumbnails up to 180×180 (`=w180-h180`, `=s180`, `mqdefault.jpg`) with `loading="lazy"` and `decoding="async"`, leaving Google login pages untouched.
  - **CSS compositor diet:** Disables `backdrop-filter`, shadows, and transitions on cards/lists, and applies `content-visibility: auto` to off-screen sections.
  - **Low memory profile:** `MemoryUsageLevel::Low` is enabled from startup and reinforced on view/title changes, minimize, or hide-to-tray events (without suspending audio).

### Measured Resource Usage (Release, Windows)

Measured using `target\release\ytmusic-micro.exe` loading `https://music.youtube.com` in the foreground:

| Phase | WorkingSetPrivate (Raw RAM) | Commit (PrivateMemorySize64) | After Trim (WorkingSetPrivate) | Idle CPU (5 s) |
| :--- | :---: | :---: | :---: | :---: |
| **1. Initial** (Normal + GPU) | 333.1 MB | 435.1 MB | — | 0.02 s |
| **2. Intermediate** (`--disable-gpu` + Low + V8 64 MB) | 220.8 MB | — | — | 0.03 s |
| **3. Current** (745 KB binary, V8 `--optimize-for-size`, 20 MB cache, thumbnails ≤ 180 px, EcoQoS + trim) | **196.5 MB** | **246.8 MB** | **18.4 MB** *(Commit: 247.7 MB)* | **0.00 s** |

> **Technical note on memory trimming:** `SetProcessWorkingSetSize` moves cold memory pages to Windows memory compression or the page file. That is why Task Manager drops to ~18 MB while idle, whereas the actual allocated memory reduction (before trimming) is **333.1 → 196.5 MB** in `WorkingSetPrivate` (**−41.0%**) and **435.1 → 246.8 MB** in `Commit` (**−43.3%**). `--max-old-space-size=48` was removed because it triggered Out of Memory errors when starting playback on YouTube Music.

### Requirements

- **Windows 10 / 11** with **Microsoft Edge WebView2 Runtime** (preinstalled on modern Windows; tested with `v159.0.4402.72`).
- **Rust toolchain (`cargo`)**. When compiling with `x86_64-pc-windows-gnu`, `ytmusic-micro.exe` imports `WebView2Loader.dll`, which is copied next to the binary at `target\release\WebView2Loader.dll` (if you move the `.exe` to another folder, copy this DLL alongside it).
- If building with `x86_64-pc-windows-gnu` and `dlltool.exe` is not in your `PATH`, temporarily add `%USERPROFILE%\.cargo\mingw-tools` before running `cargo`.

### Build & Run

```powershell
# Only if dlltool.exe is not in your PATH
$env:PATH = "$env:USERPROFILE\.cargo\mingw-tools;$env:PATH"

# Run unit tests (5 tests)
cargo test

# Build optimized release binary (no console window)
cargo build --release

# Run
.\target\release\ytmusic-micro.exe
```

### Signing in with YouTube Music Premium

1. Open the app and click **Sign in** inside YouTube Music.
2. Complete your Google login (supports 2-Step Verification popups and Passkeys).
3. Your session is automatically saved to `%LOCALAPPDATA%\YoutubeMusicMicro\profile`.

---

## Español

Micro-navegador minimalista para Windows escrito en Rust, dedicado exclusivamente a **YouTube Music** (compatible con cuentas de Google y YouTube Music Premium), diseñado para mantener un consumo reducido de memoria RAM y un uso de CPU mínimo.

### Características

- **Uso exclusivo:** Solo permite navegación segura (`https://`) en `music.youtube.com` y en los dominios necesarios para el inicio de sesión de Google (`accounts.google.*`, `consent.*`, etc.).
- **Sesión persistente:** Guarda cookies y credenciales localmente en `%LOCALAPPDATA%\YoutubeMusicMicro\profile` para que no tengas que iniciar sesión cada vez que lo abras.
- **Bandeja del sistema:** Cerrar la ventana (`X`) la oculta en la bandeja sin cortar la música. Incluye controles rápidos:
  - **Mostrar / Ocultar** (también con clic izquierdo en el ícono)
  - **Reproducir / Pausar**
  - **Siguiente canción / Canción anterior**
  - **Volver a YouTube Music**
  - **Liberar RAM ahora** (recorta inmediatamente páginas frías del árbol de procesos)
  - **Recargar** (libera RAM acumulada por la sesión web)
  - **Modo memoria mínima siempre** (activado por defecto)
  - **Salir**
- **Optimizaciones de RAM y CPU:**
  - **EcoQoS (Efficiency Mode) de Windows:** Activado en el proceso host en Rust (`SetProcessInformation` / `ProcessPowerThrottling`).
  - **Recorte automático y manual de memoria:** Aplica `SetProcessWorkingSetSize` exclusivamente al proceso actual y a sus hijos `msedgewebview2.exe`, con enfriamiento de 15 segundos para evitar *thrashing* de CPU.
  - **Audio estable:** Mantiene el servicio de audio y el aislamiento estándar de WebView2 (`AudioServiceOutOfProcess` y `SitePerProcess` activos) para evitar cortes o bloqueos al reproducir música.
  - **Sin GPU dedicada ni WebGL:** Se ejecuta con `--disable-gpu`, `--disable-software-rasterizer`, `--disable-accelerated-2d-canvas`, `--disable-accelerated-video-decode`, `--disable-webgl`, `--disable-webgl2`, `--disable-renderer-accessibility`, `--num-raster-threads=1` y `--disable-smooth-scrolling`.
  - **Motor V8 y cachés ajustados:** Usa `--js-flags=--optimize-for-size` (prioriza ahorro de memoria y GC temprano sin un techo rígido que provoque *Out of Memory* al reproducir audio), limita la caché en disco y de medios a 20 MB y activa `--enable-aggressive-domstorage-flushing`.
  - **Carátulas compactas:** Script inyectado exclusivamente en `music.youtube.com` que intercepta `HTMLImageElement.src` y `setAttribute('src', ...)` para pedir miniaturas de hasta 180×180 (`=w180-h180`, `=s180`, `mqdefault.jpg`) con `loading="lazy"` y `decoding="async"`, sin tocar las páginas de inicio de sesión de Google.
  - **Dieta de compositor CSS:** Desactiva `backdrop-filter`, sombras y transiciones en tarjetas/listas, y aplica `content-visibility: auto` a las secciones fuera de pantalla.
  - **Perfil de baja memoria:** `MemoryUsageLevel::Low` activado por defecto desde el inicio y reforzado tras cambios de vista/título, minimizado u ocultamiento en la bandeja (sin suspender el audio).

### Consumo real medido (Release, Windows)

Evolución medida con `target\release\ytmusic-micro.exe` cargando `https://music.youtube.com` en primer plano:

| Fase | WorkingSetPrivate (RAM real sin recorte) | Commit (PrivateMemorySize64) | Tras recorte (WorkingSetPrivate) | CPU en reposo (5 s) |
| :--- | :---: | :---: | :---: | :---: |
| **1. Inicial** (Normal + GPU) | 333.1 MB | 435.1 MB | — | 0.02 s |
| **2. Intermedia** (`--disable-gpu` + Low + V8 64 MB) | 220.8 MB | — | — | 0.03 s |
| **3. Actual** (745 KB, V8 `--optimize-for-size`, caché 20 MB, carátulas ≤ 180 px, EcoQoS + recorte) | **196.5 MB** | **246.8 MB** | **18.4 MB** *(Commit: 247.7 MB)* | **0.00 s** |

> **Nota técnica sobre el recorte de memoria:** `SetProcessWorkingSetSize` mueve páginas frías hacia la compresión de memoria o el archivo de paginación de Windows. Por eso el Administrador de tareas baja a ~18 MB en reposo, mientras que la reducción real de memoria asignada (antes de recortar) es de **333.1 → 196.5 MB** en `WorkingSetPrivate` (**−41.0 %**) y de **435.1 → 246.8 MB** en `Commit` (**−43.3 %**). Se quitó `--max-old-space-size=48` porque provocaba el error *Out of Memory* al iniciar la reproducción de canciones en YouTube Music.

### Requisitos

- **Windows 10 / 11** con **Microsoft Edge WebView2 Runtime** (preinstalado en sistemas modernos; probado con `v159.0.4402.72`).
- **Toolchain de Rust (`cargo`)**. Al compilar con `x86_64-pc-windows-gnu`, `ytmusic-micro.exe` importa `WebView2Loader.dll`, la cual se copia junto al ejecutable en `target\release\WebView2Loader.dll` (si mueves el `.exe` a otra carpeta, copia también esa DLL).
- Si compilas con `x86_64-pc-windows-gnu` y `dlltool.exe` no está en tu `PATH`, incluye `%USERPROFILE%\.cargo\mingw-tools` temporalmente antes de ejecutar `cargo`.

### Compilación y ejecución

```powershell
# Solo si dlltool.exe no está en tu PATH
$env:PATH = "$env:USERPROFILE\.cargo\mingw-tools;$env:PATH"

# Ejecutar pruebas unitarias (5 pruebas)
cargo test

# Compilar versión optimizada (sin ventana de consola)
cargo build --release

# Ejecutar
.\target\release\ytmusic-micro.exe
```

### Inicio de sesión con YouTube Music Premium

1. Abre la aplicación y haz clic en **Iniciar sesión** dentro de YouTube Music.
2. Completa tu inicio de sesión de Google (incluye soporte para popups de verificación en dos pasos y Passkeys).
3. Tu sesión quedará guardada automáticamente en `%LOCALAPPDATA%\YoutubeMusicMicro\profile`.
