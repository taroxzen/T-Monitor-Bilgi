// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, Frame, Id, Margin, PointerButton, Pos2, Rect,
    ResizeDirection, RichText, ScrollArea, Sense, Shadow, Stroke, Ui, Vec2, ViewportCommand,
};

use crate::hdcp;
use crate::i18n::tr_or_en;
use crate::monitor;
use crate::theme::{
    self, NothingPalette, ThemeMode, WindowControlKind, bracket_nav_item,
    circular_instrument_gauge, code_well, draw_nothing_emblem, draw_subtle_dot_grid, font_doto,
    font_grotesk, font_mono, font_mono_bold, ghost_action, hairline_divider, pill_button_primary,
    pill_button_secondary, segmented_control, segmented_loading_bar, segmented_progress_bar,
    stat_row, surface_card, technical_badge, theme_toggle_switch, window_control_button,
};
use crate::types::{
    EdidInfo, HdcpReport, Lang, MonitorInfo, SystemSnapshot, VersionStatus, format_text_report,
};

const AUTHOR_GITHUB_URL: &str = "https://github.com/taroxzen";
const REPO_GITHUB_URL: &str = "https://github.com/taroxzen/T-Monitor-Bilgi";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Overview,
    Panel,
    Hdcp,
    Bitrate,
    Hdr,
    Edid,
    Settings,
}

pub struct HdcpApp {
    theme_mode: ThemeMode,
    applied_theme: Option<ThemeMode>,
    lang: Lang,
    active_tab: ActiveTab,
    snapshot: Option<SystemSnapshot>,
    selected_monitor: usize,
    show_raw_hex: bool,
    show_raw_caps: bool,
    show_all_modes: bool,
    scanning: bool,
    scan_rx: Option<Receiver<SystemSnapshot>>,
    scan_started_at: Option<Instant>,
    status_flash: Option<(String, Color32, Instant)>,
    reset_scroll_frames: u8,
}

impl HdcpApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial_mode: ThemeMode,
        initial_tab: ActiveTab,
        initial_lang: Lang,
    ) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        theme::apply_theme(&cc.egui_ctx, initial_mode);

        let mut app = Self {
            theme_mode: initial_mode,
            applied_theme: Some(initial_mode),
            lang: initial_lang,
            active_tab: initial_tab,
            snapshot: None,
            selected_monitor: 0,
            show_raw_hex: false,
            show_raw_caps: false,
            show_all_modes: false,
            scanning: false,
            scan_rx: None,
            scan_started_at: None,
            status_flash: None,
            reset_scroll_frames: 2,
        };
        app.start_scan(cc.egui_ctx.clone());
        app
    }

    fn start_scan(&mut self, ctx: egui::Context) {
        if self.scanning {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.scanning = true;
        self.scan_rx = Some(rx);
        self.scan_started_at = Some(Instant::now());

        thread::spawn(move || {
            let monitors = monitor::collect_monitors();
            let hdcp_report = hdcp::run_hdcp_check(&monitors);
            let snap = SystemSnapshot {
                monitors,
                hdcp: hdcp_report,
            };
            let _ = tx.send(snap);
            ctx.request_repaint();
        });
    }

    fn poll_background(&mut self) {
        if let Some(rx) = &self.scan_rx {
            if let Ok(snap) = rx.try_recv() {
                let first_load = self.snapshot.is_none();
                if self.selected_monitor >= snap.monitors.len() {
                    self.selected_monitor = 0;
                }
                self.snapshot = Some(snap);
                self.scanning = false;
                self.scan_rx = None;
                if first_load {
                    self.reset_scroll_frames = 2;
                }
            }
        }
    }

    fn copy_report(&mut self, ctx: &egui::Context, p: NothingPalette) {
        if let Some(snap) = &self.snapshot {
            let raw_report = format_text_report(snap);
            let report_text = tr_or_en(self.lang, &raw_report);
            ctx.copy_text(report_text);
            let msg = self.lang.pick("[KOPYALANDI]", "[COPIED]").to_owned();
            self.status_flash = Some((msg, p.success, Instant::now() + Duration::from_secs(3)));
        }
    }

    fn status_color(p: NothingPalette, status: VersionStatus) -> Color32 {
        match status {
            VersionStatus::Verified | VersionStatus::Compatible => p.success,
            VersionStatus::Degraded => p.warning,
            VersionStatus::Failed => p.accent,
            VersionStatus::Unknown => p.text_secondary,
        }
    }

    fn hero_signal_color(p: NothingPalette, report: &HdcpReport) -> Color32 {
        if report.error.is_some() {
            return p.accent;
        }
        if report.hdcp_22_plus_passed {
            p.success
        } else if report.hdcp_1x_passed {
            p.warning
        } else {
            p.accent
        }
    }

    fn handle_borderless_resize(ctx: &egui::Context, outer: Rect, is_maximized: bool) {
        if is_maximized {
            return;
        }
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        let m = 6.0;
        let on_left = pos.x <= outer.left() + m;
        let on_right = pos.x >= outer.right() - m;
        let on_top = pos.y <= outer.top() + m;
        let on_bottom = pos.y >= outer.bottom() - m;

        let dir = match (on_left, on_right, on_top, on_bottom) {
            (true, _, true, _) => Some(ResizeDirection::NorthWest),
            (_, true, true, _) => Some(ResizeDirection::NorthEast),
            (true, _, _, true) => Some(ResizeDirection::SouthWest),
            (_, true, _, true) => Some(ResizeDirection::SouthEast),
            (true, _, _, _) => Some(ResizeDirection::West),
            (_, true, _, _) => Some(ResizeDirection::East),
            (_, _, true, _) => Some(ResizeDirection::North),
            (_, _, _, true) => Some(ResizeDirection::South),
            _ => None,
        };

        if let Some(d) = dir {
            let icon = match d {
                ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
                ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
                ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
                ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
            };
            ctx.set_cursor_icon(icon);
            if ctx.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
            }
        }
    }

    fn render_custom_titlebar(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        p: NothingPalette,
        is_maximized: bool,
    ) {
        let bar_h = 44.0;
        let full_w = ui.available_width();
        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(full_w, bar_h), Sense::hover());

        let controls_w = 152.0;
        let drag_rect = Rect::from_min_max(
            bar_rect.min,
            Pos2::new(
                (bar_rect.right() - controls_w).max(bar_rect.left()),
                bar_rect.bottom(),
            ),
        );
        let drag_resp = ui.interact(
            drag_rect,
            Id::new("nothing_titlebar_drag"),
            Sense::click_and_drag(),
        );
        if drag_resp.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag_resp.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
        }

        let content_rect = bar_rect.shrink2(Vec2::new(20.0, 0.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
            ui.horizontal_centered(|ui| {
                let has_err = self
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.hdcp.error.as_ref())
                    .is_some();
                draw_nothing_emblem(ui, p, has_err || self.scanning);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(self.lang.pick("T-MONİTÖR BİLGİ", "T-MONITOR INFO"))
                        .font(font_mono_bold(11.5))
                        .color(p.text_display),
                );
                ui.add_space(10.0);

                let (status_txt, status_col) = if self.scanning {
                    (
                        self.lang.pick("[TARANIYOR...]", "[SCANNING...]").to_owned(),
                        p.warning,
                    )
                } else if let Some((ref msg, col, until)) = self.status_flash {
                    if Instant::now() < until {
                        (msg.clone(), col)
                    } else {
                        (
                            self.lang.pick("[HAZIR]", "[READY]").to_owned(),
                            p.text_disabled,
                        )
                    }
                } else if has_err {
                    (self.lang.pick("[HATA]", "[ERROR]").to_owned(), p.accent)
                } else if self.snapshot.is_some() {
                    (
                        self.lang.pick("[HAZIR]", "[READY]").to_owned(),
                        p.text_disabled,
                    )
                } else {
                    (
                        self.lang.pick("[BEKLİYOR]", "[IDLE]").to_owned(),
                        p.text_disabled,
                    )
                };

                ui.label(
                    RichText::new(status_txt)
                        .font(font_mono(10.0))
                        .color(status_col),
                );

                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if window_control_button(ui, p, WindowControlKind::Close).clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    ui.add_space(4.0);
                    if window_control_button(ui, p, WindowControlKind::Maximize { is_maximized })
                        .clicked()
                    {
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                    }
                    ui.add_space(4.0);
                    if window_control_button(ui, p, WindowControlKind::Minimize).clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                    }
                    ui.add_space(8.0);
                    let lang_lbl = if self.lang.is_en() { "EN" } else { "TR" };
                    if ghost_action(ui, p, lang_lbl).clicked() {
                        self.lang = if self.lang.is_en() { Lang::Tr } else { Lang::En };
                    }
                });
            });
        });

        ui.painter().hline(
            bar_rect.x_range(),
            bar_rect.bottom(),
            Stroke::new(1.0_f32, p.border),
        );
    }

    fn render_nav_and_controls(&mut self, ui: &mut Ui, ctx: &egui::Context, p: NothingPalette) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let tabs = [
                (ActiveTab::Overview, self.lang.pick("GENEL", "OVERVIEW")),
                (ActiveTab::Panel, "PANEL"),
                (ActiveTab::Hdcp, "HDCP"),
                (ActiveTab::Bitrate, self.lang.pick("BİTRATE", "BITRATE")),
                (ActiveTab::Hdr, "HDR"),
                (ActiveTab::Edid, "EDID"),
                (ActiveTab::Settings, self.lang.pick("AYAR", "SETTINGS")),
            ];
            for (tab, label) in tabs {
                if bracket_nav_item(ui, p, label, self.active_tab == tab).clicked() {
                    self.active_tab = tab;
                    self.reset_scroll_frames = 1;
                }
                ui.add_space(0.0);
            }

            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let btn_label = if self.scanning {
                    self.lang.pick("TARANIYOR", "SCANNING")
                } else if self.snapshot.is_some() {
                    self.lang.pick("YENİLE", "REFRESH")
                } else {
                    self.lang.pick("BAŞLAT", "START")
                };
                if pill_button_primary(ui, p, btn_label, !self.scanning).clicked() {
                    self.start_scan(ctx.clone());
                }

                ui.add_space(6.0);
                let can_copy = self.snapshot.is_some() && !self.scanning;
                if pill_button_secondary(ui, p, self.lang.pick("KOPYALA", "COPY"), can_copy)
                    .clicked()
                {
                    self.copy_report(ctx, p);
                }

                ui.add_space(8.0);
                theme_toggle_switch(ui, p, &mut self.theme_mode);
            });
        });
        ui.add_space(10.0);
        hairline_divider(ui, p.border);
    }

    fn render_monitor_selector_if_multi(
        &mut self,
        ui: &mut Ui,
        p: NothingPalette,
        monitors: &[MonitorInfo],
    ) {
        if monitors.len() > 1 {
            ui.add_space(10.0);
            let labels: Vec<String> = monitors
                .iter()
                .enumerate()
                .map(|(i, m)| format!("#{} {}", i + 1, m.friendly_name.to_uppercase()))
                .collect();
            segmented_control(ui, p, &labels, &mut self.selected_monitor);
        }
    }

    fn render_overview_tab(&mut self, ui: &mut Ui, p: NothingPalette) {
        let lang = self.lang;
        let hero_top = ui.cursor().top();
        let avail_w = ui.available_width();
        let dot_rect = Rect::from_min_size(
            Pos2::new(ui.cursor().left(), hero_top),
            Vec2::new(avail_w, 118.0),
        );
        let dot_col = if self.theme_mode.is_dark() {
            Color32::from_rgba_unmultiplied(0x33, 0x33, 0x33, 44)
        } else {
            Color32::from_rgba_unmultiplied(0x99, 0x99, 0x99, 46)
        };
        draw_subtle_dot_grid(ui, dot_rect, dot_col);

        ui.add_space(12.0);

        if self.scanning && self.snapshot.is_none() {
            ui.label(
                RichText::new(lang.pick("TARANIYOR", "SCANNING"))
                    .font(font_doto(46.0))
                    .color(p.text_display),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(lang.pick(
                    "[TARANIYOR...] HDR, DXGI 1.6, HDCP, EDID VE DDC/CI OKUNUYOR",
                    "[SCANNING...] READING HDR, DXGI 1.6, HDCP, EDID & DDC/CI",
                ))
                .font(font_mono(10.5))
                .color(p.text_secondary),
            );
            ui.add_space(18.0);
            let elapsed = self
                .scan_started_at
                .map(|t| t.elapsed().as_secs_f64())
                .unwrap_or(0.0);
            segmented_loading_bar(ui, p, elapsed, 10.0);
            ui.add_space(24.0);
            return;
        }

        let Some(snap) = self.snapshot.clone() else {
            return;
        };

        self.render_monitor_selector_if_multi(ui, p, &snap.monitors);
        if snap.monitors.len() > 1 {
            ui.add_space(8.0);
        }

        let mon = snap
            .monitors
            .get(self.selected_monitor)
            .or_else(|| snap.monitors.first());

        let signal_col = Self::hero_signal_color(p, &snap.hdcp);
        let hero_size = if avail_w < 560.0 { 44.0 } else { 52.0 };

        let hero_title = mon
            .map(|m| m.friendly_name.to_uppercase())
            .unwrap_or_else(|| snap.hdcp.effective_max_label.clone());

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&hero_title)
                            .font(font_doto(hero_size))
                            .color(p.text_display),
                    );
                    ui.add_space(8.0);
                    let (dot_alloc, _) =
                        ui.allocate_exact_size(Vec2::new(14.0, hero_size), Sense::hover());
                    ui.painter().circle_filled(
                        Pos2::new(dot_alloc.center().x, dot_alloc.top() + 14.0),
                        5.0,
                        signal_col,
                    );
                });
                ui.add_space(4.0);
                if let Some(m) = mon {
                    let sub = format!(
                        "{}×{} // {} // {}",
                        m.width,
                        m.height,
                        tr_or_en(lang, &m.connector).to_uppercase(),
                        m.adapter_name.to_uppercase()
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(sub)
                                .font(font_mono(10.0))
                                .color(p.text_secondary),
                        )
                        .wrap(),
                    );
                }
                if let Some(driver) = &snap.hdcp.driver_hdcp_detail {
                    ui.add_space(3.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr_or_en(lang, driver))
                                .font(font_mono(9.5))
                                .color(p.text_disabled),
                        )
                        .wrap(),
                    );
                }
            });

            if let Some(m) = mon {
                ui.with_layout(egui::Layout::right_to_left(Align::TOP), |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(136.0, 84.0),
                        egui::Layout::top_down(Align::Max),
                        |ui| {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!("{} HZ", m.refresh_hz))
                                    .font(font_doto(34.0))
                                    .color(p.text_display),
                            );
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new(format!(
                                    "{:.2} GBPS · {}-BIT",
                                    m.bandwidth.wire_video_gbps, m.hdr.bits_per_channel
                                ))
                                .font(font_mono(9.5))
                                .color(p.text_secondary),
                            );
                            ui.add_space(6.0);
                            let segs = 12usize;
                            let ratio = (m.bandwidth.link_utilization_pct / 100.0).clamp(0.0, 1.0);
                            let filled = (ratio * segs as f32).round().max(1.0) as usize;
                            let bar_col = if m.bandwidth.link_utilization_pct > 93.0 {
                                p.warning
                            } else {
                                p.success
                            };
                            segmented_progress_bar(ui, p, segs, filled, bar_col, 5.0);
                        },
                    );
                });
            }
        });

        if self.scanning {
            ui.add_space(8.0);
            let elapsed = self
                .scan_started_at
                .map(|t| t.elapsed().as_secs_f64())
                .unwrap_or(0.0);
            segmented_loading_bar(ui, p, elapsed, 6.0);
        }

        ui.add_space(14.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(lang.pick(
                    "01 // PANEL & SİNYAL YETENEKLERİ",
                    "01 // PANEL & SIGNAL CAPABILITIES",
                ))
                .font(font_mono(10.5))
                .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if ghost_action(ui, p, lang.pick("HDR & RENK →", "HDR & COLOR →")).clicked() {
                    self.active_tab = ActiveTab::Hdr;
                    self.reset_scroll_frames = 1;
                }
            });
        });

        ui.add_space(6.0);

        if let Some(m) = mon {
            ui.columns(4, |cols| {
                surface_card(p, Margin::symmetric(10, 9)).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("HDCP / DRM")
                            .font(font_mono(9.5))
                            .color(p.text_disabled),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(&snap.hdcp.effective_max_label)
                            .font(font_mono_bold(13.0))
                            .color(p.text_display),
                    );
                    ui.add_space(5.0);
                    let drm_txt = if snap.hdcp.hdcp_22_plus_passed {
                        lang.pick("4K & HDR AÇIK", "4K & HDR READY")
                    } else if snap.hdcp.hdcp_1x_passed {
                        lang.pick("1080P SDR AÇIK", "1080P SDR ONLY")
                    } else {
                        lang.pick("480P KISITLI", "480P LIMITED")
                    };
                    ui.label(
                        RichText::new(drm_txt)
                            .font(font_mono_bold(9.5))
                            .color(signal_col),
                    );
                });

                surface_card(p, Margin::symmetric(10, 9)).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(lang.pick("HDR DESTEĞİ", "HDR SUPPORT"))
                            .font(font_mono(9.5))
                            .color(p.text_disabled),
                    );
                    ui.add_space(3.0);
                    let edid_hdr = m.edid.as_ref().map(|e| e.hdr_metadata_present).unwrap_or(false);
                    let (hdr_val, hdr_sub, hdr_col) = if m.hdr.hdr_enabled {
                        (
                            "HDR10",
                            lang.pick("WINDOWS AKTİF", "WINDOWS ACTIVE"),
                            p.success,
                        )
                    } else if m.hdr.hdr_supported || edid_hdr {
                        (
                            "HDR READY",
                            lang.pick("DESTEKLİ (KAPALI)", "SUPPORTED (OFF)"),
                            p.warning,
                        )
                    } else {
                        (
                            "SDR",
                            lang.pick("DESTEKLENMİYOR", "NOT SUPPORTED"),
                            p.text_secondary,
                        )
                    };
                    ui.label(
                        RichText::new(hdr_val)
                            .font(font_mono_bold(13.0))
                            .color(p.text_display),
                    );
                    ui.add_space(5.0);
                    ui.label(
                        RichText::new(hdr_sub)
                            .font(font_mono_bold(9.5))
                            .color(hdr_col),
                    );
                });

                surface_card(p, Margin::symmetric(10, 9)).show(&mut cols[2], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(lang.pick("YENİLEME / VRR", "REFRESH / VRR"))
                            .font(font_mono(9.5))
                            .color(p.text_disabled),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!("{} HZ", m.refresh_hz))
                            .font(font_mono_bold(13.0))
                            .color(p.text_display),
                    );
                    ui.add_space(5.0);
                    let vrr = m.edid.as_ref().map(|e| e.vrr_supported).unwrap_or(false);
                    ui.label(
                        RichText::new(if vrr {
                            "FREESYNC / VRR"
                        } else {
                            lang.pick("SABİT HIZ", "FIXED RATE")
                        })
                        .font(font_mono_bold(9.5))
                        .color(if vrr { p.success } else { p.text_secondary }),
                    );
                });

                surface_card(p, Margin::symmetric(10, 9)).show(&mut cols[3], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(lang.pick("ANLIK BİTRATE", "LIVE BITRATE"))
                            .font(font_mono(9.5))
                            .color(p.text_disabled),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!("{:.2} GBPS", m.bandwidth.wire_video_gbps))
                            .font(font_mono_bold(12.5))
                            .color(p.text_display),
                    );
                    ui.add_space(5.0);
                    ui.label(
                        RichText::new(format!(
                            "{} {:.2}G (%{:.0})",
                            lang.pick("MAKS", "MAX"),
                            m.bandwidth.link_max_net_gbps,
                            m.bandwidth.link_utilization_pct
                        ))
                        .font(font_mono_bold(9.5))
                        .color(if m.bandwidth.link_utilization_pct > 92.0 {
                            p.warning
                        } else {
                            p.success
                        }),
                    );
                });
            });
        }

        ui.add_space(16.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(lang.pick(
                    "02 // AKTİF EKRAN & DDC/CI DONANIM ÖZETİ",
                    "02 // ACTIVE DISPLAY & DDC/CI HARDWARE SUMMARY",
                ))
                .font(font_mono(10.5))
                .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if ghost_action(ui, p, lang.pick("TÜM EDID KODLARI →", "ALL EDID CODES →"))
                    .clicked()
                {
                    self.active_tab = ActiveTab::Edid;
                    self.reset_scroll_frames = 1;
                }
            });
        });

        ui.add_space(5.0);
        hairline_divider(ui, p.border_visible);

        if let Some(m) = mon {
            let mode = format!(
                "{} × {} @ {} Hz ({} {} Hz) // {}",
                m.width,
                m.height,
                m.refresh_hz,
                lang.pick("Maks", "Max"),
                m.max_refresh_hz,
                m.aspect_ratio
            );
            stat_row(
                ui,
                p,
                lang.pick("AKTİF MOD / ORAN", "ACTIVE MODE / ASPECT"),
                &mode,
                Some(p.text_display),
            );
            hairline_divider(ui, p.border);

            let bw_summary = format!(
                "{:.2} Gbps {} / {:.2} Gbps {} ({:.2} Gbps {}) // {:.1} MHz PCLK",
                m.bandwidth.wire_video_gbps,
                lang.pick("aktif", "active"),
                m.bandwidth.link_max_net_gbps,
                lang.pick("maks net", "max net"),
                m.bandwidth.link_max_gross_gbps,
                lang.pick("brüt", "gross"),
                m.bandwidth.pixel_clock_mhz
            );
            stat_row(
                ui,
                p,
                lang.pick("BİTRATE / TAVAN", "BITRATE / CEILING"),
                &bw_summary,
                Some(p.text_display),
            );
            hairline_divider(ui, p.border);

            stat_row(
                ui,
                p,
                lang.pick("HDCP KARŞILIĞI", "HDCP UNLOCKS"),
                &tr_or_en(lang, &snap.hdcp.practical_tier_summary),
                Some(signal_col),
            );
            hairline_divider(ui, p.border);

            let gamut_line = m
                .hdr
                .chromaticity
                .as_ref()
                .map(|c| {
                    format!(
                        "sRGB %{:.0} // DCI-P3 %{:.0} // Adobe %{:.0}",
                        c.srgb_coverage_pct, c.dci_p3_coverage_pct, c.adobe_rgb_coverage_pct
                    )
                })
                .unwrap_or_else(|| m.hdr.color_space.clone());
            stat_row(
                ui,
                p,
                lang.pick("RENK GAMUTI", "COLOR GAMUT"),
                &gamut_line,
                None,
            );
            hairline_divider(ui, p.border);

            stat_row(
                ui,
                p,
                lang.pick("OEM PANEL / SCALER", "OEM PANEL / SCALER"),
                &format!(
                    "{} // {}",
                    tr_or_en(lang, &m.panel.panel_oem_supplier),
                    tr_or_en(lang, &m.panel.scaler_controller)
                ),
                None,
            );
            hairline_divider(ui, p.border);

            // GENEL'e taşınan 3 DDC/CI donanım bilgisi: Aktif Giriş (0x60), MCCS Sürümü (0xDF), Kullanım (0xC0)
            let ddc_input = m
                .ddc
                .input_source
                .as_deref()
                .unwrap_or_else(|| lang.pick("Raporlanmadı", "Not Reported"));
            stat_row(
                ui,
                p,
                lang.pick("AKTİF GİRİŞ (VCP 0x60)", "ACTIVE INPUT (VCP 0x60)"),
                ddc_input,
                Some(if m.ddc.input_source.is_some() {
                    p.success
                } else {
                    p.text_disabled
                }),
            );
            hairline_divider(ui, p.border);

            let mccs_val = m
                .ddc
                .mccs_version
                .as_deref()
                .unwrap_or_else(|| lang.pick("Raporlanmadı", "Not Reported"));
            stat_row(
                ui,
                p,
                lang.pick("MCCS SÜRÜMÜ (VCP 0xDF)", "MCCS VERSION (VCP 0xDF)"),
                mccs_val,
                None,
            );
            hairline_divider(ui, p.border);

            let usage_val = m
                .ddc
                .usage_hours
                .map(|h| format!("{} {}", h, lang.pick("saat", "hours")))
                .unwrap_or_else(|| lang.pick("Raporlanmadı", "Not Reported").to_owned());
            stat_row(
                ui,
                p,
                lang.pick("KULLANIM (VCP 0xC0)", "USAGE TIME (VCP 0xC0)"),
                &usage_val,
                Some(if m.ddc.usage_hours.is_some() {
                    p.text_display
                } else {
                    p.text_disabled
                }),
            );
            hairline_divider(ui, p.border);
        }

        self.render_whisper_footer(ui, p, &snap.hdcp.timestamp);
    }

    fn render_panel_tab(&mut self, ui: &mut Ui, p: NothingPalette) {
        let lang = self.lang;
        let Some(snap) = self.snapshot.clone() else {
            ui.add_space(24.0);
            ui.label(
                RichText::new(lang.pick(
                    "[TARANIYOR...] PANEL ÜRETİCİ VE SCALER KİMLİĞİ OKUNUYOR",
                    "[SCANNING...] READING PANEL MANUFACTURER & SCALER IDENTITY",
                ))
                .font(font_mono(11.0))
                .color(p.text_secondary),
            );
            return;
        };
        self.render_monitor_selector_if_multi(ui, p, &snap.monitors);
        let Some(mon) = snap
            .monitors
            .get(self.selected_monitor)
            .or_else(|| snap.monitors.first())
        else {
            return;
        };
        let pan = &mon.panel;
        let ddc = &mon.ddc;

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("PANEL & SCALER")
                    .font(font_doto(30.0))
                    .color(p.text_display),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let lock_txt = ddc
                    .live_v_freq_hz
                    .map(|hz| {
                        format!(
                            "{}: {hz:.2} HZ",
                            lang.pick("SCALER KİLİTLİ", "SCALER LOCKED")
                        )
                    })
                    .unwrap_or_else(|| tr_or_en(lang, &pan.panel_oem_confidence));
                ui.label(
                    RichText::new(lock_txt)
                        .font(font_mono_bold(10.5))
                        .color(p.success),
                );
            });
        });
        ui.label(
            RichText::new(lang.pick(
                "OEM PANEL HÜCRESİ, MARKA ÜRETİCİ, SCALER ÇİPİ VE FABRİKA VCP VERİLERİ",
                "OEM PANEL CELL, BRAND VENDOR, SCALER IC & FACTORY VCP TELEMETRY",
            ))
            .font(font_mono(10.0))
            .color(p.text_secondary),
        );

        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(lang.pick(
                    "01 // PANEL ÜRETİCİSİ & HÜCRE MİMARİSİ",
                    "01 // PANEL MANUFACTURER & CELL ARCHITECTURE",
                ))
                .font(font_mono(10.5))
                .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                technical_badge(ui, p, &tr_or_en(lang, &pan.panel_oem_confidence));
            });
        });
        ui.add_space(6.0);
        hairline_divider(ui, p.border_visible);

        stat_row(
            ui,
            p,
            lang.pick("MARKA ÜRETİCİ (PNP)", "BRAND VENDOR (PNP)"),
            &tr_or_en(lang, &pan.brand_vendor_full),
            Some(p.text_display),
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("OEM PANEL ÜRETİCİSİ", "OEM PANEL SUPPLIER"),
            &tr_or_en(lang, &pan.panel_oem_supplier),
            Some(if pan.is_direct_panel_pnp || pan.raw_panel_cell_code.is_some() {
                p.success
            } else {
                p.warning
            }),
        );
        hairline_divider(ui, p.border);

        let cell_str = pan.raw_panel_cell_code.as_deref().unwrap_or_else(|| {
            lang.pick(
                "EDID 0xFE Alanında Gizli (Servis Menüsünde Yazar)",
                "Hidden in Desktop EDID 0xFE (Shown in OSD Service Menu)",
            )
        });
        stat_row(
            ui,
            p,
            lang.pick("HÜCRE PARÇA KODU", "CELL PART NUMBER"),
            cell_str,
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("PANEL MİMARİSİ", "PANEL ARCHITECTURE"),
            &tr_or_en(lang, &pan.panel_architecture),
            Some(p.text_display),
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("BİT DERİNLİĞİ YAPISI", "BIT DEPTH MECHANISM"),
            &tr_or_en(lang, &pan.bit_depth_mechanism),
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("ARKA AYDINLATMA", "BACKLIGHT & SURFACE"),
            &tr_or_en(lang, &pan.backlight_gamut_class),
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("ALT PİKSEL & ARALIK", "SUBPIXEL & PITCH"),
            &tr_or_en(lang, &pan.subpixel_and_pitch),
            None,
        );
        hairline_divider(ui, p.border);

        ui.add_space(18.0);
        ui.label(
            RichText::new(lang.pick(
                "02 // SCALER KONTROLCÜ ÇİPİ & CANLI FABRİKA VCP TELEMETRİSİ",
                "02 // SCALER CONTROLLER IC & LIVE FACTORY VCP TELEMETRY",
            ))
            .font(font_mono(10.5))
            .color(p.text_secondary),
        );
        ui.add_space(6.0);
        hairline_divider(ui, p.border_visible);

        stat_row(
            ui,
            p,
            lang.pick("SCALER ÇİPİ (VCP 0xC8)", "SCALER IC (VCP 0xC8)"),
            &tr_or_en(lang, &pan.scaler_controller),
            Some(if ddc.controller_mfg.is_some() {
                p.success
            } else {
                p.text_secondary
            }),
        );
        hairline_divider(ui, p.border);

        if let Some(ref fw) = ddc.firmware_info {
            stat_row(
                ui,
                p,
                "FIRMWARE & APP KEY",
                &tr_or_en(lang, fw),
                None,
            );
            hairline_divider(ui, p.border);
        }

        stat_row(
            ui,
            p,
            lang.pick("FİZİKSEL GİRİŞ PORTLARI", "PHYSICAL INPUT PORTS"),
            &tr_or_en(lang, &pan.physical_ports_map),
            Some(p.text_display),
        );
        hairline_divider(ui, p.border);

        if ddc.live_v_freq_hz.is_some() || ddc.live_h_freq_khz.is_some() {
            let v_str = ddc
                .live_v_freq_hz
                .map(|v| format!("{} {v:.2} Hz", lang.pick("Dikey", "Vertical")))
                .unwrap_or_default();
            let h_str = ddc
                .live_h_freq_khz
                .map(|h| format!("{} {h:.1} kHz", lang.pick("Yatay", "Horizontal")))
                .unwrap_or_default();
            let freq = [v_str, h_str]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("  //  ");
            stat_row(
                ui,
                p,
                lang.pick("CANLI SCALER FREKANSI", "LIVE SCALER FREQUENCY"),
                &freq,
                None,
            );
            hairline_divider(ui, p.border);
        }

        if ddc.color_preset.is_some() || ddc.rgb_gain.is_some() {
            let preset = ddc
                .color_preset
                .as_deref()
                .map(|s| tr_or_en(lang, s))
                .unwrap_or_default();
            let rgb = ddc
                .rgb_gain
                .map(|(r, g, b)| format!("RGB Gain: R={r} · G={g} · B={b}"))
                .unwrap_or_default();
            let line = [preset, rgb]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("  //  ");
            stat_row(
                ui,
                p,
                lang.pick("RENK PROFİLİ & KAZANÇ", "COLOR PRESET & GAIN"),
                &line,
                None,
            );
            hairline_divider(ui, p.border);
        }

        if ddc.display_mode_vcp.is_some() || ddc.power_mode.is_some() {
            let dm = ddc
                .display_mode_vcp
                .as_deref()
                .map(|s| tr_or_en(lang, s))
                .unwrap_or_default();
            let pm = ddc
                .power_mode
                .as_deref()
                .map(|s| tr_or_en(lang, s))
                .unwrap_or_default();
            let line = [dm, pm]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("  //  ");
            stat_row(
                ui,
                p,
                lang.pick("OSD MODU & GÜÇ", "OSD MODE & POWER"),
                &line,
                None,
            );
            hairline_divider(ui, p.border);
        }

        if ddc.audio_volume.is_some() || ddc.usage_hours.is_some() {
            let vol = ddc
                .audio_volume
                .map(|(c, m)| format!("{}: {c}/{m}", lang.pick("Ses Çıkışı", "Audio Out")))
                .unwrap_or_default();
            let hrs = ddc
                .usage_hours
                .map(|h| {
                    format!(
                        "{}: {h} {}",
                        lang.pick("Çalışma Süresi", "Usage"),
                        lang.pick("saat", "hrs")
                    )
                })
                .unwrap_or_default();
            let line = [vol, hrs]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("  //  ");
            stat_row(
                ui,
                p,
                lang.pick("SES & PANEL ÖMRÜ", "AUDIO & PANEL HOURS"),
                &line,
                None,
            );
            hairline_divider(ui, p.border);
        }

        if ddc.whql_certified.is_some() || ddc.eeprom_bytes.is_some() || ddc.mccs_version.is_some()
        {
            let whql = ddc
                .whql_certified
                .map(|w| {
                    if w {
                        lang.pick("MS WHQL Onaylı", "MS WHQL Certified")
                    } else {
                        lang.pick("WHQL Yok", "No WHQL")
                    }
                })
                .unwrap_or_default()
                .to_owned();
            let eep = ddc
                .eeprom_bytes
                .map(|b| format!("{b} Byte EEPROM"))
                .unwrap_or_default();
            let mccs = ddc.mccs_version.clone().unwrap_or_default();
            let line = [mccs, whql, eep]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("  //  ");
            stat_row(ui, p, "MCCS / WHQL / EEPROM", &line, None);
            hairline_divider(ui, p.border);
        }

        ui.add_space(16.0);
        surface_card(p, Margin::symmetric(14, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(lang.pick(
                    "TEKNİK PANEL TESPİT NOTU",
                    "TECHNICAL PANEL DETECTION NOTE",
                ))
                .font(font_mono_bold(10.0))
                .color(p.text_secondary),
            );
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new(tr_or_en(lang, &pan.engineering_note))
                        .font(font_grotesk(12.0))
                        .color(p.text_primary),
                )
                .wrap(),
            );
        });

        if let Some(ref caps) = ddc.capabilities_raw {
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(lang.pick(
                        "HAM MCCS CAPABILITIES DİZGESİ",
                        "RAW MCCS CAPABILITIES STRING",
                    ))
                    .font(font_mono(10.5))
                    .color(p.text_secondary),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let lbl = if self.show_raw_caps {
                        lang.pick("GİZLE", "HIDE")
                    } else {
                        lang.pick("GÖSTER", "SHOW")
                    };
                    if ghost_action(ui, p, lbl).clicked() {
                        self.show_raw_caps = !self.show_raw_caps;
                    }
                });
            });
            if self.show_raw_caps {
                ui.add_space(8.0);
                code_well(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            RichText::new(caps)
                                .font(font_mono(10.0))
                                .color(p.text_primary),
                        )
                        .wrap()
                        .selectable(true),
                    );
                });
            }
        }

        self.render_whisper_footer(ui, p, &snap.hdcp.timestamp);
    }

    fn render_bitrate_tab(&mut self, ui: &mut Ui, p: NothingPalette) {
        let lang = self.lang;
        let Some(snap) = self.snapshot.clone() else {
            ui.add_space(24.0);
            ui.label(
                RichText::new(lang.pick(
                    "[TARANIYOR...] BİTRATE VE BANT GENİŞLİĞİ HESAPLANIYOR",
                    "[SCANNING...] COMPUTING BITRATE & LINK BANDWIDTH",
                ))
                .font(font_mono(11.0))
                .color(p.text_secondary),
            );
            return;
        };
        self.render_monitor_selector_if_multi(ui, p, &snap.monitors);
        let Some(mon) = snap
            .monitors
            .get(self.selected_monitor)
            .or_else(|| snap.monitors.first())
        else {
            return;
        };
        let bw = &mon.bandwidth;

        ui.add_space(14.0);
        let ratio = (bw.link_utilization_pct / 100.0).clamp(0.0, 1.0);
        let util_col = if bw.link_utilization_pct > 93.0 {
            p.warning
        } else {
            p.success
        };

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("{:.2} GBPS", bw.wire_video_gbps))
                        .font(font_doto(46.0))
                        .color(p.text_display),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{} // {}: {:.2} GBPS",
                        lang.pick("ANLIK NET VİDEO BİTRATE", "LIVE NET VIDEO BITRATE"),
                        lang.pick("BRÜT HAT", "GROSS LINE"),
                        bw.gross_line_gbps
                    ))
                    .font(font_mono(10.5))
                    .color(p.text_secondary),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!(
                        "{} // {} {:.2} GBPS NET ({:.2} GBPS {})",
                        bw.link_standard_estimate.to_uppercase(),
                        lang.pick("MAKS", "MAX"),
                        bw.link_max_net_gbps,
                        bw.link_max_gross_gbps,
                        lang.pick("BRÜT", "GROSS")
                    ))
                    .font(font_mono(9.5))
                    .color(p.text_disabled),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(Align::TOP), |ui| {
                circular_instrument_gauge(
                    ui,
                    p,
                    ratio,
                    &format!("%{:.0}", bw.link_utilization_pct),
                    lang.pick("KAPASİTE", "LOAD"),
                    util_col,
                    96.0,
                );
            });
        });

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(lang.pick(
                    "01 // KABLO BANT GENİŞLİĞİ DOLULUĞU",
                    "01 // CABLE BANDWIDTH UTILIZATION",
                ))
                .font(font_mono(10.5))
                .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{:.2} / {:.2} GBPS NET",
                        bw.wire_video_gbps, bw.link_max_net_gbps
                    ))
                    .font(font_mono_bold(10.5))
                    .color(util_col),
                );
            });
        });
        ui.add_space(6.0);
        let segs = 20usize;
        let filled = (ratio * segs as f32).round() as usize;
        segmented_progress_bar(ui, p, segs, filled, util_col, 9.0);

        ui.add_space(16.0);
        hairline_divider(ui, p.border_visible);

        let pclk_label = if bw.pixel_clock_exact {
            format!(
                "{:.2} MHz ({})",
                bw.pixel_clock_mhz,
                lang.pick("Donanım Sinyali", "Hardware Signal")
            )
        } else {
            format!(
                "~{:.2} MHz ({})",
                bw.pixel_clock_mhz,
                lang.pick("CVT-RB2 Tahmini", "CVT-RB2 Estimate")
            )
        };
        stat_row(
            ui,
            p,
            lang.pick("AKTİF PİKSEL SAATİ", "ACTIVE PIXEL CLOCK"),
            &pclk_label,
            Some(p.text_display),
        );
        hairline_divider(ui, p.border);

        if bw.h_total > 0 && bw.v_total > 0 {
            stat_row(
                ui,
                p,
                lang.pick("TOPLAM SİNYAL KARESİ", "TOTAL SIGNAL FRAME"),
                &format!(
                    "{} × {} px ({}: {} × {} + Blanking)",
                    bw.h_total,
                    bw.v_total,
                    lang.pick("Aktif", "Active"),
                    mon.width,
                    mon.height
                ),
                None,
            );
            hairline_divider(ui, p.border);
        }

        stat_row(
            ui,
            p,
            lang.pick("SAF GÖRÜNTÜ VERİSİ", "ACTIVE PAYLOAD DATA"),
            &format!(
                "{:.2} Gbps ({:.0} bpp · {} {}-bit)",
                bw.active_payload_gbps,
                bw.effective_bpp,
                mon.hdr.color_encoding,
                mon.hdr.bits_per_channel
            ),
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("NET VİDEO BİTRATE", "NET VIDEO BITRATE"),
            &format!(
                "{:.2} Gbps ({:.0} Mbps, {})",
                bw.wire_video_gbps,
                bw.wire_video_gbps * 1000.0,
                lang.pick("blanking dahil", "incl. blanking")
            ),
            Some(p.text_display),
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("BRÜT HAT BİTRATE", "GROSS LINE BITRATE"),
            &format!(
                "{:.2} Gbps ({})",
                bw.gross_line_gbps,
                lang.pick(
                    "8b/10b veya FRL hat kodlaması dahil",
                    "incl. 8b/10b or FRL line coding"
                )
            ),
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("BAĞLANTI MAKS VERİ", "LINK MAX CAPACITY"),
            &format!(
                "{} — {} {:.2} Gbps net / {:.2} Gbps {}",
                bw.link_standard_estimate,
                lang.pick("En fazla", "Max"),
                bw.link_max_net_gbps,
                bw.link_max_gross_gbps,
                lang.pick("brüt", "gross")
            ),
            Some(p.success),
        );
        hairline_divider(ui, p.border);

        if let (Some(max_pclk), Some(b8), Some(b10)) = (
            bw.edid_max_pclk_mhz,
            bw.edid_max_8bit_gbps,
            bw.edid_max_10bit_gbps,
        ) {
            stat_row(
                ui,
                p,
                lang.pick("MONİTÖR EDID TAVANI", "MONITOR EDID CEILING"),
                &format!(
                    "{max_pclk} MHz PCLK // {} {b8:.2} Gbps (8-bit) · {b10:.2} Gbps (10-bit)",
                    lang.pick("En fazla", "Max")
                ),
                Some(p.text_display),
            );
            hairline_divider(ui, p.border);
        }

        ui.add_space(18.0);
        ui.label(
            RichText::new(lang.pick(
                "02 // BU BANT GENİŞLİĞİ EN FAZLA NE VERİR? (SIKIŞTIRMASIZ TAVAN)",
                "02 // MAX UNCOMPRESSED REFRESH RATE BY RESOLUTION",
            ))
            .font(font_mono(10.5))
            .color(p.text_secondary),
        );
        ui.add_space(6.0);
        hairline_divider(ui, p.border_visible);

        for (tier, cap) in &bw.max_capability_notes {
            stat_row(ui, p, tier, &tr_or_en(lang, cap), None);
            hairline_divider(ui, p.border);
        }

        self.render_whisper_footer(ui, p, &snap.hdcp.timestamp);
    }

    fn render_hdr_tab(&mut self, ui: &mut Ui, p: NothingPalette) {
        let lang = self.lang;
        let Some(snap) = self.snapshot.clone() else {
            ui.add_space(24.0);
            ui.label(
                RichText::new(lang.pick(
                    "[TARANIYOR...] HDR VE RENK VERİLERİ OKUNUYOR",
                    "[SCANNING...] READING HDR & COLOR CAPABILITIES",
                ))
                .font(font_mono(11.0))
                .color(p.text_secondary),
            );
            return;
        };
        self.render_monitor_selector_if_multi(ui, p, &snap.monitors);
        let Some(mon) = snap
            .monitors
            .get(self.selected_monitor)
            .or_else(|| snap.monitors.first())
        else {
            return;
        };
        let hdr = &mon.hdr;
        let edid_hdr = mon
            .edid
            .as_ref()
            .map(|e| e.hdr_metadata_present)
            .unwrap_or(false);

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("HDR & COLOR")
                    .font(font_doto(30.0))
                    .color(p.text_display),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let (tag, col) = if hdr.hdr_enabled {
                    (lang.pick("HDR AKTİF", "HDR ACTIVE"), p.success)
                } else if hdr.hdr_supported || edid_hdr {
                    (
                        lang.pick("HDR DESTEKLİ (KAPALI)", "HDR SUPPORTED (OFF)"),
                        p.warning,
                    )
                } else {
                    (lang.pick("SDR PANEL", "SDR PANEL"), p.text_secondary)
                };
                ui.label(RichText::new(tag).font(font_mono_bold(11.0)).color(col));
            });
        });
        ui.label(
            RichText::new(lang.pick(
                "DXGI 1.6 + WINDOWS DISPLAYCONFIG + CIE 1931 GAMUT ANALİZİ",
                "DXGI 1.6 + WINDOWS DISPLAYCONFIG + CIE 1931 GAMUT ANALYSIS",
            ))
            .font(font_mono(10.0))
            .color(p.text_secondary),
        );

        ui.add_space(14.0);

        if let Some(c) = &hdr.chromaticity {
            surface_card(p, Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(lang.pick(
                            "RENK GAMUTI KAPSAMA ALANI (CIE 1931)",
                            "COLOR GAMUT COVERAGE AREA (CIE 1931)",
                        ))
                        .font(font_mono(10.0))
                        .color(p.text_secondary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        technical_badge(ui, p, &c.source.to_uppercase());
                    });
                });
                ui.add_space(10.0);

                for (name, pct) in [
                    ("sRGB", c.srgb_coverage_pct),
                    ("DCI-P3", c.dci_p3_coverage_pct),
                    ("ADOBE RGB", c.adobe_rgb_coverage_pct),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(name)
                                .font(font_mono_bold(11.0))
                                .color(p.text_primary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            let col = if pct >= 95.0 {
                                p.success
                            } else if pct >= 80.0 {
                                p.text_display
                            } else {
                                p.warning
                            };
                            ui.label(
                                RichText::new(format!("%{pct:.1}"))
                                    .font(font_mono_bold(11.0))
                                    .color(col),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    let segs = 20usize;
                    let filled = ((pct.min(100.0) / 100.0) * segs as f32).round() as usize;
                    let bar_col = if pct >= 95.0 { p.success } else { p.text_display };
                    segmented_progress_bar(ui, p, segs, filled, bar_col, 7.0);
                    ui.add_space(10.0);
                }
            });
            ui.add_space(16.0);
        }

        hairline_divider(ui, p.border_visible);
        stat_row(
            ui,
            p,
            lang.pick("WINDOWS HDR DESTEĞİ", "WINDOWS HDR SUPPORT"),
            if hdr.hdr_supported {
                lang.pick("Evet (DisplayConfig)", "Yes (DisplayConfig)")
            } else if edid_hdr {
                lang.pick("EDID HDR Statik Metadata Var", "EDID HDR Static Metadata")
            } else {
                lang.pick("Desteklenmiyor", "Not Supported")
            },
            Some(if hdr.hdr_supported || edid_hdr {
                p.success
            } else {
                p.text_secondary
            }),
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("WINDOWS HDR DURUMU", "WINDOWS HDR STATE"),
            if hdr.hdr_enabled {
                lang.pick("AKTİF", "ACTIVE")
            } else if hdr.force_disabled {
                lang.pick("Zorla Devre Dışı", "Force Disabled")
            } else {
                lang.pick(
                    "Kapalı (Ayarlar → Ekran → HDR'dan açılabilir)",
                    "Off (Can be enabled in Settings → Display → HDR)",
                )
            },
            Some(if hdr.hdr_enabled {
                p.success
            } else {
                p.warning
            }),
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("RENK UZAYI (DXGI 1.6)", "COLOR SPACE (DXGI 1.6)"),
            &hdr.color_space,
            Some(p.text_display),
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("KABLO RENK FORMATI", "WIRE COLOR FORMAT"),
            &format!(
                "{} // {}-bit / {}",
                hdr.color_encoding,
                hdr.bits_per_channel,
                lang.pick("kanal", "channel")
            ),
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("GENİŞ RENK GAMI (WCG)", "WIDE COLOR GAMUT (WCG)"),
            if hdr.wide_color_enforced {
                lang.pick("Aktif (Zorunlu)", "Active (Enforced)")
            } else {
                lang.pick("Standart", "Standard")
            },
            None,
        );
        hairline_divider(ui, p.border);

        if let Some(sdr) = hdr.sdr_white_level_nits {
            stat_row(
                ui,
                p,
                lang.pick("SDR BEYAZ SEVİYESİ", "SDR WHITE LEVEL"),
                &format!(
                    "{sdr:.0} nit ({})",
                    lang.pick("Windows HDR kaydırıcısı", "Windows HDR slider")
                ),
                None,
            );
            hairline_divider(ui, p.border);
        }

        if let Some(max_l) = hdr.max_luminance_nits {
            stat_row(
                ui,
                p,
                lang.pick("TEPE PARLAKLIK (MAX)", "PEAK LUMINANCE (MAX)"),
                &format!("{max_l:.0} nit"),
                None,
            );
            hairline_divider(ui, p.border);
        }
        if let Some(ff_l) = hdr.max_full_frame_nits {
            stat_row(
                ui,
                p,
                lang.pick("TAM EKRAN PARLAKLIK", "FULL-FRAME LUMINANCE"),
                &format!("{ff_l:.0} nit"),
                None,
            );
            hairline_divider(ui, p.border);
        }
        if let Some(min_l) = hdr.min_luminance_nits {
            stat_row(
                ui,
                p,
                lang.pick("MİN SİYAH PARLAKLIĞI", "MIN BLACK LUMINANCE"),
                &format!("{min_l:.4} nit"),
                None,
            );
            hairline_divider(ui, p.border);
        }

        if let Some(c) = &hdr.chromaticity {
            stat_row(
                ui,
                p,
                lang.pick("CIE 1931 KIRMIZI (R)", "CIE 1931 RED (R)"),
                &format!("x = {:.4}  //  y = {:.4}", c.rx, c.ry),
                None,
            );
            hairline_divider(ui, p.border);
            stat_row(
                ui,
                p,
                lang.pick("CIE 1931 YEŞİL (G)", "CIE 1931 GREEN (G)"),
                &format!("x = {:.4}  //  y = {:.4}", c.gx, c.gy),
                None,
            );
            hairline_divider(ui, p.border);
            stat_row(
                ui,
                p,
                lang.pick("CIE 1931 MAVİ (B)", "CIE 1931 BLUE (B)"),
                &format!("x = {:.4}  //  y = {:.4}", c.bx, c.by),
                None,
            );
            hairline_divider(ui, p.border);
            stat_row(
                ui,
                p,
                lang.pick("BEYAZ NOKTA (W)", "WHITE POINT (W)"),
                &format!("x = {:.4}  //  y = {:.4}", c.wx, c.wy),
                None,
            );
            hairline_divider(ui, p.border);
        }

        self.render_whisper_footer(ui, p, &snap.hdcp.timestamp);
    }

    fn render_hdcp_tab(&self, ui: &mut Ui, p: NothingPalette) {
        let lang = self.lang;
        let Some(snap) = &self.snapshot else {
            ui.add_space(24.0);
            ui.label(
                RichText::new(lang.pick(
                    "[TARANIYOR...] HDCP OTURUMU BEKLENİYOR",
                    "[SCANNING...] WAITING FOR HDCP SESSION",
                ))
                .font(font_mono(11.0))
                .color(p.text_secondary),
            );
            return;
        };

        let report = &snap.hdcp;
        let total = report.versions.len().max(1);
        let ok_count = report
            .versions
            .iter()
            .filter(|v| matches!(v.status, VersionStatus::Verified | VersionStatus::Compatible))
            .count();

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("HDCP 1.4 - 2.3")
                    .font(font_doto(30.0))
                    .color(p.text_display),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} / {} {}",
                        ok_count,
                        total,
                        lang.pick("UYUMLU", "COMPATIBLE")
                    ))
                    .font(font_mono_bold(11.0))
                    .color(Self::hero_signal_color(p, report)),
                );
            });
        });
        ui.label(
            RichText::new(tr_or_en(lang, &report.practical_tier_summary))
                .font(font_mono_bold(10.0))
                .color(Self::hero_signal_color(p, report)),
        );
        ui.add_space(8.0);
        let segments = 20usize;
        let filled = ((ok_count as f32 / total as f32) * segments as f32).round() as usize;
        segmented_progress_bar(
            ui,
            p,
            segments,
            filled,
            Self::hero_signal_color(p, report),
            10.0,
        );
        ui.add_space(16.0);

        if let Some(err) = &report.error {
            Frame::new()
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0_f32, p.accent))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("[{}] {}", lang.pick("HATA", "ERROR"), err))
                            .font(font_mono(11.0))
                            .color(p.accent),
                    );
                });
            ui.add_space(12.0);
        }

        ui.label(
            RichText::new(lang.pick(
                "01 // HDCP SÜRÜMLERİ VE AÇTIĞI ÇÖZÜNÜRLÜK / HDR SEVİYELERİ",
                "01 // HDCP VERSIONS & UNLOCKED RESOLUTION / HDR TIERS",
            ))
            .font(font_mono(10.5))
            .color(p.text_secondary),
        );
        ui.add_space(6.0);
        hairline_divider(ui, p.border_visible);
        for entry in &report.versions {
            ui.add_space(9.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&entry.version)
                        .font(font_mono_bold(13.0))
                        .color(p.text_display),
                );
                ui.add_space(6.0);
                technical_badge(ui, p, &entry.hdcp_type);
                ui.add_space(4.0);
                technical_badge(ui, p, &tr_or_en(lang, &entry.max_res_tier));

                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(tr_or_en(lang, &entry.status_label))
                            .font(font_mono_bold(11.0))
                            .color(Self::status_color(p, entry.status)),
                    );
                });
            });
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new(tr_or_en(lang, &entry.unlocks))
                        .font(font_grotesk(12.5))
                        .color(p.text_primary),
                )
                .wrap(),
            );
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(
                    RichText::new(tr_or_en(lang, &entry.detail))
                        .font(font_grotesk(11.5))
                        .color(p.text_disabled),
                )
                .wrap(),
            );
            ui.add_space(9.0);
            hairline_divider(ui, p.border);
        }

        ui.add_space(18.0);
        ui.label(
            RichText::new(lang.pick(
                "02 // GERÇEK HAYAT KARŞILIKLARI (1080P · 4K · HDR · PLATFORM & KONSOL)",
                "02 // REAL-WORLD STREAMING & PLATFORM UNLOCKS (1080P · 4K · HDR)",
            ))
            .font(font_mono(10.5))
            .color(p.text_secondary),
        );
        ui.add_space(6.0);
        hairline_divider(ui, p.border_visible);

        for item in &report.content_unlocks {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr_or_en(lang, &item.category))
                        .font(font_mono_bold(11.0))
                        .color(p.text_display),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(tr_or_en(lang, &item.status_label))
                            .font(font_mono_bold(10.5))
                            .color(Self::status_color(p, item.status)),
                    );
                });
            });
            ui.add_space(3.0);
            ui.add(
                egui::Label::new(
                    RichText::new(tr_or_en(lang, &item.explanation))
                        .font(font_grotesk(12.0))
                        .color(p.text_secondary),
                )
                .wrap(),
            );
            ui.add_space(8.0);
            hairline_divider(ui, p.border);
        }

        ui.add_space(18.0);
        ui.label(
            RichText::new(lang.pick(
                "03 // CANLI OTURUM TELEMETRİSİ",
                "03 // LIVE SESSION TELEMETRY",
            ))
            .font(font_mono(10.5))
            .color(p.text_secondary),
        );
        ui.add_space(6.0);
        hairline_divider(ui, p.border_visible);

        stat_row(
            ui,
            p,
            lang.pick("BAŞLANGIÇ KORUMASI", "INITIAL PROTECTION"),
            &tr_or_en(lang, &report.initial_protection),
            None,
        );
        hairline_divider(ui, p.border);
        stat_row(
            ui,
            p,
            "WINRT TYPE 0 (1.X)",
            &tr_or_en(lang, &report.hdcp_1x_result),
            Some(if report.hdcp_1x_passed {
                p.success
            } else {
                p.accent
            }),
        );
        hairline_divider(ui, p.border);
        stat_row(
            ui,
            p,
            "WINRT TYPE 1 (2.2+)",
            &tr_or_en(lang, &report.hdcp_22_plus_result),
            Some(if report.hdcp_22_plus_passed {
                p.success
            } else {
                p.accent
            }),
        );
        hairline_divider(ui, p.border);

        if let Some(driver_detail) = &report.driver_hdcp_detail {
            stat_row(
                ui,
                p,
                lang.pick("SÜRÜCÜ / GPU PROBU", "DRIVER / GPU PROBE"),
                &tr_or_en(lang, driver_detail),
                Some(p.text_secondary),
            );
            hairline_divider(ui, p.border);
        }

        self.render_whisper_footer(ui, p, &report.timestamp);
    }

    fn render_edid_tab(&mut self, ui: &mut Ui, p: NothingPalette) {
        let lang = self.lang;
        let Some(snap) = self.snapshot.clone() else {
            ui.add_space(24.0);
            ui.label(
                RichText::new(lang.pick(
                    "[TARANIYOR...] EDID VERİLERİ OKUNUYOR",
                    "[SCANNING...] READING EDID DESCRIPTORS",
                ))
                .font(font_mono(11.0))
                .color(p.text_secondary),
            );
            return;
        };

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(lang.pick("EDID & MODLAR", "EDID & MODES"))
                    .font(font_doto(28.0))
                    .color(p.text_display),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        snap.monitors.len(),
                        lang.pick("AKTİF EKRAN", "ACTIVE DISPLAY(S)")
                    ))
                    .font(font_mono(10.5))
                    .color(p.text_disabled),
                );
            });
        });

        ui.add_space(10.0);

        if snap.monitors.is_empty() {
            ui.label(
                RichText::new(lang.pick(
                    "AKTİF MONİTÖR TESPİT EDİLEMEDİ",
                    "NO ACTIVE MONITOR DETECTED",
                ))
                .font(font_mono(11.5))
                .color(p.text_secondary),
            );
            return;
        }

        self.render_monitor_selector_if_multi(ui, p, &snap.monitors);
        if snap.monitors.len() > 1 {
            ui.add_space(10.0);
        }

        let mon = &snap.monitors[self.selected_monitor.min(snap.monitors.len() - 1)];

        hairline_divider(ui, p.border_visible);
        stat_row(
            ui,
            p,
            lang.pick("MONİTÖR ADI", "MONITOR NAME"),
            &mon.friendly_name,
            Some(p.text_display),
        );
        hairline_divider(ui, p.border);

        let active_mode = format!(
            "{} × {} @ {} Hz ({}-bit) // {}",
            mon.width, mon.height, mon.refresh_hz, mon.bits_per_pixel, mon.aspect_ratio
        );
        stat_row(
            ui,
            p,
            lang.pick("AKTİF MOD", "ACTIVE MODE"),
            &active_mode,
            None,
        );
        hairline_divider(ui, p.border);

        if let (Some(ppi), Some(pitch)) = (mon.ppi, mon.pixel_pitch_mm) {
            stat_row(
                ui,
                p,
                lang.pick("PİKSEL YOĞUNLUĞU", "PIXEL DENSITY"),
                &format!("{ppi:.1} PPI // {pitch:.3} mm"),
                None,
            );
            hairline_divider(ui, p.border);
        }

        stat_row(
            ui,
            p,
            lang.pick("ÖLÇEK / YÖN", "SCALING / ORIENTATION"),
            &format!(
                "%{} ({} DPI) // {}",
                mon.scale_percent,
                mon.dpi_x,
                tr_or_en(lang, &mon.orientation)
            ),
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("BAĞLANTI TİPİ", "CONNECTOR"),
            &tr_or_en(lang, &mon.connector),
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("EKRAN KARTI (GPU)", "GRAPHICS ADAPTER"),
            &mon.adapter_name,
            None,
        );
        hairline_divider(ui, p.border);

        stat_row(
            ui,
            p,
            lang.pick("GDI AYGITI", "GDI DEVICE"),
            &mon.gdi_name,
            None,
        );
        hairline_divider(ui, p.border);

        if let Some(edid) = &mon.edid {
            Self::render_edid_rows(ui, p, edid, lang);
        }

        stat_row(
            ui,
            p,
            lang.pick("AYGIT ÖRNEK KİMLİĞİ", "DEVICE INSTANCE ID"),
            if mon.instance_id.is_empty() {
                "—"
            } else {
                &mon.instance_id
            },
            Some(p.text_secondary),
        );
        hairline_divider(ui, p.border);

        if !mon.supported_modes.is_empty() {
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} ({})",
                        lang.pick(
                            "DESTEKLENEN ÇÖZÜNÜRLÜK & HZ",
                            "SUPPORTED RESOLUTIONS & REFRESH RATES"
                        ),
                        mon.supported_modes.len()
                    ))
                    .font(font_mono(10.5))
                    .color(p.text_secondary),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let lbl = if self.show_all_modes {
                        lang.pick("DARALT", "COLLAPSE")
                    } else {
                        lang.pick("TÜMÜNÜ GÖSTER", "SHOW ALL")
                    };
                    if ghost_action(ui, p, lbl).clicked() {
                        self.show_all_modes = !self.show_all_modes;
                    }
                });
            });
            ui.add_space(6.0);
            hairline_divider(ui, p.border_visible);

            let limit = if self.show_all_modes {
                mon.supported_modes.len()
            } else {
                6.min(mon.supported_modes.len())
            };
            for m in mon.supported_modes.iter().take(limit) {
                let is_active = m.width == mon.width && m.height == mon.height;
                let res_lbl = format!("{} × {}", m.width, m.height);
                let hz_list = m
                    .refresh_rates
                    .iter()
                    .map(|h| format!("{h} Hz"))
                    .collect::<Vec<_>>()
                    .join(" · ");
                stat_row(
                    ui,
                    p,
                    &res_lbl,
                    &hz_list,
                    Some(if is_active {
                        p.success
                    } else {
                        p.text_primary
                    }),
                );
                hairline_divider(ui, p.border);
            }
        }

        if let Some(edid) = &mon.edid {
            if !edid.raw_bytes.is_empty() {
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} ({} BYTE)",
                            lang.pick("HAM EDID HEX DÖKÜMÜ", "RAW EDID HEX DUMP"),
                            edid.raw_bytes.len()
                        ))
                        .font(font_mono(10.5))
                        .color(p.text_secondary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let lbl = if self.show_raw_hex {
                            lang.pick("GİZLE", "HIDE")
                        } else {
                            lang.pick("GÖSTER", "SHOW")
                        };
                        if ghost_action(ui, p, lbl).clicked() {
                            self.show_raw_hex = !self.show_raw_hex;
                        }
                    });
                });

                if self.show_raw_hex {
                    ui.add_space(8.0);
                    code_well(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let dump = format_hex_dump(&edid.raw_bytes);
                        ui.add(
                            egui::Label::new(
                                RichText::new(dump)
                                    .font(font_mono(10.0))
                                    .color(p.text_primary),
                            )
                            .selectable(true),
                        );
                    });
                }
            }
        }

        self.render_whisper_footer(ui, p, &snap.hdcp.timestamp);
    }

    /// Settings & Developer / About Page (replaces old Test/Control tab).
    fn render_settings_tab(&mut self, ui: &mut Ui, ctx: &egui::Context, p: NothingPalette) {
        let lang = self.lang;
        let ts = self
            .snapshot
            .as_ref()
            .map(|s| s.hdcp.timestamp.clone())
            .unwrap_or_else(|| "—".to_owned());

        ui.add_space(14.0);
        ui.label(
            RichText::new(lang.pick("AYAR & HAKKINDA", "SETTINGS & ABOUT"))
                .font(font_doto(28.0))
                .color(p.text_display),
        );
        ui.label(
            RichText::new(lang.pick(
                "DİL, TEMA, GÜVENLİK MİMARİSİ VE GELİŞTİRİCİ BİLGİLERİ",
                "LANGUAGE, THEME, SECURITY ARCHITECTURE & DEVELOPER PROFILE",
            ))
            .font(font_mono(10.0))
            .color(p.text_secondary),
        );
        ui.add_space(18.0);

        // 01 // Interface & Language Settings
        ui.label(
            RichText::new(lang.pick(
                "01 // ARAYÜZ & DİL AYARLARI",
                "01 // INTERFACE & LANGUAGE SETTINGS",
            ))
            .font(font_mono(10.5))
            .color(p.text_secondary),
        );
        ui.add_space(8.0);

        surface_card(p, Margin::symmetric(16, 14)).show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.label(
                RichText::new(lang.pick("UYGULAMA DİLİ / LANGUAGE", "APPLICATION LANGUAGE"))
                    .font(font_mono(10.0))
                    .color(p.text_secondary),
            );
            ui.add_space(6.0);
            let lang_labels = vec!["TÜRKÇE (TR)".to_owned(), "ENGLISH (EN)".to_owned()];
            let mut lang_idx = if self.lang.is_en() { 1 } else { 0 };
            segmented_control(ui, p, &lang_labels, &mut lang_idx);
            self.lang = if lang_idx == 1 { Lang::En } else { Lang::Tr };

            ui.add_space(14.0);
            hairline_divider(ui, p.border);
            ui.add_space(12.0);

            ui.label(
                RichText::new(self.lang.pick("GÖRÜNÜM TEMASI", "APPEARANCE THEME"))
                    .font(font_mono(10.0))
                    .color(p.text_secondary),
            );
            ui.add_space(6.0);
            let theme_labels = vec![
                self.lang
                    .pick("KARANLIK (OLED #000000)", "DARK (OLED #000000)")
                    .to_owned(),
                self.lang
                    .pick("AYDINLIK (KILAVUZ #F5F5F5)", "LIGHT (MANUAL #F5F5F5)")
                    .to_owned(),
            ];
            let mut theme_idx = if self.theme_mode.is_dark() { 0 } else { 1 };
            segmented_control(ui, p, &theme_labels, &mut theme_idx);
            self.theme_mode = if theme_idx == 0 {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };

            ui.add_space(14.0);
            hairline_divider(ui, p.border);
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(
                        self.lang
                            .pick("TANILAMA RAPORU PANOYA AKTARIMI", "DIAGNOSTIC REPORT EXPORT"),
                    )
                    .font(font_mono(10.0))
                    .color(p.text_secondary),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let can_copy = self.snapshot.is_some() && !self.scanning;
                    if pill_button_secondary(
                        ui,
                        p,
                        self.lang.pick("TAM RAPORU KOPYALA", "COPY FULL REPORT"),
                        can_copy,
                    )
                    .clicked()
                    {
                        self.copy_report(ctx, p);
                    }
                });
            });
        });

        ui.add_space(20.0);

        // 02 // Developer & Open Source Identity
        let lang = self.lang;
        ui.label(
            RichText::new(lang.pick(
                "02 // GELİŞTİRİCİ & AÇIK KAYNAK BİLGİLERİ",
                "02 // DEVELOPER & OPEN SOURCE CREDITS",
            ))
            .font(font_mono(10.5))
            .color(p.text_secondary),
        );
        ui.add_space(8.0);

        surface_card(p, Margin::symmetric(16, 14)).show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("TAROXZEN")
                            .font(font_doto(24.0))
                            .color(p.text_display),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(lang.pick(
                            "PROJE SAHİBİ & GELİŞTİRİCİ // T-MONİTÖR BİLGİ v1.0.0",
                            "CREATOR & MAINTAINER // T-MONITOR INFO v1.0.0",
                        ))
                        .font(font_mono(9.5))
                        .color(p.text_secondary),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if pill_button_primary(
                        ui,
                        p,
                        lang.pick("GELİŞTİRİCİ GITHUB", "DEVELOPER GITHUB"),
                        true,
                    )
                    .clicked()
                    {
                        open_external_url(AUTHOR_GITHUB_URL);
                    }
                });
            });

            ui.add_space(12.0);
            hairline_divider(ui, p.border_visible);

            stat_row(
                ui,
                p,
                lang.pick("GELİŞTİRİCİ SAYFASI", "DEVELOPER PROFILE"),
                "https://github.com/taroxzen",
                Some(p.text_display),
            );
            hairline_divider(ui, p.border);

            stat_row(
                ui,
                p,
                lang.pick("KAYNAK KOD DEPOSU", "SOURCE REPOSITORY"),
                "https://github.com/taroxzen/T-Monitor-Bilgi",
                None,
            );
            hairline_divider(ui, p.border);

            stat_row(
                ui,
                p,
                lang.pick("LİSANS STANDARDI", "OPEN SOURCE LICENSE"),
                "GNU General Public License v3.0 (GPL-3.0-or-later)",
                Some(p.success),
            );
            hairline_divider(ui, p.border);

            stat_row(
                ui,
                p,
                lang.pick("GÜVENLİK & GİZLİLİK", "SECURITY & PRIVACY"),
                lang.pick(
                    "Salt Okunur (Read-Only) Donanım Sorgusu · Sıfır Telemetri · %100 Çevrimdışı",
                    "Read-Only Hardware Telemetry · Zero Network Calls · 100% Offline",
                ),
                None,
            );
            hairline_divider(ui, p.border);

            stat_row(
                ui,
                p,
                lang.pick("GPU UYUMLULUĞU", "GPU COMPATIBILITY"),
                "NVIDIA (NVAPI/DXGI) · AMD Radeon (WDDM/DXGI) · Intel Arc/UHD (WDDM/DXGI)",
                None,
            );
            hairline_divider(ui, p.border);

            stat_row(
                ui,
                p,
                lang.pick("YAPAY ZEKA KATKISI", "AI ASSISTANCE"),
                lang.pick(
                    "Google Gemini AI yardımıyla geliştirilmiştir",
                    "Developed with assistance from Google Gemini AI",
                ),
                Some(p.text_secondary),
            );

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if pill_button_secondary(
                    ui,
                    p,
                    lang.pick("GITHUB PROFİLİNİ AÇ", "OPEN GITHUB PROFILE"),
                    true,
                )
                .clicked()
                {
                    open_external_url(AUTHOR_GITHUB_URL);
                }
                ui.add_space(8.0);
                if pill_button_secondary(
                    ui,
                    p,
                    lang.pick("PROJE DEPOSUNU AÇ", "OPEN REPOSITORY"),
                    true,
                )
                .clicked()
                {
                    open_external_url(REPO_GITHUB_URL);
                }
            });
        });

        self.render_whisper_footer(ui, p, &ts);
    }

    fn render_edid_rows(ui: &mut Ui, p: NothingPalette, edid: &EdidInfo, lang: Lang) {
        stat_row(
            ui,
            p,
            lang.pick("ÜRETİCİ (PNP ID)", "MANUFACTURER (PNP)"),
            &edid.manufacturer_id,
            Some(p.text_display),
        );
        hairline_divider(ui, p.border);

        let prod = format!("{} (DEC: {})", edid.product_code_hex, edid.product_code_dec);
        stat_row(
            ui,
            p,
            lang.pick("ÜRÜN KODU", "PRODUCT CODE"),
            &prod,
            None,
        );
        hairline_divider(ui, p.border);

        if let Some(name) = &edid.monitor_name {
            stat_row(
                ui,
                p,
                lang.pick("EDID MODEL ADI (0xFC)", "EDID MODEL NAME (0xFC)"),
                name,
                None,
            );
            hairline_divider(ui, p.border);
        }

        let serial = match &edid.serial_string {
            Some(s) if !s.is_empty() => format!("{} (ID: {})", s, edid.serial_number_u32),
            _ => format!("{}", edid.serial_number_u32),
        };
        stat_row(
            ui,
            p,
            lang.pick("SERİ NUMARASI", "SERIAL NUMBER"),
            &serial,
            None,
        );
        hairline_divider(ui, p.border);

        let mfg = if edid.manufacture_week > 0 {
            format!(
                "{} // {} {}",
                edid.manufacture_year,
                lang.pick("HAFTA", "WEEK"),
                edid.manufacture_week
            )
        } else {
            format!("{}", edid.manufacture_year)
        };
        stat_row(
            ui,
            p,
            lang.pick("ÜRETİM TARİHİ", "MANUFACTURE DATE"),
            &mfg,
            None,
        );
        hairline_divider(ui, p.border);

        let edid_rev = format!(
            "EDID {} // +{} {} // CHECKSUM {}",
            edid.edid_version,
            edid.extension_blocks,
            lang.pick("UZANTI", "EXT"),
            if edid.checksum_valid {
                "OK"
            } else {
                lang.pick("HATA", "ERR")
            }
        );
        stat_row(
            ui,
            p,
            lang.pick("EDID REVİZYONU", "EDID REVISION"),
            &edid_rev,
            Some(if edid.checksum_valid {
                p.success
            } else {
                p.accent
            }),
        );
        hairline_divider(ui, p.border);

        let input_depth = format!("{} // {}", edid.video_input_type, edid.color_bit_depth);
        stat_row(
            ui,
            p,
            lang.pick("VİDEO GİRİŞİ / BİT", "VIDEO INPUT / DEPTH"),
            &input_depth,
            None,
        );
        hairline_divider(ui, p.border);

        let phys = if edid.physical_width_cm > 0 && edid.physical_height_cm > 0 {
            format!(
                "{} × {} cm ({:.1}\")",
                edid.physical_width_cm, edid.physical_height_cm, edid.diagonal_inches
            )
        } else {
            "—".to_owned()
        };
        stat_row(
            ui,
            p,
            lang.pick("FİZİKSEL BOYUT", "PHYSICAL SIZE"),
            &phys,
            None,
        );
        hairline_divider(ui, p.border);

        let gamma_str = edid
            .gamma
            .map(|g| format!("{:.2}", g))
            .unwrap_or_else(|| "—".to_owned());
        stat_row(ui, p, "GAMMA", &gamma_str, None);
        hairline_divider(ui, p.border);

        if let Some(timing) = &edid.preferred_timing {
            stat_row(
                ui,
                p,
                lang.pick("NATİVE ZAMANLAMA", "PREFERRED TIMING"),
                timing,
                None,
            );
            hairline_divider(ui, p.border);
        }

        if let Some(limits) = &edid.range_limits {
            stat_row(
                ui,
                p,
                lang.pick("ARALIK LİMİTLERİ", "RANGE LIMITS"),
                limits,
                None,
            );
            hairline_divider(ui, p.border);
        }

        if let Some(cta) = &edid.cta_audio_video_summary {
            stat_row(
                ui,
                p,
                lang.pick("CTA-861 ÖZETİ", "CTA-861 SUMMARY"),
                &tr_or_en(lang, cta),
                None,
            );
            hairline_divider(ui, p.border);
        }
    }

    fn render_whisper_footer(&self, ui: &mut Ui, p: NothingPalette, timestamp: &str) {
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            let gsync_lbl = tr_or_en(self.lang, crate::gsync::status_label());
            ui.label(
                RichText::new(format!(
                    "{} {} // {}",
                    self.lang.pick("TARAMA:", "SCAN:"),
                    timestamp.to_uppercase(),
                    gsync_lbl
                ))
                .font(font_mono(9.0))
                .color(p.text_disabled),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(self.lang.pick(
                        "GOOGLE GEMINI AI YARDIMIYLA YAPILDI",
                        "BUILT WITH GOOGLE GEMINI AI ASSISTANCE",
                    ))
                    .font(font_mono(9.0))
                    .color(p.text_disabled),
                );
            });
        });
        ui.add_space(12.0);
    }
}

fn open_external_url(url: &str) {
    use windows::core::w;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = ShellExecuteW(
            None,
            w!("open"),
            windows::core::PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

fn format_hex_dump(bytes: &[u8]) -> String {
    let mut out = String::new();
    for (chunk_idx, chunk) in bytes.chunks(16).enumerate() {
        let offset = chunk_idx * 16;
        out.push_str(&format!("{:04X}  ", offset));
        for (i, b) in chunk.iter().enumerate() {
            out.push_str(&format!("{:02X} ", b));
            if i == 7 {
                out.push(' ');
            }
        }
        if chunk.len() < 16 {
            for i in chunk.len()..16 {
                out.push_str("   ");
                if i == 7 {
                    out.push(' ');
                }
            }
        }
        out.push(' ');
        for &b in chunk {
            let c = if (0x20..=0x7E).contains(&b) {
                b as char
            } else {
                '.'
            };
            out.push(c);
        }
        if (chunk_idx + 1) * 16 < bytes.len() {
            out.push('\n');
        }
    }
    out
}

impl eframe::App for HdcpApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.applied_theme != Some(self.theme_mode) {
            theme::apply_theme(ctx, self.theme_mode);
            self.applied_theme = Some(self.theme_mode);
        }
        let p = NothingPalette::for_mode(self.theme_mode);

        self.poll_background();

        if self.scanning {
            ctx.request_repaint_after(Duration::from_millis(60));
        } else if let Some((_, _, until)) = &self.status_flash {
            let now = Instant::now();
            if now < *until {
                ctx.request_repaint_after(until.saturating_duration_since(now));
            } else {
                self.status_flash = None;
            }
        }

        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let outer_rect = ctx.screen_rect();
        Self::handle_borderless_resize(ctx, outer_rect, is_maximized);

        let shell_radius = if is_maximized {
            CornerRadius::ZERO
        } else {
            CornerRadius::same(16)
        };
        let shell_stroke = if is_maximized {
            Stroke::NONE
        } else {
            Stroke::new(1.0_f32, p.border_visible)
        };

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.bg)
                    .corner_radius(shell_radius)
                    .stroke(shell_stroke)
                    .inner_margin(Margin::ZERO)
                    .shadow(Shadow::NONE),
            )
            .show(ctx, |ui| {
                self.render_custom_titlebar(ui, ctx, p, is_maximized);

                Frame::new()
                    .inner_margin(Margin::symmetric(22, 0))
                    .show(ui, |ui| {
                        self.render_nav_and_controls(ui, ctx, p);

                        let mut scroll = ScrollArea::vertical()
                            .id_salt(("nothing_scroll", self.active_tab as u8))
                            .auto_shrink([false, false]);
                        if self.reset_scroll_frames > 0 {
                            scroll = scroll.vertical_scroll_offset(0.0);
                            self.reset_scroll_frames -= 1;
                        }

                        scroll.show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            match self.active_tab {
                                ActiveTab::Overview => self.render_overview_tab(ui, p),
                                ActiveTab::Panel => self.render_panel_tab(ui, p),
                                ActiveTab::Hdcp => self.render_hdcp_tab(ui, p),
                                ActiveTab::Bitrate => self.render_bitrate_tab(ui, p),
                                ActiveTab::Hdr => self.render_hdr_tab(ui, p),
                                ActiveTab::Edid => self.render_edid_tab(ui, p),
                                ActiveTab::Settings => self.render_settings_tab(ui, ctx, p),
                            }
                        });
                    });
            });
    }
}
