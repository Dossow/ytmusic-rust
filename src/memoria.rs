//! Utilidades de Windows para eficiencia energética (EcoQoS) y recorte de memoria del árbol WebView2.

use std::collections::HashSet;
use std::time::Duration;

use tao::event_loop::EventLoopProxy;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, OpenProcess, ProcessPowerThrottling,
    SetProcessInformation, SetProcessWorkingSetSize, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
    PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
};

use crate::tray::EventoApp;

/// Activa el modo de eficiencia energética (EcoQoS) en el proceso host en Rust.
pub fn activar_modo_eficiencia_actual() {
    let estado = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
    };

    unsafe {
        let _ = SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            (&estado as *const PROCESS_POWER_THROTTLING_STATE).cast(),
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        );
    }
}

/// Obtiene el PID raíz y todos sus descendientes directos o indirectos.
pub fn obtener_arbol_pids(pid_raiz: u32) -> Vec<u32> {
    let mut pares: Vec<(u32, u32)> = Vec::new();

    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return vec![pid_raiz];
        }

        let mut entrada: PROCESSENTRY32W = std::mem::zeroed();
        entrada.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entrada) != 0 {
            loop {
                pares.push((entrada.th32ProcessID, entrada.th32ParentProcessID));
                if Process32NextW(snapshot, &mut entrada) == 0 {
                    break;
                }
            }
        }

        CloseHandle(snapshot);
    }

    let mut incluidos: HashSet<u32> = HashSet::new();
    incluidos.insert(pid_raiz);

    let mut hubo_cambio = true;
    while hubo_cambio {
        hubo_cambio = false;
        for &(pid, ppid) in &pares {
            if incluidos.contains(&ppid) && incluidos.insert(pid) {
                hubo_cambio = true;
            }
        }
    }

    let mut resultado: Vec<u32> = incluidos.into_iter().collect();
    resultado.sort_unstable();
    resultado
}

/// Libera páginas de memoria frías del proceso actual y exclusivamente de sus procesos hijos.
///
/// Devuelve la cantidad de procesos recortados correctamente.
pub fn recortar_arbol_procesos() -> usize {
    let pid_actual = unsafe { GetCurrentProcessId() };
    let pids = obtener_arbol_pids(pid_actual);
    let mut recortados = 0_usize;

    for pid in pids {
        unsafe {
            if pid == pid_actual {
                if SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) != 0 {
                    recortados += 1;
                }
                continue;
            }

            let handle = OpenProcess(
                PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION,
                0,
                pid,
            );
            if handle.is_null() {
                continue;
            }

            if SetProcessWorkingSetSize(handle, usize::MAX, usize::MAX) != 0 {
                recortados += 1;
            }
            CloseHandle(handle);
        }
    }

    recortados
}

/// Lanza un hilo efímero que duerme los segundos indicados y dispara un recorte automático.
/// El hilo termina inmediatamente después de enviar el evento (sin polling ni carga en reposo).
pub fn programar_recorte_diferido(proxy: EventLoopProxy<EventoApp>, segundos: u64) {
    let _ = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(segundos));
        let _ = proxy.send_event(EventoApp::RecortarMemoria { forzado: false });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arbol_de_procesos_incluye_pid_actual_y_recorta() {
        let pid_actual = std::process::id();
        let pids = obtener_arbol_pids(pid_actual);
        assert!(pids.contains(&pid_actual));
        assert!(recortar_arbol_procesos() >= 1);
    }
}
