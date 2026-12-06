//! Silencio mientras el mod tapa la pantalla (arranque y viajes a los combates): detrás se oyen el
//! menú del juego, los avisos y la carga, y con la pantalla en negro suena a algo roto.
//! Se baja el volumen de la sesión de audio del propio juego en Windows y, al destaparse, vuelve poco
//! a poco. Va en su hilo (COM) y nunca toca el audio de otros programas.
//!
//! Windows recuerda el volumen de cada programa: si el juego se cierra en silencio, al volver sonaría
//! mudo. Por eso el volumen que tenía se apunta en `runtime/volumen.txt` mientras está bajado y, al
//! arrancar, si el archivo sigue ahí, se devuelve.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::time::Duration;

use windows::Win32::Media::Audio::{
    IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::core::Interface;

/// Lo pide la capa que tapa (overlay): silencio mientras sea true.
pub static SILENCIO: AtomicBool = AtomicBool::new(false);

/// User-configured volume (0..=100), or -1 to keep the existing Windows session volume.
static VOLUMEN_OBJETIVO: AtomicI32 = AtomicI32::new(-1);
/// Current unmuted volume percentage (0..=100) shown in the Options menu.
static VOLUMEN_ACTUAL: AtomicU32 = AtomicU32::new(100);

/// Sets the target master volume (0..=100) for the game's Windows audio session.
pub fn set_volumen(pct: u8) {
    let pct = pct.min(100);
    VOLUMEN_OBJETIVO.store(pct as i32, Ordering::Relaxed);
    VOLUMEN_ACTUAL.store(pct as u32, Ordering::Relaxed);
}

/// Returns the current unmuted volume percentage (0..=100).
pub fn volumen_actual() -> u8 {
    let target = VOLUMEN_OBJETIVO.load(Ordering::Relaxed);
    if target >= 0 {
        target.min(100) as u8
    } else {
        VOLUMEN_ACTUAL.load(Ordering::Relaxed).min(100) as u8
    }
}

/// Bajar es casi de golpe; subir, despacio (como el fundido de la imagen).
const BAJADA_S: f32 = 0.15;
const SUBIDA_S: f32 = 1.5;
const PASO: Duration = Duration::from_millis(40);

/// Sesiones de audio de este proceso en el altavoz por defecto (normalmente una).
fn sesiones() -> Vec<ISimpleAudioVolume> {
    let pid = unsafe { GetCurrentProcessId() };
    let r: windows::core::Result<Vec<ISimpleAudioVolume>> = (|| unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let man: IAudioSessionManager2 = dev.Activate(CLSCTX_ALL, None)?;
        let lista = man.GetSessionEnumerator()?;
        let mut v = vec![];
        for i in 0..lista.GetCount()? {
            let s = lista.GetSession(i)?;
            if s.cast::<IAudioSessionControl2>().and_then(|c| c.GetProcessId()).is_ok_and(|p| p == pid)
                && let Ok(vol) = s.cast::<ISimpleAudioVolume>()
            {
                v.push(vol);
            }
        }
        Ok(v)
    })();
    r.unwrap_or_default()
}

pub fn iniciar(root: PathBuf, inicial: Option<u8>) {
    if let Some(pct) = inicial {
        set_volumen(pct);
    }
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let nota = root.join("runtime").join("volumen.txt");
        // Volumen de antes de bajarlo; si quedó apuntado de una sesión que se cerró en silencio, se
        // empieza abajo para devolverlo.
        let mut antes: Option<f32> = std::fs::read_to_string(&nota).ok().and_then(|s| s.trim().parse().ok());
        let mut nivel: f32 = if antes.is_some() { 0.0 } else { 1.0 };
        let mut buscadas = std::time::Instant::now() - Duration::from_secs(10);
        let mut vols: Vec<ISimpleAudioVolume> = vec![];
        let mut aplicado: Option<f32> = None;
        loop {
            std::thread::sleep(PASO);
            let objetivo = if SILENCIO.load(Ordering::Relaxed) { 0.0 } else { 1.0 };
            let usuario = VOLUMEN_OBJETIVO.load(Ordering::Relaxed);
            let moviendo = (nivel - objetivo).abs() >= f32::EPSILON;
            let cambia_usuario = usuario >= 0 && aplicado.is_none_or(|a| (a - (usuario as f32 / 100.0) * nivel).abs() > 0.001);
            if !moviendo && !cambia_usuario && !vols.is_empty() {
                continue;
            }
            // La sesión del juego aparece cuando empieza a sonar algo: se busca de nuevo cada 2 s.
            if vols.is_empty() && buscadas.elapsed() > Duration::from_secs(2) {
                vols = sesiones();
                buscadas = std::time::Instant::now();
                if let Some(primera) = vols.first() {
                    let actual = unsafe { primera.GetMasterVolume() }.unwrap_or(1.0).clamp(0.0, 1.0);
                    if usuario < 0 {
                        let base_v = antes.unwrap_or(actual);
                        VOLUMEN_ACTUAL.store((base_v * 100.0).round().clamp(0.0, 100.0) as u32, Ordering::Relaxed);
                        if !moviendo {
                            aplicado = Some(actual);
                        }
                    }
                }
            }
            let Some(primera) = vols.first() else { continue };
            if moviendo && antes.is_none() {
                let v = if usuario >= 0 { usuario as f32 / 100.0 } else { unsafe { primera.GetMasterVolume() }.unwrap_or(1.0) };
                antes = Some(v);
                let _ = std::fs::write(&nota, format!("{v}"));
            }
            if moviendo {
                let dt = PASO.as_secs_f32();
                nivel = if objetivo < nivel { (nivel - dt / BAJADA_S).max(0.0) } else { (nivel + dt / SUBIDA_S).min(1.0) };
            }
            let base = if usuario >= 0 {
                let v = usuario as f32 / 100.0;
                if antes.is_some_and(|a| (a - v).abs() > 0.001) {
                    antes = Some(v);
                    let _ = std::fs::write(&nota, format!("{v}"));
                }
                v
            } else {
                antes.unwrap_or_else(|| unsafe { primera.GetMasterVolume() }.unwrap_or(1.0))
            };
            let deseado = (base * nivel).clamp(0.0, 1.0);
            if moviendo || aplicado.is_none_or(|a| (a - deseado).abs() > 0.001) {
                let mut fallo = false;
                for v in &vols {
                    fallo |= unsafe { v.SetMasterVolume(deseado, std::ptr::null()) }.is_err();
                }
                if fallo {
                    vols.clear();
                    aplicado = None;
                } else {
                    aplicado = Some(deseado);
                }
            }
            if nivel >= 1.0 && antes.is_some() {
                antes = None;
                let _ = std::fs::remove_file(&nota);
            }
        }
    });
}
