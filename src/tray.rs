//! Gestión del ícono de la bandeja del sistema, el menú contextual y los eventos de la aplicación.

use std::sync::Arc;

use tao::event_loop::EventLoopProxy;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// Eventos internos enviados hacia el bucle principal de `tao`.
#[derive(Debug, Clone)]
pub enum EventoApp {
    /// Muestra u oculta la ventana principal.
    AlternarVentana,
    /// Alterna entre reproducir y pausar la canción actual.
    ReproducirPausar,
    /// Avanza a la siguiente canción.
    Siguiente,
    /// Regresa a la canción anterior.
    Anterior,
    /// Navega de vuelta a la página principal de YouTube Music.
    IrAInicio,
    /// Recarga la página para liberar memoria acumulada por la sesión web.
    Recargar,
    /// Recorta las páginas frías de RAM del proceso actual y sus hijos WebView2.
    RecortarMemoria { forzado: bool },
    /// Activa o desactiva mantener el nivel de memoria bajo de forma permanente.
    AlternarMemoriaBajaSiempre,
    /// Actualiza el título de la ventana y la bandeja según la canción actual.
    CambiarTitulo(String),
    /// Cierra completamente la aplicación.
    Salir,
}

/// Datos de imagen RGBA sin comprimir reutilizables para ventana y bandeja.
pub struct DatosIcono {
    pub rgba: Vec<u8>,
    pub ancho: u32,
    pub alto: u32,
}

/// Genera en memoria un ícono circular rojo de 32×32 con triángulo blanco de reproducción.
pub fn generar_icono_rgba() -> DatosIcono {
    const TAM: u32 = 32;
    let mut rgba = Vec::with_capacity((TAM * TAM * 4) as usize);

    let centro = 15.5_f32;
    let radio_exterior = 15.0_f32;
    let radio_anillo = 12.6_f32;
    let radio_interior = 11.4_f32;

    // Vértices del triángulo blanco de reproducción centrado visualmente.
    let p1 = (12.2_f32, 9.6_f32);
    let p2 = (12.2_f32, 22.4_f32);
    let p3 = (22.6_f32, 16.0_f32);

    for y in 0..TAM {
        for x in 0..TAM {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = px - centro;
            let dy = py - centro;
            let dist = (dx * dx + dy * dy).sqrt();

            // Antialiasing suave en el borde exterior del círculo.
            let alpha_circulo = ((radio_exterior - dist) + 0.5).clamp(0.0, 1.0);
            if alpha_circulo <= 0.0 {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            // Mezcla para el anillo blanco interior y el triángulo central.
            let es_anillo = ((dist - radio_interior) + 0.5).clamp(0.0, 1.0)
                * ((radio_anillo - dist) + 0.5).clamp(0.0, 1.0);
            let es_triangulo = cobertura_triangulo(px, py, p1, p2, p3);
            let mezcla_blanco = es_anillo.max(es_triangulo).clamp(0.0, 1.0);

            // Color rojo estilo YouTube Music (#FF0000) mezclado con blanco (#FFFFFF).
            let r = (255.0_f32).round() as u8;
            let g = (255.0_f32 * mezcla_blanco).round() as u8;
            let b = (255.0_f32 * mezcla_blanco).round() as u8;
            let a = (255.0_f32 * alpha_circulo).round() as u8;

            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }

    DatosIcono {
        rgba,
        ancho: TAM,
        alto: TAM,
    }
}

/// Calcula si el punto está dentro del triángulo usando el signo del producto cruz.
fn producto_cruz(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    (px - b.0) * (a.1 - b.1) - (a.0 - b.0) * (py - b.1)
}

/// Devuelve 1.0 dentro del triángulo y 0.0 fuera (con suavizado simple de borde 3×3).
fn cobertura_triangulo(px: f32, py: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    let mut dentro = 0.0_f32;
    let offsets = [-0.25_f32, 0.25_f32];
    for oy in offsets {
        for ox in offsets {
            let sx = px + ox;
            let sy = py + oy;
            let d1 = producto_cruz(sx, sy, a, b);
            let d2 = producto_cruz(sx, sy, b, c);
            let d3 = producto_cruz(sx, sy, c, a);
            let tiene_neg = (d1 < 0.0) || (d2 < 0.0) || (d3 < 0.0);
            let tiene_pos = (d1 > 0.0) || (d2 > 0.0) || (d3 > 0.0);
            if !(tiene_neg && tiene_pos) {
                dentro += 0.25;
            }
        }
    }
    dentro
}

/// Mantiene vivo el ícono de bandeja y las referencias a los elementos del menú.
pub struct BandejaSistema {
    tray_icon: TrayIcon,
    check_memoria_baja: CheckMenuItem,
}

impl BandejaSistema {
    /// Crea el ícono de la bandeja del sistema y registra los manejadores hacia el `EventLoopProxy`.
    pub fn crear(
        icono_datos: &DatosIcono,
        proxy: EventLoopProxy<EventoApp>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let menu = Menu::new();

        let item_alternar = MenuItem::new("Mostrar / Ocultar", true, None);
        let sep1 = PredefinedMenuItem::separator();
        let item_play_pause = MenuItem::new("Reproducir / Pausar", true, None);
        let item_siguiente = MenuItem::new("Siguiente canción", true, None);
        let item_anterior = MenuItem::new("Canción anterior", true, None);
        let sep2 = PredefinedMenuItem::separator();
        let item_inicio = MenuItem::new("Volver a YouTube Music", true, None);
        let item_liberar_ram = MenuItem::new("Liberar RAM ahora", true, None);
        let item_recargar = MenuItem::new("Recargar (liberar RAM)", true, None);
        let check_memoria_baja =
            CheckMenuItem::new("Modo memoria mínima siempre", true, true, None);
        let sep3 = PredefinedMenuItem::separator();
        let item_salir = MenuItem::new("Salir", true, None);

        menu.append(&item_alternar)?;
        menu.append(&sep1)?;
        menu.append(&item_play_pause)?;
        menu.append(&item_siguiente)?;
        menu.append(&item_anterior)?;
        menu.append(&sep2)?;
        menu.append(&item_inicio)?;
        menu.append(&item_liberar_ram)?;
        menu.append(&item_recargar)?;
        menu.append(&check_memoria_baja)?;
        menu.append(&sep3)?;
        menu.append(&item_salir)?;

        let id_alternar = item_alternar.id().clone();
        let id_play_pause = item_play_pause.id().clone();
        let id_siguiente = item_siguiente.id().clone();
        let id_anterior = item_anterior.id().clone();
        let id_inicio = item_inicio.id().clone();
        let id_liberar_ram = item_liberar_ram.id().clone();
        let id_recargar = item_recargar.id().clone();
        let id_memoria_baja = check_memoria_baja.id().clone();
        let id_salir = item_salir.id().clone();

        let proxy_menu = proxy.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |evento: MenuEvent| {
            let id = evento.id;
            let app_event = if id == id_alternar {
                Some(EventoApp::AlternarVentana)
            } else if id == id_play_pause {
                Some(EventoApp::ReproducirPausar)
            } else if id == id_siguiente {
                Some(EventoApp::Siguiente)
            } else if id == id_anterior {
                Some(EventoApp::Anterior)
            } else if id == id_inicio {
                Some(EventoApp::IrAInicio)
            } else if id == id_liberar_ram {
                Some(EventoApp::RecortarMemoria { forzado: true })
            } else if id == id_recargar {
                Some(EventoApp::Recargar)
            } else if id == id_memoria_baja {
                Some(EventoApp::AlternarMemoriaBajaSiempre)
            } else if id == id_salir {
                Some(EventoApp::Salir)
            } else {
                None
            };

            if let Some(ev) = app_event {
                let _ = proxy_menu.send_event(ev);
            }
        })));

        TrayIconEvent::set_event_handler(Some(move |evento: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = evento
            {
                let _ = proxy.send_event(EventoApp::AlternarVentana);
            }
        }));

        let icono_bandeja = Icon::from_rgba(
            icono_datos.rgba.clone(),
            icono_datos.ancho,
            icono_datos.alto,
        )?;

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("YouTube Music — Micro")
            .with_icon(icono_bandeja)
            .build()?;

        Ok(Self {
            tray_icon,
            check_memoria_baja,
        })
    }

    /// Indica si la opción "Modo memoria mínima siempre" está marcada en el menú.
    pub fn memoria_baja_activa(&self) -> bool {
        self.check_memoria_baja.is_checked()
    }

    /// Actualiza el texto emergente del ícono en la bandeja del sistema.
    pub fn actualizar_tooltip(&self, texto: &str) {
        let _ = self.tray_icon.set_tooltip(Some(texto));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icono_tiene_dimensiones_y_pixeles_visibles() {
        let icono = generar_icono_rgba();
        assert_eq!(icono.ancho, 32);
        assert_eq!(icono.alto, 32);
        assert_eq!(icono.rgba.len(), 32 * 32 * 4);

        // El centro debe tener píxeles opacos (triángulo blanco) y la esquina ser transparente.
        let alpha_esquina = icono.rgba[3];
        assert_eq!(alpha_esquina, 0);

        let idx_centro = ((16 * 32 + 16) * 4) as usize;
        assert_eq!(icono.rgba[idx_centro + 3], 255);
    }
}
