//! Horizon Pocket: a small, touch-first control panel for a Horizon server.
//!
//! It talks to the server's `/api/v1` control API (docs/api/server-reference.md). The token is the
//! one in `.horizon/api.json` on the server. It is a companion, not the desktop launcher: Android
//! cannot run the Java game the desktop launcher prepares.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

use eframe::egui;
use serde_json::{json, Value};

const ACCENT: egui::Color32 = egui::Color32::from_rgb(108, 74, 224);

enum Reply {
    Status(Result<Value, String>),
    Players(Result<Value, String>),
    Done(Result<Value, String>),
    Command(Result<Value, String>),
}

struct Pocket {
    url: String,
    token: String,
    status: Option<Value>,
    players: Option<Value>,
    message: String,
    command: String,
    busy: bool,
    tx: Sender<Reply>,
    rx: Receiver<Reply>,
}

impl Pocket {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = channel();
        Self {
            url: "http://127.0.0.1:8130".into(),
            token: String::new(),
            status: None,
            players: None,
            message: "Enter the server address and the token from .horizon/api.json.".into(),
            command: String::new(),
            busy: false,
            tx,
            rx,
        }
    }

    fn request(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let base = self.url.trim_end_matches('/');
        if !(base.starts_with("http://") || base.starts_with("https://")) {
            return Err("The address must start with http:// or https://.".into());
        }
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(8))
            .build();
        let mut req = agent
            .request(method, &format!("{base}/api/v1/{path}"))
            .set("Accept", "application/json");
        if !self.token.trim().is_empty() {
            req = req.set("Authorization", &format!("Bearer {}", self.token.trim()));
        }
        let response = match body {
            Some(body) => req.send_json(body),
            None => req.call(),
        };
        let response = response.map_err(|e| format!("Cannot reach the server: {e}"))?;
        response
            .into_json::<Value>()
            .map_err(|e| format!("The server answered something unexpected: {e}"))
    }

    fn refresh(&mut self) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.message = "Refreshing…".into();
        let (url, token) = (self.url.clone(), self.token.clone());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let client = Pocket {
                url,
                token,
                status: None,
                players: None,
                message: String::new(),
                command: String::new(),
                busy: false,
                tx: tx.clone(),
                rx: channel().1,
            };
            let _ = tx.send(Reply::Status(client.request("GET", "status", None)));
            let _ = tx.send(Reply::Players(client.request("GET", "players", None)));
        });
    }

    fn action(&mut self, method: &str, path: &str, body: Option<Value>, what: &str) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.message = format!("{what}…");
        let (url, token) = (self.url.clone(), self.token.clone());
        let (method, path) = (method.to_owned(), path.to_owned());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let client = Pocket {
                url,
                token,
                status: None,
                players: None,
                message: String::new(),
                command: String::new(),
                busy: false,
                tx: tx.clone(),
                rx: channel().1,
            };
            let result = client.request(&method, &path, body);
            let _ = tx.send(Reply::Done(result));
        });
    }

    fn poll(&mut self) {
        while let Ok(reply) = self.rx.try_recv() {
            match reply {
                Reply::Status(result) | Reply::Players(result) => match result {
                    Ok(value) => {
                        if value.get("online").is_some() || value.get("max_players").is_some() {
                            self.players = Some(value);
                        } else {
                            self.status = Some(value);
                        }
                        self.message.clear();
                        self.busy = false;
                    }
                    Err(e) => {
                        self.message = e;
                        self.busy = false;
                    }
                },
                Reply::Done(result) => {
                    self.busy = false;
                    self.message = match result {
                        Ok(_) => "Done.".into(),
                        Err(e) => e,
                    };
                    if self.message == "Done." {
                        self.refresh();
                    }
                }
                Reply::Command(result) => {
                    self.busy = false;
                    self.message = match result {
                        Ok(value) => value
                            .as_array()
                            .map(|lines| {
                                lines
                                    .iter()
                                    .filter_map(Value::as_str)
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            })
                            .unwrap_or_else(|| "Command sent.".into()),
                        Err(e) => e,
                    };
                }
            }
        }
    }

    fn command(&mut self) {
        if self.busy || self.command.trim().is_empty() {
            return;
        }
        self.busy = true;
        self.message = "Sending…".into();
        let (url, token) = (self.url.clone(), self.token.clone());
        let line = std::mem::take(&mut self.command);
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let client = Pocket {
                url,
                token,
                status: None,
                players: None,
                message: String::new(),
                command: String::new(),
                busy: false,
                tx: tx.clone(),
                rx: channel().1,
            };
            let result = client.request("POST", "command", Some(json!({ "line": line })));
            let _ = tx.send(Reply::Command(result));
        });
    }

    fn button(ui: &mut egui::Ui, text: &str) -> egui::Response {
        ui.add_sized([120.0, 44.0], egui::Button::new(text))
    }
}

impl eframe::App for Pocket {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        ctx.set_visuals(egui::Visuals::dark());
        if self.busy {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Horizon Pocket");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (text, color) = match &self.status {
                        Some(_) => ("connected", ACCENT),
                        None => ("not connected", egui::Color32::GRAY),
                    };
                    ui.colored_label(color, text);
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label("Server");
                ui.add_sized(
                    [ui.available_width(), 40.0],
                    egui::TextEdit::singleline(&mut self.url).hint_text("http://192.168.1.10:8130"),
                );
                ui.label("Token");
                ui.add_sized(
                    [ui.available_width(), 40.0],
                    egui::TextEdit::singleline(&mut self.token)
                        .password(true)
                        .hint_text("from .horizon/api.json"),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if Pocket::button(ui, "Connect").clicked() {
                        self.refresh();
                    }
                    if Pocket::button(ui, "Start").clicked() {
                        self.action("POST", "start", None, "Starting");
                    }
                    if Pocket::button(ui, "Restart").clicked() {
                        self.action("POST", "restart", None, "Restarting");
                    }
                    if Pocket::button(ui, "Stop").clicked() {
                        self.action("POST", "stop", None, "Stopping");
                    }
                });

                if !self.message.is_empty() {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(&self.message).color(egui::Color32::LIGHT_GRAY));
                }

                if let Some(status) = &self.status {
                    ui.add_space(12.0);
                    ui.separator();
                    ui.heading("Status");
                    for key in ["phase", "version", "uptime_seconds", "crashes"] {
                        if let Some(value) = status.get(key) {
                            ui.monospace(format!("{key}: {value}"));
                        }
                    }
                    if let Some(sample) = status.get("sample") {
                        ui.monospace(format!("sample: {sample}"));
                    }
                }

                if let Some(players) = &self.players {
                    ui.add_space(12.0);
                    ui.separator();
                    ui.heading("Players");
                    if let Some(online) = players.get("online").and_then(Value::as_array) {
                        ui.label(format!(
                            "{} / {}",
                            online.len(),
                            players.get("max_players").and_then(Value::as_u64).unwrap_or(0)
                        ));
                        for player in online {
                            let name = player
                                .get("name")
                                .and_then(Value::as_str)
                                .unwrap_or("?");
                            let ping = player.get("ping_ms").and_then(Value::as_u64);
                            ui.monospace(match ping {
                                Some(ms) => format!("{name}  {ms} ms"),
                                None => name.to_owned(),
                            });
                        }
                    } else {
                        ui.label("No player list in the answer.");
                    }
                }

                ui.add_space(12.0);
                ui.separator();
                ui.heading("Command");
                ui.horizontal(|ui| {
                    let input = ui.add_sized(
                        [ui.available_width() - 90.0, 40.0],
                        egui::TextEdit::singleline(&mut self.command)
                            .hint_text("say hello"),
                    );
                    let send = ui.add_sized([80.0, 40.0], egui::Button::new("Send"));
                    if send.clicked()
                        || (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    {
                        self.command();
                    }
                });
            });
        });
    }
}

fn options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 760.0])
            .with_min_inner_size([320.0, 480.0]),
        ..Default::default()
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..options()
    };
    let _ = eframe::run_native(
        "Horizon Pocket",
        options,
        Box::new(|cc| Ok(Box::new(Pocket::new(cc)))),
    );
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result<()> {
    eframe::run_native(
        "Horizon Pocket",
        options(),
        Box::new(|cc| Ok(Box::new(Pocket::new(cc)))),
    )
}
