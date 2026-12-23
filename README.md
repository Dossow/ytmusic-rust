# YouTube Music — Micro (Rust)

Micro-navegador minimalista para Windows escrito en **Rust**, dedicado exclusivamente a **YouTube Music** (compatible con cuentas de Google y YouTube Music Premium), diseñado para mantener un consumo reducido de memoria RAM y un uso de CPU mínimo.

## Características

- **Uso exclusivo**: solo permite navegación segura (`https://`) en `music.youtube.com` y en los dominios necesarios para el inicio de sesión de Google (`accounts.google.*`, `consent.*`, etc.).
- **Sesión persistente**: guarda cookies y credenciales localmente en `%LOCALAPPDATA%\YoutubeMusicMicro\profile` para que no tengas que iniciar sesión cada vez que lo abras.
- **Bandeja del sistema**: cerrar la ventana (`X`) la oculta en la bandeja sin cortar la música. Incluye controles rápidos:
  - Mostrar / Ocultar (también con clic izquierdo en el ícono)
  - Reproducir / Pausar
  - Siguiente canción / Canción anterior
  - Volver a YouTube Music
  - **Liberar RAM ahora** (recorta inmediatamente páginas frías del árbol de procesos)
  - Recargar (libera RAM acumulada por la sesión web)
  - **Modo memoria mínima siempre** (activado por defecto)
  - Salir
- **Optimizaciones de RAM y CPU**:
  - **EcoQoS (Efficiency Mode)** de Windows activado en el proceso host en Rust (`SetProcessInformation` / `ProcessPowerThrottling`).
  - **Recorte automático y manual de memoria** (`SetProcessWorkingSetSize`) aplicado exclusivamente al proceso actual y a sus hijos `msedgewebview2.exe`, con enfriamiento de 15 segundos para evitar *thrashing* de CPU.
  - **Audio estable**: se mantiene el servicio de audio y el aislamiento estándar de WebView2 (`AudioServiceOutOfProcess` y `SitePerProcess` activos) para evitar cortes o bloqueos al reproducir música.
  - **Sin GPU dedicada ni WebGL**: `--disable-gpu`, `--disable-software-rasterizer`, `--disable-accelerated-2d-canvas`, `--disable-accelerated-video-decode`, `--disable-webgl`, `--disable-webgl2`, `--disable-renderer-accessibility`, `--num-raster-threads=1`, `--disable-smooth-scrolling`.
  - **Motor V8 y cachés ajustados**: `--js-flags=--optimize-for-size` (prioriza ahorro de memoria y GC temprano **sin** techo rígido que provoque `Out of Memory` al reproducir audio), caché en disco y de medios a 20 MB, y `--enable-aggressive-domstorage-flushing`.
  - **Carátulas compactas**: script inyectado exclusivamente en `music.youtube.com` que intercepta `HTMLImageElement.src` / `setAttribute('src', ...)` para pedir miniaturas de hasta 180×180 (`=w180-h180`, `=s180`, `mqdefault.jpg`) con `loading="lazy"` y `decoding="async"`, sin tocar las páginas de inicio de sesión de Google.
  - **Dieta de compositor CSS**: desactiva `backdrop-filter`, sombras y transiciones en tarjetas/listas, y aplica `content-visibility: auto` a las secciones fuera de pantalla.
  - **`MemoryUsageLevel::Low`** activado por defecto desde el inicio y reforzado tras cambios de vista/título, minimizado u ocultamiento en la bandeja (sin suspender el audio).

## Consumo real medido (release, Windows)

Evolución medida con `target\release\ytmusic-micro.exe` cargando `https://music.youtube.com` en primer plano:

| Fase | `WorkingSetPrivate` (RAM real sin recorte) | `Commit` (`PrivateMemorySize64`) | Tras recorte (`WorkingSetPrivate`) | CPU en reposo (5 s) |
| --- | ---: | ---: | ---: | ---: |
| 1. Inicial (`Normal` + GPU) | 333.1 MB | 435.1 MB | — | 0.02 s |
| 2. `--disable-gpu` + `Low` + V8 64 MB | 220.8 MB | — | — | 0.03 s |
| 3. **Actual** (745 KB, V8 `--optimize-for-size`, caché 20 MB, carátulas ≤ 180 px, EcoQoS + recorte) | **196.5 MB** | **246.8 MB** | **18.4 MB** (`Commit`: 247.7 MB) | **0.00 s** |

> *Nota técnica sobre el recorte de memoria*: `SetProcessWorkingSetSize` mueve páginas frías hacia la compresión de memoria o el archivo de paginación de Windows. Por eso el Administrador de tareas baja a ~18 MB en reposo, mientras que la **reducción real de memoria asignada** (antes de recortar) es de **333.1 → 196.5 MB** en `WorkingSetPrivate` (**−41.0 %**) y de **435.1 → 246.8 MB** en `Commit` (**−43.3 %**). Se quitó `--max-old-space-size=48` porque provocaba el error `Out of Memory` al iniciar la reproducción de canciones en YouTube Music.

## Requisitos

- Windows 10/11 con **Microsoft Edge WebView2 Runtime** (preinstalado en sistemas modernos; probado con v159.0.4402.72).
- Toolchain de **Rust** (`cargo`). En esta compilación con `x86_64-pc-windows-gnu`, `ytmusic-micro.exe` importa **`WebView2Loader.dll`**, que ya fue copiada junto al ejecutable en `target\release\WebView2Loader.dll` (si mueves el `.exe` a otra carpeta, copia también esa DLL).
- Si compilas con `x86_64-pc-windows-gnu` y `dlltool.exe` no está en tu `PATH`, incluye `%USERPROFILE%\.cargo\mingw-tools` temporalmente antes de ejecutar `cargo`.

## Compilación y ejecución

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

## Inicio de sesión con YouTube Music Premium

1. Abre la aplicación y haz clic en **Iniciar sesión** dentro de YouTube Music.
2. Completa tu inicio de sesión de Google (incluye soporte para popups de verificación en dos pasos / Passkeys).
3. Tu sesión quedará guardada en `%LOCALAPPDATA%\YoutubeMusicMicro\profile`.
