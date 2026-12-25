use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Margin, Pos2, Rect, Response, Sense, Shadow, Stroke, StrokeKind, Ui, Vec2, Visuals,
};

pub const FONT_DOTO: &str = "doto";
pub const FONT_GROTESK_MED: &str = "space_grotesk_med";
pub const FONT_MONO_BOLD: &str = "space_mono_bold";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn is_dark(self) -> bool {
        matches!(self, ThemeMode::Dark)
    }

    pub fn toggle(&mut self) {
        *self = match self {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        };
    }
}

/// Exact Nothing Design System color tokens (`references/tokens.md`).
#[derive(Debug, Clone, Copy)]
pub struct NothingPalette {
    pub bg: Color32,             // --black (#000000 dark / #F5F5F5 light)
    pub surface: Color32,        // --surface (#111111 dark / #FFFFFF light)
    pub surface_raised: Color32, // --surface-raised (#1A1A1A dark / #F0F0F0 light)
    pub border: Color32,         // --border (#222222 dark / #E8E8E8 light)
    pub border_visible: Color32, // --border-visible (#333333 dark / #CCCCCC light)
    pub segment_empty: Color32,  // --border dark / #E0E0E0 light
    pub text_disabled: Color32,  // --text-disabled (#666666 dark / #999999 light)
    pub text_secondary: Color32, // --text-secondary (#999999 dark / #666666 light)
    pub text_primary: Color32,   // --text-primary (#E8E8E8 dark / #1A1A1A light)
    pub text_display: Color32,   // --text-display (#FFFFFF dark / #000000 light)
    pub accent: Color32,         // --accent (#D71921)
    pub accent_subtle: Color32,  // rgba(215, 25, 33, 0.15)
    pub success: Color32,        // --success (#4A9E5C)
    pub warning: Color32,        // --warning (#D4A843)
}

impl NothingPalette {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                bg: Color32::from_rgb(0x00, 0x00, 0x00),
                surface: Color32::from_rgb(0x11, 0x11, 0x11),
                surface_raised: Color32::from_rgb(0x1A, 0x1A, 0x1A),
                border: Color32::from_rgb(0x22, 0x22, 0x22),
                border_visible: Color32::from_rgb(0x33, 0x33, 0x33),
                segment_empty: Color32::from_rgb(0x22, 0x22, 0x22),
                text_disabled: Color32::from_rgb(0x66, 0x66, 0x66),
                text_secondary: Color32::from_rgb(0x99, 0x99, 0x99),
                text_primary: Color32::from_rgb(0xE8, 0xE8, 0xE8),
                text_display: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                accent: Color32::from_rgb(0xD7, 0x19, 0x21),
                accent_subtle: Color32::from_rgba_unmultiplied(0xD7, 0x19, 0x21, 38),
                success: Color32::from_rgb(0x4A, 0x9E, 0x5C),
                warning: Color32::from_rgb(0xD4, 0xA8, 0x43),
            },
            ThemeMode::Light => Self {
                bg: Color32::from_rgb(0xF5, 0xF5, 0xF5),
                surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
                surface_raised: Color32::from_rgb(0xF0, 0xF0, 0xF0),
                border: Color32::from_rgb(0xE8, 0xE8, 0xE8),
                border_visible: Color32::from_rgb(0xCC, 0xCC, 0xCC),
                segment_empty: Color32::from_rgb(0xE0, 0xE0, 0xE0),
                text_disabled: Color32::from_rgb(0x99, 0x99, 0x99),
                text_secondary: Color32::from_rgb(0x66, 0x66, 0x66),
                text_primary: Color32::from_rgb(0x1A, 0x1A, 0x1A),
                text_display: Color32::from_rgb(0x00, 0x00, 0x00),
                accent: Color32::from_rgb(0xD7, 0x19, 0x21),
                accent_subtle: Color32::from_rgba_unmultiplied(0xD7, 0x19, 0x21, 32),
                success: Color32::from_rgb(0x4A, 0x9E, 0x5C),
                warning: Color32::from_rgb(0xD4, 0xA8, 0x43),
            },
        }
    }
}

pub fn font_doto(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FONT_DOTO.into()))
}

pub fn font_grotesk(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

#[allow(dead_code)]
pub fn font_grotesk_med(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FONT_GROTESK_MED.into()))
}

pub fn font_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn font_mono_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FONT_MONO_BOLD.into()))
}

/// Embeds official Google Fonts TTF binaries (`Doto`, `Space Grotesk`, `Space Mono`)
/// with full Latin-Ext / Turkish glyph coverage (`ğüşıöçĞÜŞİÖÇ`) for 100% offline rendering.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "doto_bold".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Doto-Bold.ttf"
        ))),
    );
    fonts.font_data.insert(
        "space_grotesk_regular".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/SpaceGrotesk-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "space_grotesk_medium".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/SpaceGrotesk-Medium.ttf"
        ))),
    );
    fonts.font_data.insert(
        "space_mono_regular".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/SpaceMono-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "space_mono_bold".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/SpaceMono-Bold.ttf"
        ))),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .splice(
            0..0,
            [
                "space_grotesk_regular".to_owned(),
                "space_mono_regular".to_owned(),
            ],
        );

    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .splice(
            0..0,
            [
                "space_mono_regular".to_owned(),
                "space_grotesk_regular".to_owned(),
            ],
        );

    fonts.families.insert(
        FontFamily::Name(FONT_DOTO.into()),
        vec![
            "doto_bold".to_owned(),
            "space_mono_bold".to_owned(),
            "space_grotesk_medium".to_owned(),
        ],
    );

    fonts.families.insert(
        FontFamily::Name(FONT_GROTESK_MED.into()),
        vec![
            "space_grotesk_medium".to_owned(),
            "space_grotesk_regular".to_owned(),
            "space_mono_regular".to_owned(),
        ],
    );

    fonts.families.insert(
        FontFamily::Name(FONT_MONO_BOLD.into()),
        vec![
            "space_mono_bold".to_owned(),
            "space_mono_regular".to_owned(),
            "space_grotesk_medium".to_owned(),
        ],
    );

    ctx.set_fonts(fonts);
}

/// Configures egui visuals to strict Nothing Design System standards:
/// flat surfaces, zero shadows, floating 3px hairline scrollbar, hairline borders.
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) -> NothingPalette {
    let p = NothingPalette::for_mode(mode);

    let mut visuals = if mode.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.bg;
    visuals.faint_bg_color = p.surface;
    visuals.override_text_color = Some(p.text_primary);
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_visible);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.selection.bg_fill = if mode.is_dark() {
        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 42)
    } else {
        Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 32)
    };
    visuals.selection.stroke = Stroke::new(1.0_f32, p.text_display);

    // Flat widget + floating scrollbar colors (no clunky track)
    visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(2);

    visuals.widgets.inactive.bg_fill = p.border_visible;
    visuals.widgets.inactive.weak_bg_fill = p.border_visible;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(2);

    visuals.widgets.hovered.bg_fill = p.text_secondary;
    visuals.widgets.hovered.weak_bg_fill = p.text_secondary;
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_display);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(2);

    visuals.widgets.active.bg_fill = p.text_display;
    visuals.widgets.active.weak_bg_fill = p.text_display;
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.bg);
    visuals.widgets.active.corner_radius = CornerRadius::same(2);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 3.0;
    style.spacing.scroll.floating_width = 3.0;
    style.spacing.scroll.floating_allocated_width = 10.0;
    style.spacing.scroll.bar_inner_margin = 4.0;
    style.spacing.scroll.bar_outer_margin = 4.0;
    style.spacing.scroll.handle_min_length = 28.0;
    ctx.set_style(style);

    p
}

/// Nothing 3x3 dot-matrix emblem drawn with exact geometric precision.
pub fn draw_nothing_emblem(ui: &mut Ui, p: NothingPalette, accent_active: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
    let painter = ui.painter();
    let step = 4.5;
    let start = Pos2::new(rect.left() + 2.5, rect.top() + 2.5);
    for r in 0..3 {
        for c in 0..3 {
            let pos = Pos2::new(start.x + c as f32 * step, start.y + r as f32 * step);
            let col = if r == 0 && c == 2 && accent_active {
                p.accent
            } else if (r + c) % 2 == 0 {
                p.text_display
            } else {
                p.text_disabled
            };
            painter.circle_filled(pos, 1.15, col);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowControlKind {
    Minimize,
    Maximize { is_maximized: bool },
    Close,
}

/// Custom Nothing monoline window control button (1.5px stroke, flat, accent red on close hover).
pub fn window_control_button(
    ui: &mut Ui,
    p: NothingPalette,
    kind: WindowControlKind,
) -> Response {
    let desired = Vec2::new(30.0, 26.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let is_close = matches!(kind, WindowControlKind::Close);

    let (bg, border, fg) = if is_close {
        if pressed {
            (p.accent, p.accent, Color32::WHITE)
        } else if hovered {
            (p.accent_subtle, p.accent, p.accent)
        } else {
            (Color32::TRANSPARENT, p.border_visible, p.text_secondary)
        }
    } else if pressed {
        (p.text_display, p.text_display, p.bg)
    } else if hovered {
        (p.surface_raised, p.text_display, p.text_display)
    } else {
        (Color32::TRANSPARENT, p.border, p.text_secondary)
    };

    let radius = CornerRadius::same(6);
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, radius, bg);
    }
    ui.painter()
        .rect_stroke(rect, radius, Stroke::new(1.0_f32, border), StrokeKind::Inside);

    let c = rect.center();
    let stroke = Stroke::new(1.4_f32, fg);
    match kind {
        WindowControlKind::Minimize => {
            ui.painter().line_segment(
                [Pos2::new(c.x - 4.5, c.y + 1.5), Pos2::new(c.x + 4.5, c.y + 1.5)],
                stroke,
            );
        }
        WindowControlKind::Maximize { is_maximized } => {
            if is_maximized {
                let front = Rect::from_center_size(Pos2::new(c.x - 1.2, c.y + 1.2), Vec2::splat(7.0));
                let back = Rect::from_center_size(Pos2::new(c.x + 1.4, c.y - 1.4), Vec2::splat(7.0));
                ui.painter().line_segment([back.left_top(), back.right_top()], stroke);
                ui.painter().line_segment([back.right_top(), back.right_bottom()], stroke);
                ui.painter().rect_stroke(front, CornerRadius::ZERO, stroke, StrokeKind::Middle);
            } else {
                let box_rect = Rect::from_center_size(c, Vec2::splat(8.5));
                ui.painter()
                    .rect_stroke(box_rect, CornerRadius::ZERO, stroke, StrokeKind::Middle);
            }
        }
        WindowControlKind::Close => {
            let d = 4.2;
            ui.painter()
                .line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], stroke);
            ui.painter()
                .line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], stroke);
        }
    }

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Nothing bracket navigation tab (`[ GENEL ]` active with dot beneath, `HDCP` inactive).
pub fn bracket_nav_item(
    ui: &mut Ui,
    p: NothingPalette,
    label: &str,
    active: bool,
) -> Response {
    let display = if active {
        format!("[ {} ]", label)
    } else {
        label.to_owned()
    };
    let font = if active {
        font_mono_bold(11.0)
    } else {
        font_mono(11.0)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(display.clone(), font.clone(), Color32::TRANSPARENT);
    let desired = Vec2::new(galley.size().x + 10.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    let col = if active {
        p.text_display
    } else if response.hovered() {
        p.text_primary
    } else {
        p.text_disabled
    };

    ui.painter().text(
        Pos2::new(rect.center().x, rect.center().y - 2.0),
        egui::Align2::CENTER_CENTER,
        &display,
        font,
        col,
    );

    if active {
        ui.painter().circle_filled(
            Pos2::new(rect.center().x, rect.bottom() - 2.5),
            1.7,
            p.accent,
        );
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Signature Nothing circular hardware gauge: thin stroke circle + 24 radial ticks + arc + Doto readout.
pub fn circular_instrument_gauge(
    ui: &mut Ui,
    p: NothingPalette,
    ratio: f32,
    value_text: &str,
    unit_label: &str,
    arc_color: Color32,
    diameter: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let outer_r = diameter * 0.48;
    let ring_r = diameter * 0.40;
    let tick_inner = outer_r - 3.5;

    // 24 radial instrument tick marks
    let ticks = 24usize;
    for i in 0..ticks {
        let angle = -FRAC_PI_2 + (i as f32 / ticks as f32) * TAU;
        let is_major = i % 6 == 0;
        let r0 = if is_major { tick_inner - 2.0 } else { tick_inner };
        let dir = Vec2::new(angle.cos(), angle.sin());
        painter.line_segment(
            [center + dir * r0, center + dir * outer_r],
            Stroke::new(
                if is_major { 1.2_f32 } else { 0.8_f32 },
                if is_major { p.border_visible } else { p.border },
            ),
        );
    }

    // Background thin ring
    painter.circle_stroke(center, ring_r, Stroke::new(2.0_f32, p.segment_empty));

    // Active progress arc drawn as smooth polyline
    let clamped = ratio.clamp(0.0, 1.0);
    if clamped > 0.001 {
        let steps = (48.0 * clamped).ceil().max(4.0) as usize;
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let t = (i as f32 / steps as f32) * clamped;
            let a = -FRAC_PI_2 + t * TAU;
            pts.push(center + Vec2::new(a.cos(), a.sin()) * ring_r);
        }
        painter.add(egui::Shape::line(pts, Stroke::new(2.4_f32, arc_color)));
    }

    // Center Doto value + micro label
    painter.text(
        Pos2::new(center.x, center.y - 5.0),
        egui::Align2::CENTER_CENTER,
        value_text,
        font_doto(diameter * 0.24),
        p.text_display,
    );
    painter.text(
        Pos2::new(center.x, center.y + diameter * 0.16),
        egui::Align2::CENTER_CENTER,
        unit_label,
        font_mono(9.0),
        p.text_secondary,
    );
}

/// Flat Nothing surface card: 1px hairline border, 12px radius, zero shadow.
pub fn surface_card(p: NothingPalette, padding: Margin) -> Frame {
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(padding)
        .shadow(Shadow::NONE)
}

/// Raised technical code well (used for raw EDID hex dump).
pub fn code_well(p: NothingPalette) -> Frame {
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border_visible))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(14))
        .shadow(Shadow::NONE)
}

/// Full-width 1px hairline horizontal divider.
pub fn hairline_divider(ui: &mut Ui, color: Color32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, color),
    );
}

/// Primary pill button (`--text-display` fill, `--black` text, 999px radius, Space Mono ALL CAPS).
pub fn pill_button_primary(
    ui: &mut Ui,
    p: NothingPalette,
    label: &str,
    enabled: bool,
) -> Response {
    let font = font_mono_bold(10.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::TRANSPARENT);
    let desired = Vec2::new((galley.size().x + 26.0).max(78.0), 30.0);

    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    let (bg, fg, border) = if !enabled {
        (p.surface_raised, p.text_disabled, Stroke::new(1.0_f32, p.border))
    } else if response.is_pointer_button_down_on() {
        (p.text_primary, p.bg, Stroke::NONE)
    } else if response.hovered() {
        (p.text_display, p.bg, Stroke::new(1.0_f32, p.text_display))
    } else {
        (p.text_display, p.bg, Stroke::NONE)
    };

    let radius = CornerRadius::same(255);
    ui.painter().rect_filled(rect, radius, bg);
    if border != Stroke::NONE {
        ui.painter()
            .rect_stroke(rect, radius, border, StrokeKind::Inside);
    }

    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        fg,
    );

    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Secondary pill button (transparent bg, `1px solid --border-visible`, `--text-primary` text, 999px radius).
pub fn pill_button_secondary(
    ui: &mut Ui,
    p: NothingPalette,
    label: &str,
    enabled: bool,
) -> Response {
    let font = font_mono(10.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::TRANSPARENT);
    let desired = Vec2::new((galley.size().x + 24.0).max(78.0), 30.0);

    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    let (bg, fg, border_color) = if !enabled {
        (Color32::TRANSPARENT, p.text_disabled, p.border)
    } else if response.is_pointer_button_down_on() || response.hovered() {
        (p.surface_raised, p.text_display, p.text_display)
    } else {
        (Color32::TRANSPARENT, p.text_primary, p.border_visible)
    };

    let radius = CornerRadius::same(255);
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, radius, bg);
    }
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, border_color),
        StrokeKind::Inside,
    );

    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        fg,
    );

    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Ghost text action (`Space Mono`, ALL CAPS, no box/border — pure Nothing typography).
pub fn ghost_action(ui: &mut Ui, p: NothingPalette, label: &str) -> Response {
    let font = font_mono(10.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::TRANSPARENT);
    let desired = Vec2::new(galley.size().x + 4.0, 22.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    let col = if response.hovered() {
        p.text_display
    } else {
        p.text_secondary
    };
    ui.painter().text(
        rect.left_center(),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        col,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Non-interactive compact technical badge (`1px solid --border-visible`, 4px radius, Space Mono ALL CAPS).
pub fn technical_badge(ui: &mut Ui, p: NothingPalette, label: &str) {
    let font = font_mono(9.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::TRANSPARENT);
    let desired = Vec2::new(galley.size().x + 12.0, 19.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());

    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, p.border_visible),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        p.text_secondary,
    );
}

/// Physical Nothing pill toggle switch for Dark / Light theme switching.
pub fn theme_toggle_switch(ui: &mut Ui, p: NothingPalette, mode: &mut ThemeMode) -> Response {
    let is_light = !mode.is_dark();
    let label = if is_light { "LIGHT" } else { "DARK" };
    let desired = Vec2::new(82.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if response.clicked() {
        mode.toggle();
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let track_w = 32.0;
    let track_h = 17.0;
    let track_rect = Rect::from_min_size(
        Pos2::new(rect.left(), rect.center().y - track_h * 0.5),
        Vec2::new(track_w, track_h),
    );
    let track_bg = if is_light {
        p.text_display
    } else {
        p.surface_raised
    };
    let track_border = if response.hovered() {
        p.text_display
    } else {
        p.border_visible
    };
    ui.painter()
        .rect_filled(track_rect, CornerRadius::same(255), track_bg);
    ui.painter().rect_stroke(
        track_rect,
        CornerRadius::same(255),
        Stroke::new(1.0_f32, track_border),
        StrokeKind::Inside,
    );

    let thumb_r = 5.5;
    let thumb_x = if is_light {
        track_rect.right() - thumb_r - 3.5
    } else {
        track_rect.left() + thumb_r + 3.5
    };
    let thumb_color = if is_light { p.bg } else { p.text_display };
    ui.painter().circle_filled(
        Pos2::new(thumb_x, track_rect.center().y),
        thumb_r,
        thumb_color,
    );

    ui.painter().text(
        Pos2::new(track_rect.right() + 7.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font_mono(10.0),
        if response.hovered() {
            p.text_display
        } else {
            p.text_secondary
        },
    );

    response
}

/// Hardware segmented progress bar — signature Nothing visualization.
/// Discrete square-ended blocks with 2px gaps; zero border-radius.
pub fn segmented_progress_bar(
    ui: &mut Ui,
    p: NothingPalette,
    segments: usize,
    filled: usize,
    fill_color: Color32,
    height: f32,
) {
    let segments = segments.max(1);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    let gap = 2.0;
    let total_gap = gap * (segments.saturating_sub(1)) as f32;
    let seg_w = ((rect.width() - total_gap) / segments as f32).max(2.0);

    for i in 0..segments {
        let x0 = rect.left() + i as f32 * (seg_w + gap);
        let seg_rect = Rect::from_min_size(Pos2::new(x0, rect.top()), Vec2::new(seg_w, height));
        let col = if i < filled {
            fill_color
        } else {
            p.segment_empty
        };
        ui.painter().rect_filled(seg_rect, CornerRadius::ZERO, col);
    }
}

/// Animated sweeping hardware segmented bar for `[TARANIYOR...]` loading state.
pub fn segmented_loading_bar(ui: &mut Ui, p: NothingPalette, time_sec: f64, height: f32) {
    let segments = 20usize;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    let gap = 2.0;
    let total_gap = gap * (segments - 1) as f32;
    let seg_w = ((rect.width() - total_gap) / segments as f32).max(2.0);
    let head = ((time_sec * 14.0) as usize) % segments;

    for i in 0..segments {
        let x0 = rect.left() + i as f32 * (seg_w + gap);
        let seg_rect = Rect::from_min_size(Pos2::new(x0, rect.top()), Vec2::new(seg_w, height));
        let dist = (segments + head - i) % segments;
        let col = match dist {
            0 => p.text_display,
            1 | 2 => p.text_secondary,
            3 => p.text_disabled,
            _ => p.segment_empty,
        };
        ui.painter().rect_filled(seg_rect, CornerRadius::ZERO, col);
    }
}

/// Nothing segmented control (1px `--border-visible`, 8px radius, active segment inverted).
pub fn segmented_control(
    ui: &mut Ui,
    p: NothingPalette,
    labels: &[String],
    selected: &mut usize,
) {
    if labels.is_empty() {
        return;
    }
    let width = ui.available_width();
    let height = 34.0;
    let (outer, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    ui.painter().rect_stroke(
        outer,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, p.border_visible),
        StrokeKind::Inside,
    );

    let count = labels.len();
    let pad = 3.0;
    let inner = outer.shrink(pad);
    let seg_w = inner.width() / count as f32;

    for (idx, label) in labels.iter().enumerate() {
        let seg_rect = Rect::from_min_size(
            Pos2::new(inner.left() + idx as f32 * seg_w, inner.top()),
            Vec2::new(seg_w, inner.height()),
        );
        let resp = ui.interact(seg_rect, ui.id().with(("seg", idx)), Sense::click());
        if resp.clicked() {
            *selected = idx;
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let active = *selected == idx;
        if active {
            ui.painter()
                .rect_filled(seg_rect, CornerRadius::same(6), p.text_display);
        } else if resp.hovered() {
            ui.painter()
                .rect_filled(seg_rect, CornerRadius::same(6), p.surface_raised);
        }

        let text_col = if active {
            p.bg
        } else if resp.hovered() {
            p.text_display
        } else {
            p.text_secondary
        };

        ui.painter().text(
            seg_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            font_mono(11.0),
            text_col,
        );
    }
}

/// ALL CAPS Space Mono stat row (label flush-left `--text-secondary`, value flush-right with explicit color).
/// No zebra striping; pairs with `hairline_divider`.
pub fn stat_row(
    ui: &mut Ui,
    p: NothingPalette,
    label: &str,
    value: &str,
    value_color: Option<Color32>,
) {
    let val_col = value_color.unwrap_or(p.text_primary);
    ui.add_space(5.5);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(172.0, 16.0),
            egui::Layout::left_to_right(Align::Min),
            |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(label)
                            .font(font_mono(10.5))
                            .color(p.text_secondary),
                    )
                    .wrap_mode(egui::TextWrapMode::Truncate),
                );
            },
        );
        ui.with_layout(egui::Layout::right_to_left(Align::Min), |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(value)
                        .font(font_mono(11.5))
                        .color(val_col),
                )
                .wrap()
                .selectable(true),
            );
        });
    });
    ui.add_space(5.5);
}

/// Subtle Nothing dot-matrix background motif drawn directly on a rect (low opacity).
pub fn draw_subtle_dot_grid(ui: &Ui, rect: Rect, color: Color32) {
    let step = 16.0;
    let painter = ui.painter();
    let mut y = rect.top() + 8.0;
    while y < rect.bottom() - 4.0 {
        let mut x = rect.left() + 8.0;
        while x < rect.right() - 4.0 {
            painter.circle_filled(Pos2::new(x, y), 0.75, color);
            x += step;
        }
        y += step;
    }
}
