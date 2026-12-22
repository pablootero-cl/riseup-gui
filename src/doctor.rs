//! Diagnóstico de dependencias: comprueba openvpn, curl, sudo/elevación,
//! terminal y red, y ofrece instalar lo que falte.

// En Windows la elevación es UAC y no se usa sudo.
#[cfg(unix)]
use crate::sudo;

/// Cómo instalar la dependencia que falta.
#[derive(Clone)]
pub enum Fix {
    /// Comando a ejecutar como root (Linux: terminal; Windows: UAC).
    /// Solo se construye en Linux.
    #[allow(dead_code)]
    Cmd(String),
    /// URL a abrir (página de descarga del instalador).
    /// Solo se construye en Windows.
    #[allow(dead_code)]
    Url(String),
}

/// Resultado de una comprobación.
pub struct Check {
    pub name: String,
    pub ok: bool,
    pub detail: String,
    /// Arreglo sugerido, si hay alguno.
    pub fix: Option<Fix>,
}

/// True si falta algo crítico (sin openvpn no hay túnel posible).
pub fn critical(checks: &[Check]) -> bool {
    checks.iter().any(|c| !c.ok && c.name == "OpenVPN")
}

/// Primera línea de stdout de `cmd args`, si existe y funciona.
fn version_of(cmd: &str, args: &[&str]) -> Option<String> {
    let o = std::process::Command::new(cmd).args(args).output().ok()?;
    if !o.status.success() {
        return None;
    }
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .next()
        .map(|s| s.to_string())
}

/// Busca openvpn.exe en el PATH y en ubicaciones comunes (Windows).
#[cfg(windows)]
fn find_openvpn_exe() -> Option<String> {
    if let Ok(paths) = std::env::var("PATH") {
        for d in paths.split(';') {
            let p = std::path::Path::new(d).join("openvpn.exe");
            if p.is_file() {
                return Some(p.display().to_string());
            }
        }
    }
    [
        "C:\\Program Files\\OpenVPN\\bin\\openvpn.exe",
        "C:\\Program Files (x86)\\OpenVPN\\bin\\openvpn.exe",
    ]
    .iter()
    .map(|p| std::path::Path::new(*p))
    .find(|p| p.is_file())
    .map(|p| p.display().to_string())
}

/// Ejecuta todas las comprobaciones.
pub fn run() -> Vec<Check> {
    let d = crate::i18n::active().dict();
    let mut checks: Vec<Check> = Vec::new();

    // ── OpenVPN ──
    #[cfg(unix)]
    match version_of("openvpn", &["--version"]) {
        Some(v) => checks.push(Check {
            name: "OpenVPN".into(),
            ok: true,
            detail: v,
            fix: None,
        }),
        None => checks.push(Check {
            name: "OpenVPN".into(),
            ok: false,
            detail: d.d_openvpn_missing.into(),
            fix: Some(Fix::Cmd("sudo apt install -y openvpn".into())),
        }),
    }
    #[cfg(windows)]
    match find_openvpn_exe() {
        Some(p) => checks.push(Check {
            name: "OpenVPN".into(),
            ok: true,
            detail: p,
            fix: None,
        }),
        None => checks.push(Check {
            name: "OpenVPN".into(),
            ok: false,
            detail: d.d_openvpn_exe_missing.into(),
            fix: Some(Fix::Url("https://openvpn.net/community-downloads/".into())),
        }),
    }

    // ── curl (consultas a la API de Riseup) ──
    match version_of("curl", &["--version"]) {
        Some(_) => checks.push(Check {
            name: "curl".into(),
            ok: true,
            detail: d.d_curl_ok.into(),
            fix: None,
        }),
        None => {
            #[cfg(unix)]
            let fix = Some(Fix::Cmd("sudo apt install -y curl".into()));
            #[cfg(windows)]
            let fix = Some(Fix::Url("https://curl.se/windows/".into()));
            checks.push(Check {
                name: "curl".into(),
                ok: false,
                detail: d.d_curl_missing.into(),
                fix,
            });
        }
    }

    // ── Elevación ──
    #[cfg(unix)]
    if sudo::has_nopasswd() {
        checks.push(Check {
            name: "sudo".into(),
            ok: true,
            detail: d.d_nopasswd_ok.into(),
            fix: None,
        });
    } else if let Some(t) = sudo::find_terminal() {
        checks.push(Check {
            name: "sudo".into(),
            ok: true,
            detail: d.d_prompt_fmt.replacen("{}", t, 1),
            fix: None,
        });
    } else {
        checks.push(Check {
            name: "sudo".into(),
            ok: false,
            detail: d.d_no_terminal.into(),
            fix: Some(Fix::Cmd("sudo apt install -y xterm".into())),
        });
    }
    #[cfg(windows)]
    checks.push(Check {
        name: d.name_elevacion.into(),
        ok: true,
        detail: d.d_uac.into(),
        fix: None,
    });

    // ── Red / API de Riseup ──
    let api_ok = std::process::Command::new("curl")
        .args(["-s", "--max-time", "8", crate::vpn::API_GATES])
        .output()
        .map(|o| o.status.success() && !o.stdout.is_empty())
        .unwrap_or(false);
    checks.push(Check {
        name: "API Riseup".into(),
        ok: api_ok,
        detail: if api_ok {
            d.d_api_ok.into()
        } else {
            d.d_api_fail.into()
        },
        fix: None,
    });

    checks
}
