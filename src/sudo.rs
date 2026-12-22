//! Elevación de privilegios: ejecuta comandos como root usando
//! NOPASSWD si existe, o pidiendo la contraseña (terminal en Linux,
//! prompt UAC en Windows). Así la GUI funciona en ambas máquinas.

use std::process::Command;

/// True si `sudo -n` funciona sin contraseña (entrada NOPASSWD).
#[cfg(unix)]
pub fn has_nopasswd() -> bool {
    Command::new("sudo")
        .args(["-n", "true"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Ejecuta `script` como root con `sudo -n` (solo si hay NOPASSWD).
/// True si se ejecutó sin prompt.
#[cfg(unix)]
fn sudo_nopass(script: &str) -> bool {
    Command::new("sudo")
        .args(["-n", "sh", "-c", script])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Emuladores de terminal conocidos, en orden de preferencia.
#[cfg(unix)]
const TERMINALS: [&str; 7] = [
    "gnome-terminal",
    "xfce4-terminal",
    "konsole",
    "xterm",
    "alacritty",
    "kitty",
    "st",
];

/// Primer terminal disponible en el PATH (o None).
#[cfg(unix)]
pub fn find_terminal() -> Option<&'static str> {
    let paths = std::env::var_os("PATH")?;
    TERMINALS
        .iter()
        .copied()
        .find(|t| std::env::split_paths(&paths).any(|d| d.join(t).is_file()))
}

/// Ejecuta `script` como root: con NOPASSWD si existe; si no, abre una
/// terminal que pide la contraseña (Linux) o un prompt UAC (Windows).
///
/// Con `keep_open`, la terminal queda abierta hasta pulsar Enter
/// (para que se vea la salida de instalaciones).
#[cfg(unix)]
pub fn run_root(script: &str, keep_open: bool) -> Result<(), String> {
    if sudo_nopass(script) {
        return Ok(());
    }
    let term = find_terminal()
        .ok_or_else(|| crate::i18n::active().dict().s_no_term.to_string())?;
    let inner = if keep_open {
        format!("{script}; echo; read -r _")
    } else {
        script.to_string()
    };
    // argv del emulador + `sudo sh -c <inner>`.
    let mut argv: Vec<String> = vec!["sudo".into(), "sh".into(), "-c".into(), inner.clone()];
    let prefix: &[&str] = match term {
        "gnome-terminal" => &["--title", "Riseup VPN", "--"],
        "xfce4-terminal" => &["-x"],
        "konsole" => &["--title", "Riseup VPN", "-e"],
        "xterm" | "alacritty" => &["-e"],
        // kitty y st ejecutan el comando directamente.
        _ => &[],
    };
    let mut full: Vec<String> = prefix.iter().map(|s| s.to_string()).collect();
    full.append(&mut argv);
    Command::new(term)
        .args(&full)
        .spawn()
        .map(|_| ())
        .map_err(|e| crate::i18n::active().dict().s_open_term_fmt.replacen("{}", term, 1).replacen("{}", &e.to_string(), 1))
}

/// Windows: escribe el script a un .bat y lo eleva con UAC.
#[cfg(windows)]
pub fn run_root(script: &str, keep_open: bool) -> Result<(), String> {
    let dir = crate::vpn::data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let bat = dir.join("run-root.bat");
    let body = if keep_open {
        format!("@echo off\r\n{script}\r\npause\r\n")
    } else {
        format!("@echo off\r\n{script}\r\n")
    };
    std::fs::write(&bat, body).map_err(|e| e.to_string())?;
    let bat = bat.display().to_string();
    let style = if keep_open { "Normal" } else { "Hidden" };
    let ps = format!("Start-Process -FilePath '{bat}' -Verb RunAs -WindowStyle {style}");
    Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps])
        .output()
        .map(|_| ())
        .map_err(|e| crate::i18n::active().dict().s_uac_fmt.replacen("{}", &e.to_string(), 1))
}

/// Abre una URL en el navegador predeterminado.
#[cfg(unix)]
pub fn open_url(url: &str) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn open_url(url: &str) -> Result<(), String> {
    Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
