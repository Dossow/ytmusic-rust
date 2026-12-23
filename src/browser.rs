//! Configuración de WebView2 optimizada para YouTube Music con filtro estricto de navegación.

use std::path::PathBuf;

use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{
    MemoryUsageLevel, NewWindowResponse, Theme, WebContext, WebView, WebViewBuilder,
    WebViewBuilderExtWindows, WebViewExtWindows,
};

use crate::tray::EventoApp;

/// URL principal y única del micro-navegador.
pub const URL_INICIO: &str = "https://music.youtube.com";

/// Argumentos de Chromium/WebView2 orientados a minimizar RAM y CPU sin romper audio ni login.
///
/// Se incluyen explícitamente los valores por defecto de `wry` (`msWebOOUI`, `msPdfOOUI`,
/// `msSmartScreenProtection`) porque `with_additional_browser_args` los reemplaza.
const ARGUMENTOS_WEBVIEW2: &str = concat!(
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,",
    "Translate,OptimizationHints,MediaRouter,DialMediaRouteProvider,",
    "InterestFeedContentSuggestions,CalculateNativeWinOcclusion,",
    "AutofillServerCommunication,CertificateTransparencyComponentUpdater,",
    "EdgeCollections,msEdgeSidebarV2,BackForwardCache,",
    "SpareRendererForSitePerProcess,CanvasOopRasterization ",
    "--enable-low-end-device-mode ",
    "--renderer-process-limit=1 ",
    "--process-per-site ",
    "--disable-gpu ",
    "--disable-software-rasterizer ",
    "--disable-accelerated-2d-canvas ",
    "--disable-accelerated-video-decode ",
    "--disable-webgl ",
    "--disable-webgl2 ",
    "--disable-renderer-accessibility ",
    "--num-raster-threads=1 ",
    "--disable-smooth-scrolling ",
    "--enable-aggressive-domstorage-flushing ",
    "--js-flags=--optimize-for-size ",
    "--disk-cache-size=20971520 ",
    "--media-cache-size=20971520 ",
    "--disable-extensions ",
    "--disable-sync ",
    "--disable-translate ",
    "--disable-default-apps ",
    "--disable-component-update ",
    "--disable-background-networking ",
    "--disable-domain-reliability ",
    "--disable-breakpad ",
    "--metrics-recording-only ",
    "--no-first-run ",
    "--no-pings ",
    "--disable-spell-checking ",
    "--autoplay-policy=no-user-gesture-required"
);

/// Script liviano que solo actúa en `music.youtube.com` para reducir trabajo del compositor/GPU.
/// Nunca se ejecuta en dominios de inicio de sesión de Google para no interferir con OAuth o 2FA.
const SCRIPT_OPTIMIZACION_YTM: &str = r#"
(() => {
    if (window.location.hostname !== 'music.youtube.com') return;

    // Reescribe URLs de carátulas a tamaños compactos antes de descargar y decodificar.
    const optimizarUrlImagen = (valor) => {
        if (typeof valor !== 'string' || !valor) return valor;
        let url = valor;

        if (url.includes('lh3.googleusercontent.com') || url.includes('yt3.ggpht.com')) {
            url = url.replace(/=w(\d+)-h(\d+)/, (_, w, h) => {
                return (parseInt(w, 10) > 180 || parseInt(h, 10) > 180) ? '=w180-h180' : `=w${w}-h${h}`;
            });
            url = url.replace(/=s(\d+)/, (_, s) => {
                return parseInt(s, 10) > 180 ? '=s180' : `=s${s}`;
            });
        } else if (url.includes('i.ytimg.com/vi/')) {
            url = url.replace(/\/(maxresdefault|sddefault|hqdefault)\.jpg/, '/mqdefault.jpg');
        }

        return url;
    };

    try {
        const descSrc = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src');
        if (descSrc && descSrc.set && descSrc.get) {
            Object.defineProperty(HTMLImageElement.prototype, 'src', {
                configurable: true,
                enumerable: descSrc.enumerable,
                get() {
                    return descSrc.get.call(this);
                },
                set(valor) {
                    if (this.loading !== 'lazy') this.loading = 'lazy';
                    if (this.decoding !== 'async') this.decoding = 'async';
                    descSrc.set.call(this, optimizarUrlImagen(valor));
                }
            });
        }

        const setAttributeOriginal = HTMLImageElement.prototype.setAttribute;
        HTMLImageElement.prototype.setAttribute = function(nombre, valor) {
            if (typeof nombre === 'string' && nombre.toLowerCase() === 'src' && valor != null) {
                if (this.loading !== 'lazy') this.loading = 'lazy';
                if (this.decoding !== 'async') this.decoding = 'async';
                return setAttributeOriginal.call(this, nombre, optimizarUrlImagen(String(valor)));
            }
            return setAttributeOriginal.call(this, nombre, valor);
        };
    } catch (_) {
        // Ignorar si el runtime restringe la redefinición de prototipos.
    }

    const inyectarEstilos = () => {
        if (document.getElementById('ytm-micro-opt')) return;
        const estilo = document.createElement('style');
        estilo.id = 'ytm-micro-opt';
        estilo.textContent = `
            *, *::before, *::after {
                backdrop-filter: none !important;
                -webkit-backdrop-filter: none !important;
            }
            ytmusic-app-layout #nav-bar-background,
            ytmusic-player-bar,
            ytmusic-player-page {
                backdrop-filter: none !important;
                -webkit-backdrop-filter: none !important;
                filter: none !important;
            }
            .song-image.ytmusic-player-page,
            ytmusic-player-page::before,
            ytmusic-player-page::after {
                animation: none !important;
            }
            tp-yt-paper-spinner,
            .ytmusic-search-box[is-search-active],
            .ytmusic-immersive-header-renderer {
                filter: none !important;
            }
            ytmusic-carousel-shelf-renderer,
            ytmusic-shelf-renderer,
            ytmusic-responsive-list-item-renderer {
                content-visibility: auto;
                contain-intrinsic-size: auto 240px;
            }
            ytmusic-two-row-item-renderer,
            ytmusic-responsive-list-item-renderer,
            ytmusic-carousel-shelf-renderer {
                box-shadow: none !important;
                text-shadow: none !important;
                transition: none !important;
            }
        `;
        (document.head || document.documentElement).appendChild(estilo);
    };

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', inyectarEstilos, { once: true });
    } else {
        inyectarEstilos();
    }
})();
"#;

/// Hosts exactos permitidos bajo esquema `https://`.
const HOSTS_EXACTOS_PERMITIDOS: &[&str] = &[
    "music.youtube.com",
    "accounts.youtube.com",
    "consent.youtube.com",
    "accounts.google.com",
    "consent.google.com",
    "myaccount.google.com",
    "gds.google.com",
    "signin.google.com",
    "ogs.google.com",
    "www.google.com",
    "ssl.gstatic.com",
    "apis.google.com",
];

/// Prefijos regionales válidos de Google (por ejemplo `accounts.google.cl`, `accounts.google.com.ar`).
const PREFIJOS_REGIONALES_GOOGLE: &[&str] = &[
    "accounts.google.",
    "consent.google.",
    "myaccount.google.",
    "gds.google.",
];

/// Devuelve la ruta persistente del perfil de WebView2 para conservar la sesión Premium.
pub fn directorio_perfil() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("YoutubeMusicMicro").join("profile"))
        .unwrap_or_else(|| PathBuf::from("perfil_ytmusic"));

    let _ = std::fs::create_dir_all(&base);
    base
}

/// Extrae el host en minúsculas de una URL `https://` rechazando credenciales embebidas (`@`).
fn extraer_host_https(url: &str) -> Option<String> {
    let resto = url
        .trim()
        .strip_prefix("https://")
        .or_else(|| url.trim().strip_prefix("HTTPS://"))?;

    // Separar la autoridad (host[:puerto]) del path, query o fragmento.
    let autoridad = resto.split(['/', '?', '#']).next()?;
    if autoridad.is_empty() || autoridad.contains('@') {
        return None;
    }

    // Quitar el puerto si existe y validar que sea numérico.
    let host = match autoridad.split_once(':') {
        Some((h, puerto)) => {
            if puerto.is_empty() || !puerto.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            h
        }
        None => autoridad,
    };

    if host.is_empty()
        || host.starts_with('.')
        || host.ends_with('.')
        || host.contains("..")
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return None;
    }

    Some(host.to_ascii_lowercase())
}

/// Comprueba si un host corresponde a un dominio regional legítimo de autenticación de Google.
fn es_dominio_regional_google(host: &str, prefijos: &[&str]) -> bool {
    for prefijo in prefijos {
        if let Some(sufijo) = host.strip_prefix(prefijo) {
            if sufijo.is_empty() {
                return false;
            }
            let etiquetas: Vec<&str> = sufijo.split('.').collect();
            // Aceptar TLD simples o dobles (ej. `cl`, `es`, `com.ar`, `co.uk`) sin subdominios extraños.
            let valido = !etiquetas.is_empty()
                && etiquetas.len() <= 2
                && etiquetas.iter().all(|e| {
                    (2..=6).contains(&e.len()) && e.bytes().all(|b| b.is_ascii_lowercase())
                });
            if valido {
                return true;
            }
        }
    }
    false
}

/// Determina si una URL puede cargarse dentro del micro-navegador.
pub fn es_url_permitida(url: &str) -> bool {
    let limpia = url.trim();
    if limpia == "about:blank" {
        return true;
    }

    let Some(host) = extraer_host_https(limpia) else {
        return false;
    };

    if HOSTS_EXACTOS_PERMITIDOS.contains(&host.as_str()) {
        return true;
    }

    es_dominio_regional_google(&host, PREFIJOS_REGIONALES_GOOGLE)
}

/// Permite ventanas emergentes únicamente para flujos de autenticación de Google (OAuth/2FA/Passkeys).
pub fn es_url_auth_popup(url: &str) -> bool {
    let Some(host) = extraer_host_https(url.trim()) else {
        return false;
    };

    if matches!(
        host.as_str(),
        "accounts.google.com"
            | "accounts.youtube.com"
            | "consent.google.com"
            | "consent.youtube.com"
    ) {
        return true;
    }

    es_dominio_regional_google(&host, &["accounts.google.", "consent.google."])
}

/// Construye e inicializa el `WebContext` persistente y la instancia de `WebView2`.
pub fn crear_webview(
    window: &Window,
    proxy: EventLoopProxy<EventoApp>,
) -> wry::Result<(WebContext, WebView)> {
    let mut contexto = WebContext::new(Some(directorio_perfil()));

    let webview = WebViewBuilder::new_with_web_context(&mut contexto)
        .with_url(URL_INICIO)
        .with_devtools(cfg!(debug_assertions))
        .with_theme(Theme::Dark)
        .with_browser_extensions_enabled(false)
        .with_additional_browser_args(ARGUMENTOS_WEBVIEW2)
        .with_initialization_script(SCRIPT_OPTIMIZACION_YTM)
        .with_navigation_handler(|url| es_url_permitida(&url))
        .with_new_window_req_handler(|url, _features| {
            if es_url_auth_popup(&url) {
                NewWindowResponse::Allow
            } else {
                NewWindowResponse::Deny
            }
        })
        .with_document_title_changed_handler(move |titulo| {
            let _ = proxy.send_event(EventoApp::CambiarTitulo(titulo));
        })
        .build(window)?;

    Ok((contexto, webview))
}

/// Cambia el objetivo de consumo de memoria de WebView2 sin pausar el audio en reproducción.
pub fn aplicar_nivel_memoria(webview: &WebView, bajo: bool) {
    let nivel = if bajo {
        MemoryUsageLevel::Low
    } else {
        MemoryUsageLevel::Normal
    };
    let _ = webview.set_memory_usage_level(nivel);
}

/// Pulsa el botón de reproducir/pausar dentro de YouTube Music.
pub fn reproducir_pausar(webview: &WebView) {
    let _ = webview.evaluate_script(
        "(() => { const b = document.querySelector('#play-pause-button'); if (b) b.click(); })();",
    );
}

/// Pulsa el botón de siguiente canción dentro de YouTube Music.
pub fn siguiente_cancion(webview: &WebView) {
    let _ = webview.evaluate_script(
        "(() => { const b = document.querySelector('.next-button'); if (b) b.click(); })();",
    );
}

/// Pulsa el botón de canción anterior dentro de YouTube Music.
pub fn cancion_anterior(webview: &WebView) {
    let _ = webview.evaluate_script(
        "(() => { const b = document.querySelector('.previous-button'); if (b) b.click(); })();",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permite_youtube_music_y_dominios_google_auth() {
        assert!(es_url_permitida("https://music.youtube.com"));
        assert!(es_url_permitida("https://music.youtube.com/library/playlists"));
        assert!(es_url_permitida("https://accounts.google.com/signin/v2/identifier"));
        assert!(es_url_permitida("https://accounts.google.cl/ServiceLogin"));
        assert!(es_url_permitida("https://accounts.google.com.ar/o/oauth2/auth"));
        assert!(es_url_permitida("https://consent.google.com/m"));
        assert!(es_url_permitida("https://consent.youtube.com/d"));
        assert!(es_url_permitida("https://accounts.youtube.com/accounts/SetSID"));
        assert!(es_url_permitida("https://myaccount.google.com/"));
        assert!(es_url_permitida("https://myaccount.google.es/security"));
        assert!(es_url_permitida("about:blank"));
    }

    #[test]
    fn rechaza_esquemas_inseguros_y_dominios_falsos() {
        assert!(!es_url_permitida("http://music.youtube.com"));
        assert!(!es_url_permitida("javascript:alert(1)"));
        assert!(!es_url_permitida("https://evil-music.youtube.com"));
        assert!(!es_url_permitida("https://music.youtube.com.evil.com"));
        assert!(!es_url_permitida("https://music.youtube.com@evil.com/"));
        assert!(!es_url_permitida("https://accounts.google.com.evil.com"));
        assert!(!es_url_permitida("https://accounts.google.evil.com.ar"));
        assert!(!es_url_permitida("https://www.youtube.com/watch?v=dQw4w9WgXcQ"));
        assert!(!es_url_permitida("https://example.com"));
    }

    #[test]
    fn popups_solo_para_autenticacion() {
        assert!(es_url_auth_popup("https://accounts.google.com/o/oauth2/v2/auth"));
        assert!(es_url_auth_popup("https://accounts.google.cl/ServiceLogin"));
        assert!(es_url_auth_popup("https://accounts.youtube.com/accounts/CheckConnection"));
        assert!(es_url_auth_popup("https://consent.google.com/"));
        assert!(!es_url_auth_popup("https://music.youtube.com/watch?v=abc"));
        assert!(!es_url_auth_popup("https://myaccount.google.com/"));
        assert!(!es_url_auth_popup("https://evil.com/login"));
    }
}
