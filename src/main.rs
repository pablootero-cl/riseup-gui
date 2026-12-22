//! Riseup VPN GUI — interfaz eframe/egui para controlar openvpn contra
//! los servidores de RiseupVPN (misma lógica que ~/riseup/riseup.sh).

mod doctor;
mod i18n;
mod sudo;
mod vpn;

use eframe::egui;
use i18n::Lang;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CIPHERS: [&str; 5] = [
    "AES-256-GCM",
    "AES-128-GCM",
    "AES-256-CBC",
    "AES-128-CBC",
    "CHACHA20-POLY1305",
];

#[derive(Clone, PartialEq)]
enum Transport {
    Tcp80,
    Tcp1194,
    Udp1194,
    Udp53,
}

impl Transport {
    fn label(&self, t: &i18n::Dict) -> &'static str {
        match self {
            Transport::Tcp80 => t.tr_tcp80,
            Transport::Tcp1194 => t.tr_tcp1194,
            Transport::Udp1194 => t.tr_udp1194,
            Transport::Udp53 => t.tr_udp53,
        }
    }

    fn proto_port(&self) -> (&'static str, &'static str) {
        match self {
            Transport::Tcp80 => ("tcp", "80"),
            Transport::Tcp1194 => ("tcp", "1194"),
            Transport::Udp1194 => ("udp", "1194"),
            Transport::Udp53 => ("udp", "53"),
        }
    }
}

enum Event {
    Servers(Vec<vpn::Gateway>),
    Connected(vpn::StatusInfo, String),
    Status(vpn::StatusInfo),
    Log(Vec<String>),
    Diag(Vec<doctor::Check>),
    Info(String),
    Error(String),
    Busy(bool),
}

struct RiseupApp {
    lang: Lang,
    gateways: Vec<vpn::Gateway>,
    city: String,
    server_idx: Option<usize>,
    transport: Transport,
    cipher: String,
    keepalive: String,
    verb: u32,
    status: vpn::StatusInfo,
    desc: String,
    log: Vec<String>,
    message: String,
    hover_help: String,
    busy: bool,
    pending_connect: bool,
    diag: Vec<doctor::Check>,
    show_diag: bool,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    last_poll: Instant,
}

impl RiseupApp {
    fn new(auto_connect: bool, lang: Lang) -> Self {
        let (tx, rx) = channel();
        let mut app = Self {
            lang,
            gateways: Vec::new(),
            city: "Random".to_string(),
            server_idx: None,
            transport: Transport::Tcp80,
            cipher: "AES-256-GCM".to_string(),
            keepalive: "10 20".to_string(),
            verb: 3,
            status: vpn::StatusInfo::default(),
            desc: String::new(),
            log: Vec::new(),
            message: lang.dict().cargando_servidores.to_string(),
            hover_help: lang.dict().help_default.to_string(),
            busy: true,
            pending_connect: auto_connect,
            diag: Vec::new(),
            show_diag: false,
            tx: tx.clone(),
            rx,
            last_poll: Instant::now(),
        };
        app.status = vpn::quick_status();
        if app.status.connected {
            app.desc = lang.dict().tunel_activo_ext.to_string();
        }
        let tx2 = tx.clone();
        std::thread::spawn(move || {
            match vpn::load_or_fetch_servers() {
                Ok(gs) => {
                    let _ = tx2.send(Event::Servers(gs));
                }
                Err(e) => {
                    let _ = tx2.send(Event::Error(e));
                }
            }
            let _ = tx2.send(Event::Busy(false));
        });

        // Diagnóstico de dependencias al arrancar.
        let tx3 = tx.clone();
        std::thread::spawn(move || {
            let checks = doctor::run();
            let _ = tx3.send(Event::Diag(checks));
        });

        app
    }

    fn cities(&self) -> Vec<String> {
        let mut c: Vec<String> = self.gateways.iter().map(|g| g.location.clone()).collect();
        c.sort();
        c.dedup();
        c.insert(0, "Random".to_string());
        c
    }

    fn pool(&self) -> Vec<(usize, String)> {
        self.gateways
            .iter()
            .enumerate()
            .filter(|(_, g)| self.city == "Random" || g.location == self.city)
            .map(|(i, g)| (i, format!("{} — {}", g.host, g.ip)))
            .collect()
    }

    fn selected_gateway(&self) -> Option<vpn::Gateway> {
        if self.gateways.is_empty() {
            return None;
        }
        if self.city == "Random" {
            let n = self.gateways.len();
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.subsec_nanos() as usize)
                .unwrap_or(0);
            return Some(self.gateways[seed % n].clone());
        }
        let pool: Vec<usize> = self
            .gateways
            .iter()
            .enumerate()
            .filter(|(_, g)| g.location == self.city)
            .map(|(i, _)| i)
            .collect();
        if pool.is_empty() {
            return None;
        }
        let idx = self
            .server_idx
            .filter(|i| pool.contains(i))
            .unwrap_or(pool[0]);
        Some(self.gateways[idx].clone())
    }

    fn do_connect(&mut self) {
        if self.busy {
            return;
        }
        let t = self.lang.dict();
        let gw = match self.selected_gateway() {
            Some(g) => g,
            None => {
                self.message = t.no_hay_servidores.to_string();
                return;
            }
        };
        let (proto, port) = self.transport.proto_port();
        let opts = vpn::VpnOptions {
            cipher: self.cipher.clone(),
            keepalive: self.keepalive.clone(),
            verb: self.verb,
        };
        let desc = format!(
            "{} — {} ({}) via {}",
            gw.location,
            gw.host,
            gw.ip,
            self.transport.label(&t)
        );
        let tx = self.tx.clone();
        self.busy = true;
        self.message = t.conectando_fmt.replacen("{}", &gw.location, 1).replacen("{}", &gw.ip, 1);
        std::thread::spawn(move || {
            match vpn::connect(&gw, proto, port, &opts) {
                Ok(st) => {
                    let _ = tx.send(Event::Connected(st, desc));
                    let log = vpn::data_dir().join("openvpn.log");
                    let _ = tx.send(Event::Log(vpn::read_log_lines(&log, 60)));
                }
                Err(e) => {
                    let _ = tx.send(Event::Error(e));
                }
            }
            let _ = tx.send(Event::Busy(false));
        });
    }

    fn do_disconnect(&mut self) {
        if self.busy {
            return;
        }
        let msg = self.lang.dict().desconectado_msg.to_string();
        self.busy = true;
        self.message = msg.clone();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = vpn::disconnect();
            let _ = tx.send(Event::Status(vpn::quick_status()));
            let _ = tx.send(Event::Info(msg));
            let _ = tx.send(Event::Busy(false));
        });
    }

    fn do_renew(&mut self) {
        if self.busy {
            return;
        }
        let msg = self.lang.dict().certificado_renovado.to_string();
        self.busy = true;
        self.message = self.lang.dict().renovando_cert.to_string();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            match vpn::fetch_cert() {
                Ok(_) => {
                    let _ = tx.send(Event::Info(msg));
                }
                Err(e) => {
                    let _ = tx.send(Event::Error(e));
                }
            }
            let _ = tx.send(Event::Busy(false));
        });
    }

    fn do_servers(&mut self) {
        if self.busy {
            return;
        }
        let t = self.lang.dict();
        self.busy = true;
        self.message = t.consultando_api.to_string();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            match vpn::load_or_fetch_servers() {
                Ok(gs) => {
                    let n = gs.len();
                    let _ = tx.send(Event::Servers(gs));
                    let _ = tx.send(Event::Info(t.servidores_fmt.replacen("{}", &n.to_string(), 1)));
                }
                Err(e) => {
                    let _ = tx.send(Event::Error(e));
                }
            }
            let _ = tx.send(Event::Busy(false));
        });
    }

    fn do_log(&mut self) {
        let log = vpn::data_dir().join("openvpn.log");
        self.log = vpn::read_log_lines(&log, 120);
        self.message = self.lang.dict().log_actualizado.to_string();
    }
}

impl eframe::App for RiseupApp {
    /// Lógica de fondo: drenar eventos, sondear estado, pedir repintados.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1) drenar eventos de los hilos en background
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::Servers(gs) => {
                    self.gateways = gs;
                    self.server_idx = None;
                }
                Event::Connected(st, desc) => {
                    self.status = st;
                    self.desc = desc.clone();
                    let t = self.lang.dict();
                    self.message = t.conectado_fmt.replacen("{}", &desc, 1);
                }
                Event::Status(st) => {
                    let mut q = st;
                    if q.connected {
                        q.exit_ip = self.status.exit_ip.clone();
                    }
                    self.status = q;
                    if !self.status.connected {
                        self.desc.clear();
                    }
                }
                Event::Log(lines) => self.log = lines,
                Event::Diag(checks) => {
                    let crit = doctor::critical(&checks);
                    self.diag = checks;
                    if crit {
                        // Falta algo crítico: abrir la ventana sola.
                        self.show_diag = true;
                        let t = self.lang.dict();
                        self.message = t.faltan_dependencias.to_string();
                    }
                }
                Event::Info(m) => self.message = m,
                Event::Error(e) => {
                    let t = self.lang.dict();
                    self.message = t.error_fmt.replacen("{}", &e, 1);
                }
                Event::Busy(b) => self.busy = b,
            }
        }

        // 1.5) conexión automática (--connect): en cuanto haya servidores y no esté ocupada.
        if self.pending_connect && !self.busy && !self.gateways.is_empty() {
            self.pending_connect = false;
            self.do_connect();
        }

        // 2) sondeo periódico de estado (pid + tun0)
        if self.last_poll.elapsed() >= Duration::from_millis(1500) {
            self.last_poll = Instant::now();
            let mut q = vpn::quick_status();
            if q.connected {
                q.exit_ip = self.status.exit_ip.clone();
            } else {
                q.exit_ip = String::new();
                self.desc.clear();
            }
            self.status = q;
        }

        if self.busy {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_millis(1000));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.style_mut().spacing.item_spacing = egui::vec2(8.0, 6.0);
        let t = self.lang.dict();

        // Paleta (catppuccin-mocha).
        let crust = egui::Color32::from_rgb(17, 17, 27);
        let surface0 = egui::Color32::from_rgb(49, 50, 68);
        let surface1 = egui::Color32::from_rgb(69, 71, 90);
        let overlay0 = egui::Color32::from_rgb(108, 112, 134);
        let text = egui::Color32::from_rgb(205, 214, 244);
        let lavender = egui::Color32::from_rgb(180, 190, 254);
        let mauve = egui::Color32::from_rgb(203, 166, 247);
        let green = egui::Color32::from_rgb(166, 227, 161);
        let red = egui::Color32::from_rgb(243, 139, 168);

        // Barra inferior: mensaje + spinner.
        egui::Panel::bottom("msg").show(ui, |ui| {
            ui.horizontal(|ui| {
                if self.busy {
                    ui.spinner();
                }
                ui.colored_label(overlay0, &self.message);
            });
        });

        // Panel izquierdo: selección de servidor y opciones.
        egui::Panel::left("left")
            .resizable(true)
            .default_size(300.0)
            .show(ui, |ui| {
                // Ventanita de ayuda fijada en la parte inferior del panel.
                egui::Panel::bottom("help")
                    .frame(
                        egui::Frame::group(ui.style())
                            .fill(crust)
                            .stroke(egui::Stroke::new(1.0, surface1))
                            .inner_margin(egui::Margin::same(10)),
                    )
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.colored_label(lavender, "●");
                            ui.colored_label(lavender, egui::RichText::new(t.ayuda).strong());
                        });
                        ui.add_space(2.0);
                        ui.label(&self.hover_help);
                    });

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.colored_label(mauve, "●");
                        ui.colored_label(
                            text,
                            egui::RichText::new("Riseup VPN").strong().size(17.0),
                        );
                    });
                    ui.colored_label(overlay0, t.subtitle);
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);

                    // ── Servidor ──
                    ui.colored_label(
                        overlay0,
                        egui::RichText::new(t.servidor).strong().size(12.0),
                    );
                    ui.add_space(2.0);
                    let cities = self.cities();
                    let city_text = if self.city == "Random" {
                        t.random.to_string()
                    } else {
                        self.city.clone()
                    };
                    let r_city = egui::ComboBox::from_id_salt("city")
                        .selected_text(city_text)
                        .show_ui(ui, |ui| {
                            for c in &cities {
                                let label = if c == "Random" { t.random } else { c.as_str() };
                                ui.selectable_value(&mut self.city, c.clone(), label);
                            }
                        });
                    if r_city.response.hovered() {
                        self.hover_help = t.help_city.to_string();
                    }

                    let pool = self.pool();
                    egui::ScrollArea::vertical()
                        .id_salt("servers")
                        .max_height(140.0)
                        .show(ui, |ui| {
                            if pool.is_empty() {
                                ui.colored_label(overlay0, t.sin_servidores);
                            }
                            for (i, label) in &pool {
                                let selected = self.server_idx == Some(*i)
                                    || (self.server_idx.is_none()
                                        && pool.first().is_some_and(|(j, _)| *j == *i));
                                let r = ui.selectable_label(selected, label);
                                if r.clicked() {
                                    self.server_idx = Some(*i);
                                }
                                if r.hovered() {
                                    self.hover_help = t.help_servers.to_string();
                                }
                            }
                        });

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);

                    // ── Túnel ──
                    ui.colored_label(overlay0, egui::RichText::new(t.tunel).strong().size(12.0));
                    ui.add_space(2.0);
                    let tr_label = self.transport.label(&t).to_string();
                    let r_tr = egui::ComboBox::from_id_salt("transport")
                        .selected_text(tr_label)
                        .show_ui(ui, |ui| {
                            for tr in [
                                Transport::Tcp80,
                                Transport::Tcp1194,
                                Transport::Udp1194,
                                Transport::Udp53,
                            ] {
                                let label = tr.label(&t);
                                ui.selectable_value(&mut self.transport, tr, label);
                            }
                        });
                    if r_tr.response.hovered() {
                        self.hover_help = t.help_transport.to_string();
                    }

                    let r_cipher = egui::ComboBox::from_id_salt("cipher")
                        .selected_text(self.cipher.clone())
                        .show_ui(ui, |ui| {
                            for c in CIPHERS {
                                ui.selectable_value(&mut self.cipher, c.to_string(), c);
                            }
                        });
                    if r_cipher.response.hovered() {
                         self.hover_help = t.help_cipher.to_string();
                     }
                     ui.add_space(4.0);
                     ui.horizontal(|ui| {
                         ui.colored_label(overlay0, t.keepalive_lbl);
                         let r = ui.text_edit_singleline(&mut self.keepalive);
                         if r.hovered() {
                             self.hover_help = t.help_keepalive.to_string();
                         }
                     });
                     let r_verb = ui.add(egui::Slider::new(&mut self.verb, 0..=4).text("verb"));
                     if r_verb.hovered() {
                         self.hover_help = t.help_verb.to_string();
                     }

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);

                    // ── Acciones ──
                    ui.colored_label(
                        overlay0,
                        egui::RichText::new(t.acciones).strong().size(12.0),
                    );
                    ui.add_space(2.0);
                    let connected = self.status.connected;
                    let r_conn =
                        ui.add_enabled(!self.busy && !connected, egui::Button::new(t.conectar));
                    if r_conn.hovered() {
                        self.hover_help = t.help_connect.to_string();
                    }
                    if r_conn.clicked() {
                        self.do_connect();
                    }
                    let r_disc =
                        ui.add_enabled(!self.busy && connected, egui::Button::new(t.desconectar));
                    if r_disc.hovered() {
                        self.hover_help = t.help_disconnect.to_string();
                    }
                    if r_disc.clicked() {
                        self.do_disconnect();
                    }
                    ui.add_space(2.0);
                    let r_renew =
                        ui.add_enabled(!self.busy, egui::Button::new(t.renovar_cert));
                    if r_renew.hovered() {
                        self.hover_help = t.help_renew.to_string();
                    }
                    if r_renew.clicked() {
                        self.do_renew();
                    }
                    let r_refresh =
                        ui.add_enabled(!self.busy, egui::Button::new(t.actualizar_servidores));
                    if r_refresh.hovered() {
                        self.hover_help = t.help_refresh.to_string();
                    }
                    if r_refresh.clicked() {
                        self.do_servers();
                    }
                    let r_log = ui.button(t.ver_log);
                    if r_log.hovered() {
                        self.hover_help = t.help_log.to_string();
                    }
                    if r_log.clicked() {
                        self.do_log();
                    }
                    let r_diag = ui.button(t.diagnostico);
                    if r_diag.hovered() {
                        self.hover_help = t.help_diag.to_string();
                    }
                    if r_diag.clicked() {
                        self.show_diag = true;
                    }

                    // ── Idioma ──
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.colored_label(
                        overlay0,
                        egui::RichText::new(t.idioma).strong().size(12.0),
                    );
                    ui.add_space(2.0);
                    let mut lang_sel = self.lang;
                    let r_lang = egui::ComboBox::from_id_salt("lang")
                        .selected_text(match self.lang {
                            Lang::Es => "Español",
                            Lang::En => "English",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut lang_sel, Lang::Es, "Español");
                            ui.selectable_value(&mut lang_sel, Lang::En, "English");
                        });
                    if r_lang.response.hovered() {
                        self.hover_help = t.help_lang.to_string();
                    }
                    if lang_sel != self.lang {
                        self.lang = lang_sel;
                        Lang::store(lang_sel);
                        self.hover_help = t.help_lang.to_string();
                    }
                });
            });

        // Centro: estado + log.
        egui::CentralPanel::default().show(ui, |ui| {
            egui::Frame::group(ui.style())
                .fill(surface0)
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (dot, state) = if self.status.connected {
                            (green, t.conectado)
                        } else {
                            (overlay0, t.desconectado)
                        };
                        let r_dot = ui.colored_label(dot, "●");
                        if r_dot.hovered() {
                            self.hover_help = t.help_status.to_string();
                        }
                        ui.colored_label(dot, egui::RichText::new(state).strong().size(15.0));
                    });
                    ui.add_space(6.0);
                    let rows = [
                        (
                            t.row_servidor,
                            if self.desc.is_empty() {
                                "—".to_string()
                            } else {
                                self.desc.clone()
                            },
                        ),
                        (
                            t.row_tun0,
                            if self.status.tun_ip.is_empty() {
                                "—".to_string()
                            } else {
                                self.status.tun_ip.clone()
                            },
                        ),
                        (
                            t.row_ip_salida,
                            if self.status.exit_ip.is_empty() {
                                "—".to_string()
                            } else {
                                self.status.exit_ip.clone()
                            },
                        ),
                        (
                            t.row_pid,
                            self.status
                                .pid
                                .map(|p| p.to_string())
                                .unwrap_or_else(|| "—".to_string()),
                        ),
                    ];
                    for (k, v) in rows {
                        ui.horizontal(|ui| {
                            ui.colored_label(overlay0, egui::RichText::new(k).strong());
                            ui.monospace(v);
                        });
                    }
                });

            ui.add_space(8.0);
            ui.colored_label(
                overlay0,
                egui::RichText::new(t.log_openvpn).strong().size(12.0),
            );
            ui.add_space(2.0);
            egui::Frame::group(ui.style())
                .fill(crust)
                .stroke(egui::Stroke::new(1.0, surface1))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("log")
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if self.log.is_empty() {
                                ui.colored_label(overlay0, t.log_hint);
                            }
                            for l in &self.log {
                                ui.monospace(l);
                            }
                        });
                });
        });

        // Ventana flotante de diagnóstico.
        if self.show_diag {
            let ctx = ui.ctx().clone();
            let mut open = true;
            egui::Window::new(t.diag_title)
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(540.0)
                .show(&ctx, |ui| {
                    if self.diag.is_empty() {
                        ui.colored_label(overlay0, t.comprobando);
                        return;
                    }
                    if self.diag.iter().all(|c| c.ok) {
                        ui.colored_label(green, t.todo_en_orden);
                        ui.add_space(4.0);
                    }
                    for c in &self.diag {
                        ui.horizontal(|ui| {
                            let color = if c.ok { green } else { red };
                            ui.colored_label(color, "●");
                            ui.colored_label(text, egui::RichText::new(&c.name).strong());
                            ui.colored_label(overlay0, &c.detail);
                        });
                        if let Some(fix) = &c.fix {
                            ui.horizontal(|ui| {
                                ui.add_space(14.0);
                                if ui.button(t.instalar).clicked() {
                                    let f = fix.clone();
                                    std::thread::spawn(move || match f {
                                        doctor::Fix::Cmd(cmd) => {
                                            let _ = sudo::run_root(&cmd, true);
                                        }
                                        doctor::Fix::Url(url) => {
                                            let _ = sudo::open_url(&url);
                                        }
                                    });
                                    self.message = t.instalando.to_string();
                                }
                            });
                        }
                        ui.add_space(4.0);
                    }
                    if ui.button(t.cerrar).clicked() {
                        self.show_diag = false;
                    }
                });
            if !open {
                self.show_diag = false;
            }
        }
    }
}

fn main() -> eframe::Result {
    // «riseup-gui --connect» conecta al iniciar (útil para pruebas headless).
    let auto_connect = std::env::args().any(|a| a == "--connect");
    let lang = Lang::load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([980.0, 660.0])
            .with_min_inner_size([760.0, 520.0])
            .with_title("Riseup VPN"),
        ..Default::default()
    };
    eframe::run_native(
        "Riseup VPN",
        options,
        Box::new(move |cc| {
            // Tema oscuro personalizado (paleta catppuccin-mocha).
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = egui::Color32::from_rgb(30, 30, 46); // #1e1e2e
            visuals.window_fill = egui::Color32::from_rgb(24, 24, 37); // #181825
            visuals.window_corner_radius = egui::CornerRadius::same(10);
            visuals.extreme_bg_color = egui::Color32::from_rgb(17, 17, 27); // #11111b
            visuals.faint_bg_color = egui::Color32::from_rgb(49, 50, 68); // #313244
            visuals.code.bg_color = egui::Color32::from_rgb(17, 17, 27);
            visuals.code.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(69, 71, 90));
            visuals.hyperlink_color = egui::Color32::from_rgb(180, 190, 254); // lavender
            visuals.selection.bg_fill = egui::Color32::from_rgb(88, 91, 112);
            visuals.selection.stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(180, 190, 254));
            visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);

            let text = egui::Color32::from_rgb(205, 214, 244); // #cdd6f4
            let surface0 = egui::Color32::from_rgb(49, 50, 68);
            let surface1 = egui::Color32::from_rgb(69, 71, 90);
            let overlay0 = egui::Color32::from_rgb(108, 112, 134);
            let lavender = egui::Color32::from_rgb(180, 190, 254);
            let mauve = egui::Color32::from_rgb(203, 166, 247);
            let crust = egui::Color32::from_rgb(17, 17, 27);

            visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, text);
            visuals.widgets.inactive.bg_fill = surface0;
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, surface1);
            visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, text);
            visuals.widgets.hovered.bg_fill = surface1;
            visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, overlay0);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, text);
            visuals.widgets.active.bg_fill = lavender;
            visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, mauve);
            visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, crust);
            visuals.widgets.open.bg_fill = surface1;
            visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0, lavender);

            cc.egui_ctx.set_visuals(visuals);

            Ok(Box::new(RiseupApp::new(auto_connect, lang)))
        }),
    )
}
