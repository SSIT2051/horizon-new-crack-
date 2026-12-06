//! Horizon for Android, drawn with Zed's GPUI through the `gpui-mobile` platform layer.

use gpui::{
    div, prelude::*, px, rgb, rgba, AnyElement, App, Context, Div, FontWeight, IntoElement, Render,
    SharedString, Window, WindowOptions,
};

const PAGE: u32 = 0x0A0919;
const ACCENT: u32 = 0x6B4BFF;
const ACCENT_SOFT: u32 = 0x9D8BFF;
const PLATE: u32 = 0x14111D;
const LIVE: u32 = 0x4ADE80;
const DANGER: u32 = 0xFF8A8A;

const fn ink(a: u8) -> u32 {
    0xFFFFFF00 | a as u32
}

const fn alpha(rgb: u32, a: u8) -> u32 {
    (rgb << 8) | a as u32
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Instances,
    Mods,
    Servers,
    Wardrobe,
    Shop,
    Settings,
}

impl Page {
    const ALL: [Page; 7] = [
        Page::Home,
        Page::Instances,
        Page::Mods,
        Page::Servers,
        Page::Wardrobe,
        Page::Shop,
        Page::Settings,
    ];

    fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Instances => "Instances",
            Page::Mods => "Mods",
            Page::Servers => "Servers",
            Page::Wardrobe => "Wardrobe",
            Page::Shop => "Shop",
            Page::Settings => "Settings",
        }
    }
}

struct HorizonApp {
    page: Page,
    safe_top: f32,
    safe_bottom: f32,
    notice: bool,
    mods: Vec<(SharedString, bool)>,
    server_connected: bool,
    auto_update: bool,
    reduce_motion: bool,
}

impl HorizonApp {
    fn new() -> Self {
        let (safe_top, safe_bottom) = safe_area();
        Self {
            page: Page::Home,
            safe_top,
            safe_bottom,
            notice: false,
            mods: vec![
                ("Sodium".into(), true),
                ("Iris Shaders".into(), true),
                ("Lithium".into(), true),
                ("Horizon API".into(), true),
                ("Continuity".into(), false),
            ],
            server_connected: false,
            auto_update: true,
            reduce_motion: false,
        }
    }
}

fn safe_area() -> (f32, f32) {
    #[cfg(target_os = "android")]
    {
        use gpui_mobile::android::jni;
        if let Some(platform) = jni::platform() {
            if let Some(window) = platform.primary_window() {
                let insets = window.safe_area_insets_logical();
                return (insets.top, insets.bottom);
            }
        }
    }
    (0.0, 0.0)
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    use gpui::Application;
    use gpui_mobile::android::jni;

    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("horizon-gpui"),
    );
    jni::install_panic_hook();
    log::info!("android_main: starting Horizon GPUI");

    let _platform = jni::init_platform(&app);
    let Some(shared) = jni::shared_platform() else {
        log::error!("android_main: no shared platform");
        return;
    };

    Application::with_platform(shared.into_rc()).run(|cx: &mut App| {
        open_main_window(cx);
    });
}

fn open_main_window(cx: &mut App) {
    match cx.open_window(
        WindowOptions {
            window_bounds: None,
            ..Default::default()
        },
        |_window, cx| cx.new(|_| HorizonApp::new()),
    ) {
        Ok(_) => log::info!("Horizon window opened"),
        Err(error) => log::error!("open_window failed: {error:#}"),
    }
    cx.activate(true);
}

impl Render for HorizonApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.page {
            Page::Home => self.home(cx),
            Page::Instances => self.instances(cx),
            Page::Mods => self.mods(cx),
            Page::Servers => self.servers(cx),
            Page::Wardrobe => self.wardrobe(cx),
            Page::Shop => self.shop(cx),
            Page::Settings => self.settings(cx),
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(PAGE))
            .text_color(rgb(0xFFFFFF))
            .when(self.safe_top > 0.0, |d| {
                d.child(div().w_full().h(px(self.safe_top)).bg(rgb(PAGE)))
            })
            .child(self.top_bar(cx))
            .child(self.tabs(cx))
            .child(div().id("horizon-content").flex_1().overflow_y_scroll().child(content))
            .when(self.safe_bottom > 0.0, |d| {
                d.child(div().w_full().h(px(self.safe_bottom)).bg(rgb(PAGE)))
            })
            .into_any_element()
    }
}

fn card() -> Div {
    div()
        .w_full()
        .rounded(px(20.))
        .bg(rgba(alpha(PLATE, 0xE8)))
        .border_1()
        .border_color(rgba(ink(0x18)))
        .p_4()
}

fn text(size: f32, weight: FontWeight, color: u32, value: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(size))
        .font_weight(weight)
        .text_color(rgb(color))
        .child(value.into())
}

fn muted(size: f32, value: impl Into<SharedString>) -> Div {
    text(size, FontWeight::NORMAL, 0xFFFFFF, value).text_color(rgba(ink(0xB0)))
}

fn section_header(title: &'static str, action: Option<&'static str>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .py_2()
        .child(text(28., FontWeight::SEMIBOLD, 0xFFFFFF, title))
        .when_some(action, |d, action| {
            d.child(
                div()
                    .rounded(px(10.))
                    .bg(rgba(ink(0x12)))
                    .px_3()
                    .py_2()
                    .child(text(13., FontWeight::MEDIUM, ACCENT_SOFT, action)),
            )
        })
}

fn chip(label: &'static str, active: bool) -> Div {
    div()
        .rounded(px(10.))
        .bg(if active {
            rgba(alpha(ACCENT, 0x33))
        } else {
            rgba(ink(0x12))
        })
        .border_1()
        .border_color(if active {
            rgba(alpha(ACCENT, 0x80))
        } else {
            rgba(ink(0x18))
        })
        .px_3()
        .py_2()
        .child(text(
            10.,
            FontWeight::MEDIUM,
            if active { 0xFFFFFF } else { 0xFFFFFF },
            label,
        ))
}

fn version_pill(version: &'static str) -> Div {
    div()
        .h(px(56.))
        .rounded(px(14.))
        .bg(rgba(ink(0x12)))
        .border_1()
        .border_color(rgba(ink(0x18)))
        .px_3()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(text(10., FontWeight::MEDIUM, 0xFFFFFF, "VERSION"))
        .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, version))
}

fn icon_tile(glyph: &'static str, label: &'static str, cx: &mut Context<HorizonApp>) -> Div {
    div()
        .w(px(56.))
        .h(px(56.))
        .rounded(px(14.))
        .bg(rgba(ink(0x12)))
        .border_1()
        .border_color(rgba(ink(0x18)))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(text(18., FontWeight::NORMAL, 0xFFFFFF, glyph))
        .child(text(10., FontWeight::MEDIUM, 0xFFFFFF, label))
        .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
            this.notice = true;
            cx.notify();
        }))
}

impl HorizonApp {
    fn top_bar(&mut self, cx: &mut Context<Self>) -> Div {
        div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .px_5()
            .py_4()
            .child(
                div()
                    .w(px(38.))
                    .h(px(38.))
                    .rounded(px(12.))
                    .bg(rgb(ACCENT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(text(20., FontWeight::BOLD, 0xFFFFFF, "H")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .ml_3()
                    .child(text(21., FontWeight::SEMIBOLD, 0xFFFFFF, "Horizon"))
                    .child(text(10., FontWeight::MEDIUM, 0xFFFFFF, "ANDROID · GPUI")),
            )
            .child(div().flex_1())
            .child(
                div()
                    .w(px(40.))
                    .h(px(40.))
                    .rounded_full()
                    .bg(rgba(ink(0x12)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(text(20., FontWeight::NORMAL, 0xFFFFFF, "⚙"))
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.page = Page::Settings;
                        cx.notify();
                    })),
            )
    }

    fn tabs(&mut self, cx: &mut Context<Self>) -> Div {
        let mut row = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap_2()
            .px_5()
            .pb_2();
        for page in Page::ALL {
            let active = self.page == page;
            row = row.child(
                div()
                    .rounded(px(10.))
                    .bg(if active {
                        rgba(alpha(ACCENT, 0x33))
                    } else {
                        rgba(ink(0x10))
                    })
                    .border_1()
                    .border_color(if active {
                        rgba(alpha(ACCENT, 0x80))
                    } else {
                        rgba(ink(0x14))
                    })
                    .px_3()
                    .py_2()
                    .child(text(
                        12.,
                        FontWeight::MEDIUM,
                        if active { 0xFFFFFF } else { 0xFFFFFF },
                        page.label(),
                    ))
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        cx.notify();
                    })),
            );
        }
        row
    }

    fn home(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap_4().p_5();
        col = col.child(
            div()
                .flex()
                .flex_row()
                .gap_2()
                .child(chip("HORIZON", true))
                .child(chip("JAVA", false)),
        );
        col = col.child(
            div()
                .flex()
                .flex_col()
                .child(text(40., FontWeight::SEMIBOLD, 0xFFFFFF, "Survival"))
                .child(muted(13., "Played for 2 h 14 min")),
        );

        let play = div()
            .flex_1()
            .h(px(56.))
            .rounded(px(14.))
            .bg(rgb(ACCENT))
            .flex()
            .items_center()
            .justify_center()
            .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Play  ▶"))
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.notice = true;
                cx.notify();
            }));

        col = col.child(
            div()
                .flex()
                .flex_row()
                .gap_2()
                .items_center()
                .child(play)
                .child(version_pill("26.3"))
                .child(icon_tile("▦", "Mods", cx))
                .child(icon_tile("▣", "Folder", cx)),
        );

        col = col.child(
            card().child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Join a friend"))
                            .child(muted(13., "Enter an invite code")),
                    )
                    .child(
                        div()
                            .w(px(150.))
                            .h(px(42.))
                            .rounded(px(10.))
                            .bg(rgba(ink(0x12)))
                            .border_1()
                            .border_color(rgba(ink(0x18)))
                            .px_3()
                            .flex()
                            .items_center()
                            .child(muted(13., "ABCD-1234")),
                    ),
            ),
        );

        col = col.child(section_header("Continue", Some("All instances")));
        col = col.child(self.instance_card("Survival", "Horizon 26.3 · 2 h ago", ACCENT, cx));

        col = col.child(card().child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .child(
                    div()
                        .w(px(8.))
                        .h(px(8.))
                        .rounded_full()
                        .bg(rgb(LIVE)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .ml_3()
                        .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Server control"))
                        .child(muted(13., "Connect to a running Horizon server from your phone.")),
                )
                .child(self.nav_button("Open", Page::Servers, cx)),
        ));

        col = col.child(card().child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .child(
                    div()
                        .w(px(52.))
                        .h(px(52.))
                        .rounded(px(14.))
                        .bg(rgba(alpha(ACCENT, 0xAA)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(text(24., FontWeight::NORMAL, 0xFFFFFF, "✦")),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .ml_3()
                        .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Founder's set"))
                        .child(muted(13., "Wardrobe and shop preview")),
                )
                .child(self.nav_button("Shop", Page::Shop, cx)),
        ));

        if self.notice {
            col = col.child(
                card()
                    .bg(rgba(alpha(ACCENT, 0x22)))
                    .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Desktop feature"))
                    .child(muted(
                        13.,
                        "Horizon GPUI is the touch shell. The desktop launcher still starts the Java game.",
                    ))
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.notice = false;
                        cx.notify();
                    })),
            );
        }

        col.into_any_element()
    }

    fn nav_button(&self, label: &'static str, page: Page, cx: &mut Context<Self>) -> Div {
        div()
            .rounded(px(10.))
            .bg(rgba(ink(0x18)))
            .border_1()
            .border_color(rgba(ink(0x18)))
            .px_3()
            .py_2()
            .child(text(13., FontWeight::MEDIUM, 0xFFFFFF, label))
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.page = page;
                cx.notify();
            }))
    }

    fn instance_card(
        &self,
        name: &'static str,
        detail: &'static str,
        accent: u32,
        cx: &mut Context<Self>,
    ) -> Div {
        card()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(
                        div()
                            .w(px(52.))
                            .h(px(52.))
                            .rounded(px(14.))
                            .bg(rgb(accent))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(text(21., FontWeight::SEMIBOLD, 0xFFFFFF, name)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .ml_3()
                            .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, name))
                            .child(muted(13., detail)),
                    )
                    .child(
                        div()
                            .w(px(38.))
                            .h(px(38.))
                            .rounded_full()
                            .bg(rgba(ink(0x1F)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(text(13., FontWeight::NORMAL, 0xFFFFFF, "▶")),
                    ),
            )
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.notice = true;
                cx.notify();
            }))
    }

    fn instances(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap_3().p_5();
        col = col.child(section_header("Instances", Some("New")));
        col = col.child(self.instance_card("Survival", "Horizon 26.3 · last played 2 h ago", ACCENT, cx));
        col = col.child(self.instance_card("Creative", "Horizon 26.3 · last played yesterday", 0x2DBE8A, cx));
        col = col.child(self.instance_card("Java 1.21", "Java Edition · last played 3 days ago", 0xE0A34A, cx));
        col = col.child(card()
            .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Same data folder"))
            .child(muted(13., "Worlds and instances stay on the PC. This is the touch shell.")));
        col.into_any_element()
    }
}

impl HorizonApp {
    fn mods(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap_2().p_5();
        col = col.child(section_header("Mods", Some("Browse")));
        col = col.child(
            card().child(
                div()
                    .h(px(42.))
                    .rounded(px(10.))
                    .bg(rgba(ink(0x10)))
                    .border_1()
                    .border_color(rgba(ink(0x18)))
                    .px_3()
                    .flex()
                    .items_center()
                    .child(muted(13., "Search mods")),
            ),
        );

        for index in 0..self.mods.len() {
            let (name, enabled) = self.mods[index].clone();
            let dot = div()
                .w(px(12.))
                .h(px(12.))
                .rounded_full()
                .bg(if enabled { rgb(ACCENT) } else { rgba(ink(0x2A)) });
            col = col.child(
                card()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .child(
                                div()
                                    .w(px(42.))
                                    .h(px(42.))
                                    .rounded(px(12.))
                                    .bg(rgba(ink(0x12)))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(text(20., FontWeight::SEMIBOLD, ACCENT_SOFT, name.clone())),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .ml_3()
                                    .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, name))
                                    .child(muted(
                                        13.,
                                        if enabled { "Enabled" } else { "Disabled" },
                                    )),
                            )
                            .child(dot),
                    )
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.mods[index].1 = !this.mods[index].1;
                        cx.notify();
                    })),
            );
        }
        col = col.child(muted(
            13.,
            "Mod files are prepared by the desktop launcher. This preview keeps the same controls.",
        ));
        col.into_any_element()
    }

    fn servers(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap_3().p_5();
        col = col.child(section_header(
            "Servers",
            Some(if self.server_connected { "Refresh" } else { "Connect" }),
        ));

        col = col.child(card().child(
            div()
                .flex()
                .flex_col()
                .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Control API"))
                .child(muted(
                    13.,
                    "The server writes its address and token to .horizon/api.json. Keep it on your LAN.",
                ))
                .child(
                    div()
                        .h(px(42.))
                        .rounded(px(10.))
                        .bg(rgba(ink(0x10)))
                        .border_1()
                        .border_color(rgba(ink(0x18)))
                        .px_3()
                        .mt_3()
                        .flex()
                        .items_center()
                        .child(muted(13., "http://192.168.1.10:8130")),
                )
                .child(
                    div()
                        .h(px(42.))
                        .rounded(px(10.))
                        .bg(rgba(ink(0x10)))
                        .border_1()
                        .border_color(rgba(ink(0x18)))
                        .px_3()
                        .mt_2()
                        .flex()
                        .items_center()
                        .child(muted(13., "Bearer token")),
                )
                .child(
                    div()
                        .h(px(48.))
                        .rounded(px(12.))
                        .bg(rgb(ACCENT))
                        .mt_3()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(text(
                            15.,
                            FontWeight::SEMIBOLD,
                            0xFFFFFF,
                            if self.server_connected { "Connected" } else { "Connect" },
                        ))
                        .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.server_connected = !this.server_connected;
                            cx.notify();
                        })),
                ),
        ));

        if self.server_connected {
            col = col.child(card().child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(rgb(LIVE)))
                            .child(
                                div()
                                    .ml_2()
                                    .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Live status")),
                            ),
                    )
                    .child(muted(13., "phase · running     version · 26.3     uptime · 1820 s"))
                    .child(muted(13., "crashes · 0")),
            ));

            col = col.child(card().child(
                div()
                    .flex()
                    .flex_col()
                    .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Players · 2 / 20"))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .mt_2()
                            .child(
                                div()
                                    .w(px(26.))
                                    .h(px(26.))
                                    .rounded(px(8.))
                                    .bg(rgba(ink(0x12)))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(text(13., FontWeight::SEMIBOLD, ACCENT_SOFT, "S")),
                            )
                            .child(div().ml_2().child(text(14., FontWeight::NORMAL, 0xFFFFFF, "Steve")))
                            .child(div().flex_1())
                            .child(muted(12., "24 ms")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .mt_1()
                            .child(
                                div()
                                    .w(px(26.))
                                    .h(px(26.))
                                    .rounded(px(8.))
                                    .bg(rgba(ink(0x12)))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(text(13., FontWeight::SEMIBOLD, ACCENT_SOFT, "A")),
                            )
                            .child(div().ml_2().child(text(14., FontWeight::NORMAL, 0xFFFFFF, "Alex")))
                            .child(div().flex_1())
                            .child(muted(12., "41 ms")),
                    ),
            ));

            let mut actions = div().flex().flex_row().gap_2();
            for (label, color) in [("Start", 0x1F8A5B), ("Restart", 0x3A3350), ("Stop", 0x5A2535)] {
                actions = actions.child(
                    div()
                        .flex_1()
                        .h(px(44.))
                        .rounded(px(12.))
                        .bg(rgb(color))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(text(13., FontWeight::MEDIUM, 0xFFFFFF, label))
                        .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.notice = true;
                            cx.notify();
                        })),
                );
            }
            col = col.child(actions);
        }

        col = col.child(card().child(
            div()
                .flex()
                .flex_col()
                .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Console"))
                .child(
                    div()
                        .h(px(42.))
                        .rounded(px(10.))
                        .bg(rgba(ink(0x10)))
                        .border_1()
                        .border_color(rgba(ink(0x18)))
                        .px_3()
                        .mt_2()
                        .flex()
                        .items_center()
                        .child(muted(13., "say hello")),
                ),
        ));
        col.into_any_element()
    }
}

impl HorizonApp {
    fn wardrobe(&mut self, _cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap_3().p_5();
        col = col.child(section_header("Wardrobe", Some("Shop")));
        col = col.child(
            card()
                .child(
                    div()
                        .w_full()
                        .h(px(230.))
                        .rounded(px(16.))
                        .bg(rgba(alpha(ACCENT, 0x55)))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(px(74.))
                                .h(px(74.))
                                .rounded(px(18.))
                                .bg(rgb(0x2DBE8A))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(text(40., FontWeight::SEMIBOLD, 0xFFFFFF, "S")),
                        )
                        .child(div().mt_3().child(text(21., FontWeight::SEMIBOLD, 0xFFFFFF, "Steve")))
                        .child(muted(13., "Ely.by account · preview")),
                )
                .child(muted(
                    13.,
                    "Cosmetics are drawn by Horizon clients. The full wardrobe stays on the desktop launcher.",
                )),
        );
        col = col.child(section_header("Owned", None));
        let mut row = div().flex().flex_row().gap_3();
        for (label, glyph) in [("Hat", "🎩"), ("Wings", "🪽"), ("Trail", "✦"), ("Pet", "🐾")] {
            row = row.child(
                card()
                    .flex_1()
                    .child(
                        div()
                            .w_full()
                            .h(px(64.))
                            .rounded(px(12.))
                            .bg(rgba(ink(0x10)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(text(30., FontWeight::NORMAL, 0xFFFFFF, glyph)),
                    )
                    .child(div().mt_2().child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, label)))
                    .child(text(13., FontWeight::NORMAL, LIVE, "Owned")),
            );
        }
        col = col.child(row);
        col.into_any_element()
    }

    fn shop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap_3().p_5();
        col = col.child(section_header("Shop", Some("Wardrobe")));
        col = col.child(card().child(
            div()
                .w_full()
                .h(px(180.))
                .rounded(px(16.))
                .bg(rgb(ACCENT))
                .p_4()
                .flex()
                .flex_col()
                .justify_end()
                .child(text(10., FontWeight::MEDIUM, 0xFFFFFF, "FOUNDER'S SET"))
                .child(text(28., FontWeight::SEMIBOLD, 0xFFFFFF, "Own the first drop"))
                .child(muted(13., "Hat · Wings · Trail · Name tag")),
        ));
        col = col.child(card().child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .child(text(21., FontWeight::SEMIBOLD, 0xFFFFFF, "$4.99"))
                .child(div().flex_1())
                .child(
                    div()
                        .rounded(px(10.))
                        .bg(rgba(ink(0x18)))
                        .px_3()
                        .py_2()
                        .child(text(13., FontWeight::MEDIUM, 0xFFFFFF, "Get"))
                        .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.notice = true;
                            cx.notify();
                        })),
                ),
        ));
        col = col.child(muted(
            13.,
            "Purchases and cosmetics sync through the desktop launcher. This shell does not process payments.",
        ));
        col.into_any_element()
    }

    fn settings(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap_3().p_5();
        col = col.child(section_header("Settings", Some("v0.1.0")));
        col = col.child(
            card()
                .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Account"))
                .child(muted(13., "Ely.by · sign in on the desktop launcher"))
                .child(muted(13., "Microsoft · not used by this fork")),
        );

        col = col.child(
            card()
                .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Game"))
                .child(self.setting_row("Auto-update mods", "Registry mods update at start", self.auto_update, cx, Setting::AutoUpdate))
                .child(self.setting_row("Reduce motion", "Fewer background transitions", self.reduce_motion, cx, Setting::ReduceMotion))
                .child(muted(13., "Data collection · removed in this fork")),
        );

        col = col.child(card().child(
            div()
                .flex()
                .flex_col()
                .child(text(15., FontWeight::SEMIBOLD, 0xFFFFFF, "Android preview"))
                .child(muted(
                    13.,
                    "Drawn with Zed's GPUI through the gpui-mobile Android backend. Java game launch, mod installs and worlds stay on the desktop app.",
                )),
        ));

        col = col.child(card().child(
            div()
                .flex()
                .flex_col()
                .child(muted(13., "Desktop launcher · Horizon Offline Launcher"))
                .child(muted(13., "Updates · handled by the desktop launcher"))
                .child(muted(13., "Version · 0.1.0 · arm64 · GPUI")),
        ));
        col.into_any_element()
    }

    fn setting_row(
        &self,
        label: &'static str,
        detail: &'static str,
        checked: bool,
        cx: &mut Context<Self>,
        setting: Setting,
    ) -> Div {
        div()
            .flex()
            .flex_row()
            .items_center()
            .py_2()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .child(text(14., FontWeight::NORMAL, 0xFFFFFF, label))
                    .child(muted(13., detail)),
            )
            .child(
                div()
                    .w(px(44.))
                    .h(px(24.))
                    .rounded_full()
                    .bg(if checked { rgb(ACCENT) } else { rgba(ink(0x22)) })
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(px(18.))
                            .h(px(18.))
                            .rounded_full()
                            .bg(rgb(0xFFFFFF)),
                    )
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        match setting {
                            Setting::AutoUpdate => this.auto_update = !this.auto_update,
                            Setting::ReduceMotion => this.reduce_motion = !this.reduce_motion,
                        }
                        cx.notify();
                    })),
            )
    }
}

#[derive(Clone, Copy)]
enum Setting {
    AutoUpdate,
    ReduceMotion,
}
