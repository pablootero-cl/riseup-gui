//! Idiomas: español (predeterminado) e inglés.
//!
//! El idioma elegido se guarda en `~/riseup/lang.txt` (`%APPDATA%\riseup`
//! en Windows) y se recuerda entre sesiones. Un global atómico permite que
//! los hilos en background (vpn.rs, doctor.rs, sudo.rs) traduzcan sus
//! mensajes con el idioma activo en cada momento.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

/// 0 = es, 1 = en.
static LANG: AtomicU8 = AtomicU8::new(0);

impl Lang {
    fn code(&self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
        }
    }

    /// Idioma guardado en disco (español si no existe o está corrupto).
    pub fn load() -> Lang {
        let l = std::fs::read_to_string(crate::vpn::data_dir().join("lang.txt"))
            .map(|s| {
                if s.trim() == "en" {
                    Lang::En
                } else {
                    Lang::Es
                }
            })
            .unwrap_or(Lang::Es);
        LANG.store(l as u8, Ordering::Relaxed);
        l
    }

    /// Marca `l` como activo (para todos los hilos) y lo guarda en disco.
    pub fn store(l: Lang) {
        LANG.store(l as u8, Ordering::Relaxed);
        let dir = crate::vpn::data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("lang.txt"), l.code());
    }

    /// Idioma activo ahora mismo.
    pub fn active() -> Lang {
        if LANG.load(Ordering::Relaxed) == 1 {
            Lang::En
        } else {
            Lang::Es
        }
    }

    /// Diccionario de textos del idioma.
    pub fn dict(&self) -> Dict {
        match self {
            Lang::Es => ES,
            Lang::En => EN,
        }
    }
}

/// Idioma activo ahora mismo (para hilos de fondo sin acceso al struct).
pub fn active() -> Lang {
    Lang::active()
}

/// Textos de la interfaz (todas las cadenas visibles).
#[derive(Clone, Copy)]
pub struct Dict {
    // ── Ayuda al pasar el ratón ──
    pub help_default: &'static str,
    pub help_city: &'static str,
    pub help_servers: &'static str,
    pub help_transport: &'static str,
    pub help_cipher: &'static str,
    pub help_keepalive: &'static str,
    pub help_verb: &'static str,
    pub help_connect: &'static str,
    pub help_disconnect: &'static str,
    pub help_renew: &'static str,
    pub help_refresh: &'static str,
    pub help_log: &'static str,
    pub help_status: &'static str,
    pub help_diag: &'static str,
    pub help_lang: &'static str,
    // ── Paneles ──
    pub ayuda: &'static str,
    pub subtitle: &'static str,
    pub servidor: &'static str,
    pub tunel: &'static str,
    pub acciones: &'static str,
    pub idioma: &'static str,
    pub name_elevacion: &'static str,
    pub keepalive_lbl: &'static str,
    pub random: &'static str,
    pub sin_servidores: &'static str,
    // ── Botones ──
    pub conectar: &'static str,
    pub desconectar: &'static str,
    pub renovar_cert: &'static str,
    pub actualizar_servidores: &'static str,
    pub ver_log: &'static str,
    pub diagnostico: &'static str,
    // ── Estado ──
    pub conectado: &'static str,
    pub desconectado: &'static str,
    pub row_servidor: &'static str,
    pub row_tun0: &'static str,
    pub row_ip_salida: &'static str,
    pub row_pid: &'static str,
    pub log_openvpn: &'static str,
    pub log_hint: &'static str,
    // ── Mensajes ──
    pub cargando_servidores: &'static str,
    pub tunel_activo_ext: &'static str,
    pub conectando_fmt: &'static str,
    pub conectado_fmt: &'static str,
    pub desconectando: &'static str,
    pub desconectado_msg: &'static str,
    pub renovando_cert: &'static str,
    pub certificado_renovado: &'static str,
    pub consultando_api: &'static str,
    pub servidores_fmt: &'static str,
    pub log_actualizado: &'static str,
    pub no_hay_servidores: &'static str,
    pub faltan_dependencias: &'static str,
    pub error_fmt: &'static str,
    // ── Transporte ──
    pub tr_tcp80: &'static str,
    pub tr_tcp1194: &'static str,
    pub tr_udp1194: &'static str,
    pub tr_udp53: &'static str,
    // ── Diagnóstico ──
    pub diag_title: &'static str,
    pub comprobando: &'static str,
    pub todo_en_orden: &'static str,
    pub instalar: &'static str,
    pub cerrar: &'static str,
    pub instalando: &'static str,
    // ── doctor.rs ──
    pub d_openvpn_missing: &'static str,
    pub d_openvpn_exe_missing: &'static str,
    pub d_curl_ok: &'static str,
    pub d_curl_missing: &'static str,
    pub d_nopasswd_ok: &'static str,
    pub d_prompt_fmt: &'static str,
    pub d_no_terminal: &'static str,
    pub d_api_ok: &'static str,
    pub d_api_fail: &'static str,
    pub d_uac: &'static str,
    // ── vpn.rs ──
    pub v_curl_missing_fmt: &'static str,
    pub v_curl_exit_fmt: &'static str,
    pub v_json_invalid_fmt: &'static str,
    pub v_gates_format: &'static str,
    pub v_b64_invalid_fmt: &'static str,
    pub v_api_empty: &'static str,
    pub v_cert_unexpected: &'static str,
    pub v_ca_unexpected: &'static str,
    pub v_no_init: &'static str,
    pub v_openvpn_fmt: &'static str,
    pub v_no_log: &'static str,
    // ── sudo.rs ──
    pub s_no_term: &'static str,
    pub s_open_term_fmt: &'static str,
    pub s_uac_fmt: &'static str,
}

const ES: Dict = Dict {
    help_default: "Pasa el ratón sobre cualquier control y aquí verás qué hace.",
    help_city: "Ciudad del servidor de entrada al túnel. «Random» elige uno al azar en cada conexión. Cuanto más cerca estés, menor latencia.",
    help_servers: "Gateways disponibles para la ciudad elegida (host — IP). Al pulsar uno, ese servidor se usa al conectar.",
    help_transport: "Cómo viaja el túnel:\n• TCP 80: se disfraza de tráfico web; atraviesa casi todos los firewalls.\n• TCP 1194: puerto estándar de OpenVPN; fiable, aunque algún ISP lo limita.\n• UDP 1194: el más rápido y con menos latencia; puede bloquearse en firewalls estrictos.\n• UDP 53: se disfraza de DNS; útil si todo lo demás está bloqueado.",
    help_cipher: "Cifrado del túnel:\n• AES-256-GCM: clave de 256 bits con autenticación; el estándar actual, sin penalización notable de velocidad.\n• AES-128-GCM: clave de 128 bits; algo más ligero, igualmente seguro.\n• *-CBC: modo clásico, algo menos eficiente.\n• CHACHA20-POLY1305: rápido en CPUs sin aceleración AES por hardware.",
    help_keepalive: "Formato «ping timeout»: enviar ping cada N segundos y, si no hay respuesta en T segundos, dar el túnel por muerto y reconectar. «10 20» = ping cada 10 s, corte a los 20 s.",
    help_verb: "Verbosidad del log de openvpn: 0 = silencio · 1 = solo errores · 2 = avisos · 3 = normal (recomendado) · 4 = depuración (muy detallado).",
    help_connect: "Abrir el túnel con el servidor, transporte y cifrado elegidos.",
    help_disconnect: "Cerrar el túnel actual.",
    help_renew: "Los certificados de Riseup caducan; renuévalos si la conexión empieza a fallar.",
    help_refresh: "Volver a consultar la API de Riseup para actualizar la lista de gateways.",
    help_log: "Mostrar las últimas líneas del log de openvpn.",
    help_status: "Estado del túnel: servidor en uso, IP interna (tun0), IP de salida a través del túnel y PID de openvpn.",
    help_diag: "Comprueba las dependencias (OpenVPN, curl, sudo, terminal y red) y ofrece instalar lo que falte.",
    help_lang: "Idioma de la interfaz. Se recuerda entre sesiones: lo que elijas aquí se mantiene siempre.",
    ayuda: "Ayuda",
    subtitle: "openvpn sobre eframe/egui",
    servidor: "SERVIDOR",
    tunel: "TÚNEL",
    acciones: "ACCIONES",
    idioma: "IDIOMA",
    name_elevacion: "Elevación",
    keepalive_lbl: "keepalive:",
    random: "Random",
    sin_servidores: "(sin servidores)",
    conectar: "Conectar",
    desconectar: "Desconectar",
    renovar_cert: "Renovar certificado",
    actualizar_servidores: "Actualizar servidores",
    ver_log: "Ver log",
    diagnostico: "Diagnóstico",
    conectado: "CONECTADO",
    desconectado: "DESCONECTADO",
    row_servidor: "Servidor",
    row_tun0: "tun0",
    row_ip_salida: "IP de salida",
    row_pid: "PID openvpn",
    log_openvpn: "LOG DE OPENVPN",
    log_hint: "(pulsa «Ver log» o conecta primero)",
    cargando_servidores: "Cargando servidores...",
    tunel_activo_ext: "túnel activo (externo)",
    conectando_fmt: "Conectando a {} ({})...",
    conectado_fmt: "Conectado: {}",
    desconectando: "Desconectando...",
    desconectado_msg: "Desconectado",
    renovando_cert: "Renovando certificado...",
    certificado_renovado: "Certificado renovado",
    consultando_api: "Consultando la API de Riseup...",
    servidores_fmt: "{} servidores disponibles",
    log_actualizado: "Log actualizado",
    no_hay_servidores: "No hay servidores; pulsa «Actualizar servidores».",
    faltan_dependencias: "Faltan dependencias — pulsa «Diagnóstico»",
    error_fmt: "Error: {}",
    tr_tcp80: "TCP 80 (disfraz web)",
    tr_tcp1194: "TCP 1194",
    tr_udp1194: "UDP 1194",
    tr_udp53: "UDP 53 (DNS)",
    diag_title: "Diagnóstico de dependencias",
    comprobando: "Comprobando dependencias...",
    todo_en_orden: "✓ Todo en orden",
    instalar: "Instalar",
    cerrar: "Cerrar",
    instalando: "Instalando... mira la terminal o el prompt de UAC",
    d_openvpn_missing: "openvpn no está instalado",
    d_openvpn_exe_missing: "openvpn.exe no encontrado (PATH ni Program Files)",
    d_curl_ok: "curl disponible",
    d_curl_missing: "curl no disponible",
    d_nopasswd_ok: "NOPASSWD activo: sin prompts de contraseña",
    d_prompt_fmt: "pedirá contraseña en {} (terminal)",
    d_no_terminal: "sin NOPASSWD y sin terminal para pedir la contraseña",
    d_api_ok: "la API de Riseup responde",
    d_api_fail: "sin respuesta de la API (¿sin red o firewall?)",
    d_uac: "UAC (prompt de Windows al elevar)",
    v_curl_missing_fmt: "curl no disponible: {}",
    v_curl_exit_fmt: "curl salió con {}",
    v_json_invalid_fmt: "JSON inválido: {}",
    v_gates_format: "formato de gateways inesperado",
    v_b64_invalid_fmt: "base64 inválido en {}: {}",
    v_api_empty: "la API de Riseup no devolvió servidores",
    v_cert_unexpected: "la API devolvió un certificado inesperado",
    v_ca_unexpected: "la API devolvió una CA inesperada",
    v_no_init: "openvpn no inicializó en 60 s",
    v_openvpn_fmt: "openvpn: {}",
    v_no_log: "(el log aún no existe)",
    s_no_term: "sudo pide contraseña pero no hay terminal disponible (instala xterm o gnome-terminal)",
    s_open_term_fmt: "no se pudo abrir {}: {}",
    s_uac_fmt: "elevación UAC: {}",
};

const EN: Dict = Dict {
    help_default: "Hover over any control and you'll see what it does here.",
    help_city: "City of the tunnel entry server. «Random» picks one at random on each connection. The closer you are, the lower the latency.",
    help_servers: "Gateways available for the chosen city (host — IP). Click one and that server is used when connecting.",
    help_transport: "How the tunnel travels:\n• TCP 80: disguises itself as web traffic; passes almost every firewall.\n• TCP 1194: OpenVPN's standard port; reliable, though some ISPs throttle it.\n• UDP 1194: the fastest with the least latency; may be blocked by strict firewalls.\n• UDP 53: disguises itself as DNS; useful when everything else is blocked.",
    help_cipher: "Tunnel encryption:\n• AES-256-GCM: 256-bit key with authentication; the current standard, with no noticeable speed penalty.\n• AES-128-GCM: 128-bit key; slightly lighter, equally secure.\n• *-CBC: classic mode, slightly less efficient.\n• CHACHA20-POLY1305: fast on CPUs without hardware AES acceleration.",
    help_keepalive: "«ping timeout» format: send a ping every N seconds and, if there's no answer within T seconds, consider the tunnel dead and reconnect. «10 20» = ping every 10 s, cut off at 20 s.",
    help_verb: "openvpn log verbosity: 0 = silent · 1 = errors only · 2 = warnings · 3 = normal (recommended) · 4 = debug (very detailed).",
    help_connect: "Open the tunnel with the chosen server, transport and encryption.",
    help_disconnect: "Close the current tunnel.",
    help_renew: "Riseup certificates expire; renew them if the connection starts failing.",
    help_refresh: "Query the Riseup API again to refresh the gateway list.",
    help_log: "Show the last lines of the openvpn log.",
    help_status: "Tunnel status: server in use, internal IP (tun0), exit IP through the tunnel and openvpn PID.",
    help_diag: "Checks the dependencies (OpenVPN, curl, sudo, terminal and network) and offers to install whatever is missing.",
    help_lang: "Interface language. Remembered between sessions: whatever you choose here will always be kept.",
    ayuda: "Help",
    subtitle: "openvpn on eframe/egui",
    servidor: "SERVER",
    tunel: "TUNNEL",
    acciones: "ACTIONS",
    idioma: "LANGUAGE",
    name_elevacion: "Elevation",
    keepalive_lbl: "keepalive:",
    random: "Random",
    sin_servidores: "(no servers)",
    conectar: "Connect",
    desconectar: "Disconnect",
    renovar_cert: "Renew certificate",
    actualizar_servidores: "Refresh servers",
    ver_log: "View log",
    diagnostico: "Diagnostics",
    conectado: "CONNECTED",
    desconectado: "DISCONNECTED",
    row_servidor: "Server",
    row_tun0: "tun0",
    row_ip_salida: "Exit IP",
    row_pid: "openvpn PID",
    log_openvpn: "OPENVPN LOG",
    log_hint: "(click «View log» or connect first)",
    cargando_servidores: "Loading servers...",
    tunel_activo_ext: "tunnel active (external)",
    conectando_fmt: "Connecting to {} ({})...",
    conectado_fmt: "Connected: {}",
    desconectando: "Disconnecting...",
    desconectado_msg: "Disconnected",
    renovando_cert: "Renewing certificate...",
    certificado_renovado: "Certificate renewed",
    consultando_api: "Querying the Riseup API...",
    servidores_fmt: "{} servers available",
    log_actualizado: "Log updated",
    no_hay_servidores: "No servers; click «Refresh servers».",
    faltan_dependencias: "Missing dependencies — click «Diagnostics»",
    error_fmt: "Error: {}",
    tr_tcp80: "TCP 80 (web disguise)",
    tr_tcp1194: "TCP 1194",
    tr_udp1194: "UDP 1194",
    tr_udp53: "UDP 53 (DNS)",
    diag_title: "Dependency diagnostics",
    comprobando: "Checking dependencies...",
    todo_en_orden: "✓ All good",
    instalar: "Install",
    cerrar: "Close",
    instalando: "Installing... check the terminal or the UAC prompt",
    d_openvpn_missing: "openvpn is not installed",
    d_openvpn_exe_missing: "openvpn.exe not found (PATH nor Program Files)",
    d_curl_ok: "curl available",
    d_curl_missing: "curl not available",
    d_nopasswd_ok: "NOPASSWD active: no password prompts",
    d_prompt_fmt: "will ask for the password in {} (terminal)",
    d_no_terminal: "no NOPASSWD and no terminal available to ask for the password",
    d_api_ok: "the Riseup API responds",
    d_api_fail: "no response from the API (no network or firewall?)",
    d_uac: "UAC (Windows prompt when elevating)",
    v_curl_missing_fmt: "curl not available: {}",
    v_curl_exit_fmt: "curl exited with {}",
    v_json_invalid_fmt: "invalid JSON: {}",
    v_gates_format: "unexpected gateway format",
    v_b64_invalid_fmt: "invalid base64 in {}: {}",
    v_api_empty: "the Riseup API returned no servers",
    v_cert_unexpected: "the API returned an unexpected certificate",
    v_ca_unexpected: "the API returned an unexpected CA",
    v_no_init: "openvpn did not initialize in 60 s",
    v_openvpn_fmt: "openvpn: {}",
    v_no_log: "(the log does not exist yet)",
    s_no_term: "sudo asks for a password but no terminal is available (install xterm or gnome-terminal)",
    s_open_term_fmt: "could not open {}: {}",
    s_uac_fmt: "UAC elevation: {}",
};