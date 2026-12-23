#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Punto de entrada del micro-navegador dedicado a YouTube Music.

mod browser;
mod memoria;
mod tray;

use std::time::{Duration, Instant};

use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, Theme, WindowBuilder};

use crate::browser::{
    aplicar_nivel_memoria, cancion_anterior, crear_webview, reproducir_pausar, siguiente_cancion,
    URL_INICIO,
};
use crate::tray::{generar_icono_rgba, BandejaSistema, EventoApp};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Activar EcoQoS en el proceso host para minimizar consumo energético y de CPU.
    memoria::activar_modo_eficiencia_actual();

    let event_loop = EventLoopBuilder::<EventoApp>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let proxy_loop = proxy.clone();

    let datos_icono = generar_icono_rgba();
    let icono_ventana = Icon::from_rgba(
        datos_icono.rgba.clone(),
        datos_icono.ancho,
        datos_icono.alto,
    )?;

    let window = WindowBuilder::new()
        .with_title("YouTube Music — Micro")
        .with_inner_size(LogicalSize::new(1100.0, 740.0))
        .with_min_inner_size(LogicalSize::new(420.0, 520.0))
        .with_theme(Some(Theme::Dark))
        .with_window_icon(Some(icono_ventana))
        .build(&event_loop)?;

    // Mantener vivos la bandeja del sistema y el WebContext durante toda la ejecución.
    let bandeja = BandejaSistema::crear(&datos_icono, proxy.clone())?;
    let (_web_context, webview) = crear_webview(&window, proxy)?;

    let mut ventana_visible = true;
    let mut memoria_baja_siempre = true;
    let mut ultimo_recorte: Option<Instant> = None;
    const COOLDOWN_RECORTE: Duration = Duration::from_secs(15);

    event_loop.run(move |event, _, control_flow| {
        // Dormir el hilo principal entre eventos para mantener el CPU en 0% en reposo.
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                // Iniciar en modo memoria mínima y programar un recorte tras la carga inicial.
                aplicar_nivel_memoria(&webview, true);
                memoria::programar_recorte_diferido(proxy_loop.clone(), 10);
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    // En lugar de cerrar el proceso, ocultar en la bandeja y bajar consumo de RAM.
                    window.set_visible(false);
                    ventana_visible = false;
                    aplicar_nivel_memoria(&webview, true);
                    memoria::programar_recorte_diferido(proxy_loop.clone(), 2);
                }
                WindowEvent::Focused(enfocada) => {
                    if !enfocada || memoria_baja_siempre {
                        aplicar_nivel_memoria(&webview, true);
                    } else if ventana_visible {
                        aplicar_nivel_memoria(&webview, false);
                    }
                }
                WindowEvent::Resized(_) => {
                    if window.is_minimized() {
                        aplicar_nivel_memoria(&webview, true);
                        memoria::programar_recorte_diferido(proxy_loop.clone(), 2);
                    }
                }
                _ => {}
            },
            Event::UserEvent(evento) => match evento {
                EventoApp::AlternarVentana => {
                    if ventana_visible {
                        window.set_visible(false);
                        ventana_visible = false;
                        aplicar_nivel_memoria(&webview, true);
                        memoria::programar_recorte_diferido(proxy_loop.clone(), 2);
                    } else {
                        window.set_visible(true);
                        window.set_minimized(false);
                        window.set_focus();
                        ventana_visible = true;
                        aplicar_nivel_memoria(&webview, memoria_baja_siempre);
                    }
                }
                EventoApp::ReproducirPausar => reproducir_pausar(&webview),
                EventoApp::Siguiente => siguiente_cancion(&webview),
                EventoApp::Anterior => cancion_anterior(&webview),
                EventoApp::IrAInicio => {
                    let _ = webview.load_url(URL_INICIO);
                }
                EventoApp::Recargar => {
                    let _ = webview.reload();
                }
                EventoApp::RecortarMemoria { forzado } => {
                    let en_cooldown = ultimo_recorte
                        .map(|t| t.elapsed() < COOLDOWN_RECORTE)
                        .unwrap_or(false);
                    if !forzado && en_cooldown {
                        return;
                    }
                    if forzado || memoria_baja_siempre || !ventana_visible || !window.is_focused() {
                        aplicar_nivel_memoria(&webview, true);
                    }
                    let _ = memoria::recortar_arbol_procesos();
                    ultimo_recorte = Some(Instant::now());
                }
                EventoApp::AlternarMemoriaBajaSiempre => {
                    let activado = bandeja.memoria_baja_activa();
                    memoria_baja_siempre = activado;
                    if activado || !ventana_visible || !window.is_focused() {
                        aplicar_nivel_memoria(&webview, true);
                    } else {
                        aplicar_nivel_memoria(&webview, false);
                    }
                }
                EventoApp::CambiarTitulo(titulo) => {
                    let texto = if titulo.trim().is_empty() {
                        "YouTube Music — Micro".to_string()
                    } else {
                        format!("{} — Micro", titulo.trim())
                    };
                    window.set_title(&texto);
                    bandeja.actualizar_tooltip(&texto);
                    if memoria_baja_siempre {
                        aplicar_nivel_memoria(&webview, true);
                    }
                }
                EventoApp::Salir => {
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}
