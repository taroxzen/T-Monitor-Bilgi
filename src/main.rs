// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod ddc;
mod gsync;
mod hdcp;
mod i18n;
mod monitor;
mod panel;
mod theme;
mod types;

use app::{ActiveTab, HdcpApp};
use theme::ThemeMode;
use types::Lang;

fn parse_cli_args() -> (ThemeMode, ActiveTab, Lang) {
    let mut mode = ThemeMode::Dark;
    let mut tab = ActiveTab::Overview;
    let mut lang = Lang::Tr;

    for arg in std::env::args().skip(1) {
        let lower = arg.to_ascii_lowercase();
        match lower.as_str() {
            "--theme=light" | "--screenshot-theme=light" | "--light" => mode = ThemeMode::Light,
            "--theme=dark" | "--screenshot-theme=dark" | "--dark" => mode = ThemeMode::Dark,
            "--lang=en" | "--en" | "--english" => lang = Lang::En,
            "--lang=tr" | "--tr" | "--turkish" => lang = Lang::Tr,
            "--tab=genel" | "--tab=overview" => tab = ActiveTab::Overview,
            "--tab=panel" => tab = ActiveTab::Panel,
            "--tab=hdcp" => tab = ActiveTab::Hdcp,
            "--tab=bitrate" | "--tab=bw" => tab = ActiveTab::Bitrate,
            "--tab=hdr" => tab = ActiveTab::Hdr,
            "--tab=edid" => tab = ActiveTab::Edid,
            "--tab=ayar" | "--tab=ayarlar" | "--tab=settings" => tab = ActiveTab::Settings,
            _ => {}
        }
    }
    (mode, tab, lang)
}

fn main() -> eframe::Result<()> {
    // Yükseltilmiş yardımcı mod: yalnızca NVIDIA profilini yazar ve çıkar (pencere açmaz).
    if std::env::args().any(|a| a == gsync::APPLY_PROFILE_ARG) {
        std::process::exit(gsync::run_apply_mode());
    }

    // Pencere/GPU bağlamı oluşturulmadan ÖNCE bu uygulama için G-SYNC'i kapat.
    gsync::ensure_disabled_for_app();

    // Vulkan ile çiz: NVIDIA'nın OpenGL pencerelerine çizdiği "G-SYNC / NORMAL" gösterge
    // katmanı Vulkan swapchain'inde görünmez. Vulkan yoksa GL'e düşer.
    if std::env::var_os("WGPU_BACKEND").is_none() {
        std::env::set_var("WGPU_BACKEND", "vulkan,gl");
    }

    let (initial_theme, initial_tab, initial_lang) = parse_cli_args();

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_transparent(true)
            .with_inner_size([750.0, 795.0])
            .with_min_inner_size([670.0, 620.0])
            .with_resizable(true)
            .with_title("T-Monitör Bilgi"),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native(
        "T-Monitör Bilgi",
        native_options,
        Box::new(move |cc| Ok(Box::new(HdcpApp::new(cc, initial_theme, initial_tab, initial_lang)))),
    )
}
