//! Lógica de RiseupVPN: API, configuración .ovpn y control de openvpn.
//! Basada en ~/riseup/riseup.sh (mismos endpoints, misma estructura de datos).

use crate::sudo;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const API_CERT: &str = "https://api.black.riseup.net/3/cert";
const API_CA: &str = "https://black.riseup.net/ca.crt";
pub const API_GATES: &str = "https://api.black.riseup.net/3/config/eip-service.json";
const IPIFY: &str = "https://api.ipify.org";

#[derive(Clone, Debug)]
pub struct Gateway {
    pub host: String,
    pub location: String,
    pub ip: String,
    /// Transportes openvpn anunciados, p.ej. "tcp/80", "udp/1194".
    #[allow(dead_code)]
    pub transports: Vec<String>,
}

#[derive(Clone)]
pub struct VpnOptions {
    pub cipher: String,
    pub keepalive: String,
    pub verb: u32,
}

#[derive(Clone, Default)]
pub struct StatusInfo {
    pub connected: bool,
    pub pid: Option<u32>,
    pub tun_ip: String,
    pub exit_ip: String,
}

/// Carpeta de datos: ~/riseup en Linux (compartida con el shell script),
/// %APPDATA%\riseup en Windows.
pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| "C:\\riseup".to_string());
        Path::new(&base).join("riseup")
    }
    #[cfg(not(windows))]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
        Path::new(&home).join("riseup")
    }
}

fn curl(args: &[&str]) -> Result<String, String> {
    let t = crate::i18n::active().dict();
    let out = Command::new("curl")
        .arg("-s")
        .arg("--max-time")
        .arg("25")
        .args(args)
        .output()
        .map_err(|e| t.v_curl_missing_fmt.replacen("{}", &e.to_string(), 1))?;
    if !out.status.success() {
        return Err(t.v_curl_exit_fmt.replacen("{}", &out.status.to_string(), 1));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn parse_gates(text: &str) -> Result<Vec<Gateway>, String> {
    let td = crate::i18n::active().dict();
    let v: Value =
        serde_json::from_str(text).map_err(|e| td.v_json_invalid_fmt.replacen("{}", &e.to_string(), 1))?;
    let obj = v.as_object().ok_or(td.v_gates_format)?;
    // La API devuelve {"gateways": [...]}; también se acepta {"gateways": {...}}
    // y un mapa directo {host: {...}}.
    let pairs: Vec<(String, Value)> = match obj.get("gateways") {
        Some(Value::Array(arr)) => arr
            .iter()
            .enumerate()
            .map(|(i, val)| {
                let h = val
                    .get("host")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("gateway-{i}"));
                (h, val.clone())
            })
            .collect(),
        Some(Value::Object(map)) => map
            .iter()
            .map(|(k, val)| (k.clone(), val.clone()))
            .collect(),
        _ => obj
            .iter()
            .map(|(k, val)| (k.clone(), val.clone()))
            .collect(),
    };
    let mut out = Vec::new();
    for (host, entry) in pairs {
        let entry_val = if let Value::String(s) = entry {
            let decoded = STANDARD
                .decode(s)
                .map_err(|e| td.v_b64_invalid_fmt.replacen("{}", &host, 1).replacen("{}", &e.to_string(), 1))?;
            serde_json::from_slice(&decoded).unwrap_or(Value::Null)
        } else {
            entry.clone()
        };
        let o = match entry_val.as_object() {
            Some(o) => o,
            None => continue,
        };
        let location = o
            .get("location")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        // Si la API no da IP, se usa el host como remote (nunca vacío).
        let ip = o
            .get("ip_address")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(host.as_str())
            .to_string();
        let mut transports = Vec::new();
        if let Some(tlist) = o
            .get("capabilities")
            .and_then(|c| c.get("transport"))
            .and_then(|t| t.as_array())
        {
            for t in tlist {
                if t.get("type").and_then(|v| v.as_str()) != Some("openvpn") {
                    continue;
                }
                let protos: Vec<&str> = t
                    .get("protocols")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|p| p.as_str()).collect())
                    .unwrap_or_default();
                if let Some(ports) = t.get("ports").and_then(|v| v.as_array()) {
                    for p in ports {
                        if let Some(port) = p.as_str() {
                            for proto in &protos {
                                transports.push(format!("{proto}/{port}"));
                            }
                        }
                    }
                }
            }
        }
        out.push(Gateway {
            host: host.clone(),
            location,
            ip,
            transports,
        });
    }
    Ok(out)
}

pub fn fetch_servers() -> Result<Vec<Gateway>, String> {
    let text = curl(&["-H", "Accept: application/json", API_GATES])?;
    let gates = parse_gates(&text)?;
    if gates.is_empty() {
        return Err(crate::i18n::active().dict().v_api_empty.to_string());
    }
    fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    fs::write(data_dir().join("gates.json"), text).map_err(|e| e.to_string())?;
    Ok(gates)
}

/// Usa la caché local si existe; si no, consulta la API.
pub fn load_or_fetch_servers() -> Result<Vec<Gateway>, String> {
    let p = data_dir().join("gates.json");
    let cached = fs::read_to_string(&p)
        .ok()
        .and_then(|t| parse_gates(&t).ok())
        .filter(|gs| !gs.is_empty());
    match cached {
        Some(gs) => Ok(gs),
        None => fetch_servers(),
    }
}

/// Pide certificado cliente + CA frescos (vencen ~cada 34 días) y los cachea.
pub fn fetch_cert() -> Result<(String, String), String> {
    let td = crate::i18n::active().dict();
    let pem = curl(&["-H", "Accept: text/html", API_CERT])?;
    if !pem.contains("BEGIN") {
        return Err(td.v_cert_unexpected.to_string());
    }
    let ca = curl(&[API_CA])?;
    if !ca.contains("BEGIN CERTIFICATE") {
        return Err(td.v_ca_unexpected.to_string());
    }
    fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    fs::write(data_dir().join("client.pem"), &pem).map_err(|e| e.to_string())?;
    fs::write(data_dir().join("ca.crt"), &ca).map_err(|e| e.to_string())?;
    Ok((pem, ca))
}

/// Extrae un bloque PEM por etiqueta (p.ej. "CERTIFICATE", "RSA PRIVATE KEY").
fn extract_pem_block(text: &str, label: &str) -> String {
    let begin = format!("-----BEGIN {label}-----");
    let end = format!("-----END {label}-----");
    match (text.find(&begin), text.find(&end)) {
        (Some(b), Some(e)) => text[b..e + end.len()].trim().to_string(),
        _ => String::new(),
    }
}

pub fn build_config(
    gw: &Gateway,
    proto: &str,
    port: &str,
    cert: &str,
    ca: &str,
    opts: &VpnOptions,
) -> String {
    // openvpn pide <cert> y <key> como bloques separados; el pem llega concatenado.
    let cert_block = extract_pem_block(cert, "CERTIFICATE");
    let mut key_block = extract_pem_block(cert, "RSA PRIVATE KEY");
    if key_block.is_empty() {
        key_block = extract_pem_block(cert, "PRIVATE KEY");
    }
    format!(
        "client\n\
         dev tun\n\
         proto {proto}\n\
         remote {ip} {port}\n\
         cipher {cipher}\n\
         data-ciphers {cipher}\n\
         <ca>\n{ca}\n</ca>\n\
         <cert>\n{cert}\n</cert>\n\
         <key>\n{key}\n</key>\n\
         remote-cert-tls server\n\
         nobind\n\
         persist-key\n\
         persist-tun\n\
         keepalive {keepalive}\n\
         verb {verb}\n",
        ip = gw.ip,
        proto = proto,
        port = port,
        cipher = opts.cipher,
        ca = ca.trim_end(),
        cert = cert_block.trim_end(),
        key = key_block.trim_end(),
        keepalive = opts.keepalive,
        verb = opts.verb,
    )
}

/// ¿Sigue vivo el proceso con `pid`?
#[cfg(not(windows))]
fn proc_alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(windows)]
fn proc_alive(pid: u32) -> bool {
    Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("openvpn"))
        .unwrap_or(false)
}

/// IP interna del túnel: tun0 en Linux; del log de openvpn en Windows.
#[cfg(not(windows))]
fn tun0_ipv4() -> String {
    Command::new("ip")
        .args(["-4", "-o", "addr", "show", "tun0"])
        .output()
        .ok()
        .and_then(|o| {
            let s = String::from_utf8_lossy(&o.stdout).to_string();
            let parts: Vec<&str> = s.split_whitespace().collect();
            parts
                .iter()
                .position(|w| *w == "inet")
                .and_then(|i| parts.get(i + 1))
                .map(|cidr| cidr.split('/').next().unwrap_or("").to_string())
        })
        .unwrap_or_default()
}

#[cfg(windows)]
fn tun0_ipv4() -> String {
    // El log de openvpn incluye una línea «... ifconfig <ip> ...».
    let txt = fs::read_to_string(data_dir().join("openvpn.log")).unwrap_or_default();
    txt.lines()
        .rev()
        .find_map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            words
                .iter()
                .position(|w| *w == "ifconfig")
                .and_then(|i| words.get(i + 1))
                .map(|s| s.to_string())
        })
        .unwrap_or_default()
}

fn exit_ip() -> String {
    curl(&["--max-time", "10", IPIFY]).unwrap_or_default()
}

/// Estado ligero (sin consultar IP de salida): pid + tun0.
pub fn quick_status() -> StatusInfo {
    let pidfile = data_dir().join("openvpn.pid");
    let pid = fs::read_to_string(&pidfile)
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok());
    let connected = pid.map(proc_alive).unwrap_or(false);
    let tun_ip = if connected {
        tun0_ipv4()
    } else {
        String::new()
    };
    StatusInfo {
        connected,
        pid,
        tun_ip,
        exit_ip: String::new(),
    }
}

/// Estado completo: pid + tun0 + IP de salida real.
pub fn full_status() -> StatusInfo {
    let mut s = quick_status();
    if s.connected {
        s.exit_ip = exit_ip();
    }
    s
}

/// Corta el túnel actual (pidfile compartido con el shell script).
/// Mata el openvpn como root: NOPASSWD o con prompt (terminal/UAC).
pub fn disconnect() -> Result<(), String> {
    let pidfile = data_dir().join("openvpn.pid");
    #[cfg(not(windows))]
    let script = {
        let pid = fs::read_to_string(&pidfile)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        match pid {
            Some(pid) => format!("kill {pid} 2>/dev/null || pkill -x openvpn"),
            None => "pkill -x openvpn".to_string(),
        }
    };
    #[cfg(windows)]
    let script = fs::read_to_string(&pidfile)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|pid| format!("taskkill /PID {pid} /F"))
        .unwrap_or_else(|| "taskkill /IM openvpn.exe /F".to_string());
    let _ = sudo::run_root(&script, false);
    let _ = fs::remove_file(&pidfile);
    Ok(())
}

/// Levanta el túnel: certificado fresco + config + openvpn como root.
/// Con NOPASSWD corre directo; sin él, pide la contraseña en una terminal
/// (Linux) o con UAC (Windows).
pub fn connect(
    gw: &Gateway,
    proto: &str,
    port: &str,
    opts: &VpnOptions,
) -> Result<StatusInfo, String> {
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let _ = disconnect();

    let (cert, ca) = fetch_cert()?;
    let cfg = build_config(gw, proto, port, &cert, &ca, opts);
    fs::write(dir.join("riseup.ovpn"), &cfg).map_err(|e| e.to_string())?;

    let log = dir.join("openvpn.log");
    let pidfile = dir.join("openvpn.pid");
    // «--log» trunca al abrir: no hace falta borrar el log viejo.
    // En Windows no se usa --daemon: el .bat elevado mantiene el proceso.
    #[cfg(not(windows))]
    let daemon = " --daemon";
    #[cfg(windows)]
    let daemon = "";
    let script = format!(
        "openvpn --config '{}' --writepid '{}' --log '{}'{}",
        dir.join("riseup.ovpn").display(),
        pidfile.display(),
        log.display(),
        daemon,
    );
    sudo::run_root(&script, false)?;

    // Espera a que openvpn complete la inicialización (máx. 60 s; sin
    // NOPASSWD parte del tiempo se va en escribir la contraseña).
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if Instant::now() > deadline {
            return Err(crate::i18n::active().dict().v_no_init.to_string());
        }
        let txt = read_log_lines(&log, 200).join("\n");
        if txt.contains("Initialization Sequence Completed") {
            break;
        }
        if txt.contains("Exiting due to fatal error") || txt.contains("AUTH_FAILED") {
            let last = txt.lines().last().unwrap_or("error").trim().to_string();
            return Err(format!("openvpn: {last}"));
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    Ok(full_status())
}

/// Últimas n líneas del log. El log es de root pero normalmente legible
/// (644): primero lectura directa; si no, sudo -n.
pub fn read_log_lines(log: &Path, n: usize) -> Vec<String> {
    if let Ok(txt) = fs::read_to_string(log) {
        let lines: Vec<String> = txt.lines().map(str::to_string).collect();
        let start = lines.len().saturating_sub(n);
        return lines[start..].to_vec();
    }
    match Command::new("sudo")
        .args(["-n", "tail", "-n", &n.to_string()])
        .arg(log)
        .output()
    {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(str::to_string)
            .collect(),
        _ => vec!["(el log aún no existe)".to_string()],
    }
}
