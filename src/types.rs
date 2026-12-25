use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    pub fn is_en(self) -> bool {
        matches!(self, Lang::En)
    }

    pub fn pick<'a>(self, tr: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::Tr => tr,
            Lang::En => en,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Chromaticity {
    pub rx: f32,
    pub ry: f32,
    pub gx: f32,
    pub gy: f32,
    pub bx: f32,
    pub by: f32,
    pub wx: f32,
    pub wy: f32,
    pub srgb_coverage_pct: f32,
    pub dci_p3_coverage_pct: f32,
    pub adobe_rgb_coverage_pct: f32,
    pub source: String,
}

#[derive(Debug, Clone, Default)]
pub struct HdrColorInfo {
    pub hdr_supported: bool,
    pub hdr_enabled: bool,
    pub wide_color_enforced: bool,
    pub force_disabled: bool,
    pub color_encoding: String,
    pub bits_per_channel: u32,
    pub color_space: String,
    pub sdr_white_level_nits: Option<f32>,
    pub min_luminance_nits: Option<f32>,
    pub max_luminance_nits: Option<f32>,
    pub max_full_frame_nits: Option<f32>,
    pub chromaticity: Option<Chromaticity>,
}

/// Canlı sinyal bitrate'i ve bağlantı/monitör maksimum bant genişliği analizi.
#[derive(Debug, Clone, Default)]
pub struct BandwidthInfo {
    pub pixel_clock_mhz: f64,          // Gerçek aktif piksel saati (DisplayConfig pixelRate veya CVT tahmini)
    pub pixel_clock_exact: bool,       // DisplayConfig'den donanımsal okundu mu?
    pub h_total: u32,                  // Toplam yatay piksel (aktif + blanking)
    pub v_total: u32,                  // Toplam dikey satır (aktif + blanking)
    pub effective_bpp: f64,            // Kanal ve renk örneklemesine göre piksel başına bit (ör. 10-bit RGB = 30)
    pub active_payload_gbps: f64,      // Saf aktif piksel veri hızı (blanking hariç, Gbps)
    pub wire_video_gbps: f64,          // Blanking dahil net video veri hızı (Gbps)
    pub gross_line_gbps: f64,          // 8b/10b hat kodlaması dahil brüt kablo bit hızı (Gbps)
    pub edid_max_pclk_mhz: Option<u32>,// EDID Range Limits maksimum piksel saati (ör. 600 MHz)
    pub edid_max_8bit_gbps: Option<f64>,
    pub edid_max_10bit_gbps: Option<f64>,
    pub link_standard_estimate: String,// Örn. "DisplayPort HBR2 (DP 1.2a/1.4)" veya "HDMI 2.0b TMDS"
    pub link_max_net_gbps: f64,        // Bağlantı standardının maksimum net veri hızı (ör. DP HBR2 = 17.28 Gbps)
    pub link_max_gross_gbps: f64,      // Bağlantı standardının maksimum brüt hat hızı (ör. DP HBR2 = 21.60 Gbps)
    pub link_utilization_pct: f32,     // Mevcut modun hat kapasitesi kullanım yüzdesi (%)
    pub max_capability_notes: Vec<(String, String)>, // (Mod/Çözünürlük, Maksimum Hz / Bitrate karşılığı)
}

#[derive(Debug, Clone, Default)]
pub struct DdcCiInfo {
    pub supported: bool,
    pub input_source: Option<String>,
    pub available_inputs: Vec<String>,
    pub mccs_version: Option<String>,
    pub usage_hours: Option<u32>,
    pub controller_mfg: Option<String>,    // VCP 0xC8 Scaler / Display Controller IC
    pub firmware_info: Option<String>,     // VCP 0xC9 Firmware + 0xC6 App Key
    pub panel_tech_vcp: Option<String>,    // VCP 0xB6 Display Technology
    pub live_v_freq_hz: Option<f32>,       // VCP 0xAE (0.01 Hz units)
    pub live_h_freq_khz: Option<f32>,      // VCP 0xAC
    pub color_preset: Option<String>,      // VCP 0x14
    pub rgb_gain: Option<(u32, u32, u32)>, // VCP 0x16, 0x18, 0x1A
    pub audio_volume: Option<(u32, u32)>,  // VCP 0x62
    pub power_mode: Option<String>,        // VCP 0xD6
    pub display_mode_vcp: Option<String>,  // VCP 0xDC
    pub whql_certified: Option<bool>,
    pub eeprom_bytes: Option<u32>,
    pub capabilities_raw: Option<String>,
    #[allow(dead_code)]
    pub description: Option<String>,
}

/// Panel üreticisi (OEM hücre), marka üretici, scaler çipi ve panel mimarisi analizi.
#[derive(Debug, Clone, Default)]
pub struct PanelIdentityInfo {
    pub brand_vendor_full: String,       // PNP ID'den tam şirket adı ve ülke
    pub is_direct_panel_pnp: bool,       // Doğrudan BOE/AUO/LGD/SDC gibi panel üreticisi PNP kodu mu?
    pub raw_panel_cell_code: Option<String>, // EDID 0xFE / 0xFF içinden çıkan ham hücre modeli (varsa)
    pub panel_oem_supplier: String,      // OEM LCD/OLED hücre üreticisi
    pub panel_oem_confidence: String,    // "DOĞRUDAN EDID HÜCRE KODU" veya "DONANIM & SCALER İMZASI"
    pub panel_architecture: String,      // Rapid IPS / Fast IPS / VA / QD-OLED / WOLED vb.
    pub bit_depth_mechanism: String,     // 8-bit + FRC (10-bit) / Doğal 8-bit / Doğal 10-bit
    pub backlight_gamut_class: String,   // W-LED Geniş Gamut (P3 %95) / Standart sRGB vb.
    pub scaler_controller: String,       // Canlı VCP 0xC8 Scaler IC üreticisi
    pub subpixel_and_pitch: String,      // Piksel aralığı ve alt piksel düzeni
    pub physical_ports_map: String,      // Scaler'dan okunan fiziksel giriş portları
    pub engineering_note: String,        // Detaylı teknik açıklama
}

#[derive(Debug, Clone)]
pub struct DisplayModeSummary {
    pub width: u32,
    pub height: u32,
    pub refresh_rates: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct EdidInfo {
    pub manufacturer_id: String,
    pub product_code_hex: String,
    pub product_code_dec: u16,
    pub serial_number_u32: u32,
    pub serial_string: Option<String>,
    pub monitor_name: Option<String>,
    pub alphanumeric_data_0xfe: Option<String>,
    pub manufacture_year: u16,
    pub manufacture_week: u8,
    pub edid_version: String,
    pub video_input_type: String,
    pub color_bit_depth: String,
    pub physical_width_cm: u8,
    pub physical_height_cm: u8,
    pub diagonal_inches: f32,
    pub gamma: Option<f32>,
    pub preferred_timing: Option<String>,
    pub range_limits: Option<String>,
    pub max_pclk_mhz: Option<u32>,
    pub extension_blocks: u8,
    pub checksum_valid: bool,
    pub raw_bytes: Vec<u8>,
    pub cta_audio_video_summary: Option<String>,
    pub chromaticity: Option<Chromaticity>,
    pub vrr_supported: bool,
    pub hdr_metadata_present: bool,
}

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub index: usize,
    pub friendly_name: String,
    pub connector: String,
    pub gdi_name: String,
    pub adapter_name: String,
    pub instance_id: String,
    #[allow(dead_code)]
    pub device_path: String,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
    pub max_refresh_hz: u32,
    pub bits_per_pixel: u32,
    pub dpi_x: u32,
    pub scale_percent: u32,
    pub orientation: String,
    pub aspect_ratio: String,
    pub ppi: Option<f32>,
    pub pixel_pitch_mm: Option<f32>,
    pub supported_modes: Vec<DisplayModeSummary>,
    pub hdr: HdrColorInfo,
    pub bandwidth: BandwidthInfo,
    pub ddc: DdcCiInfo,
    pub panel: PanelIdentityInfo,
    pub edid: Option<EdidInfo>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionStatus {
    Verified,
    Compatible,
    Degraded,
    Failed,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct HdcpVersionEntry {
    pub version: String,
    pub hdcp_type: String,
    pub status: VersionStatus,
    pub status_label: String,
    pub unlocks: String,       // Pratik karşılık: örn. "4K UHD @ 60Hz · HDR10 / Dolby Vision · Netflix/Disney+ 4K"
    pub max_res_tier: String,  // Kısa rozet: örn. "1080P SDR", "4K HDR", "4K 120+ / 8K HDR"
    pub detail: String,
}

/// Mevcut HDCP + HDR + Monitör kombinasyonunun gerçek hayatta açtığı içerik ve kalite karşılıkları.
#[derive(Debug, Clone)]
pub struct HdcpContentUnlock {
    pub category: String,      // Örn. "1080P FULL HD YAYIN (SDR)"
    pub status_label: String,  // Örn. "AÇIK (KAYIPSIZ)", "AÇIK (1080P PANELE ÖLÇEKLİ)", "KISITLI"
    pub status: VersionStatus,
    pub explanation: String,   // Hangi platformları ve neden açtığını anlatan net açıklama
}

#[derive(Debug, Clone)]
pub struct HdcpReport {
    pub initial_protection: String,
    #[allow(dead_code)]
    pub initial_at_least_on: bool,
    #[allow(dead_code)]
    pub initial_at_least_type1: bool,
    pub hdcp_1x_result: String,
    pub hdcp_1x_passed: bool,
    pub hdcp_22_plus_result: String,
    pub hdcp_22_plus_passed: bool,
    pub effective_max_label: String,
    pub practical_tier_summary: String, // Örn. "4K HDR & UHD BLU-RAY DRM AÇIK (PANEL: 1080P 240HZ HDR)"
    pub driver_hdcp_detail: Option<String>,
    pub versions: Vec<HdcpVersionEntry>,
    pub content_unlocks: Vec<HdcpContentUnlock>,
    pub timestamp: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub monitors: Vec<MonitorInfo>,
    pub hdcp: HdcpReport,
}

pub fn compute_gamut_coverages(
    rx: f32,
    ry: f32,
    gx: f32,
    gy: f32,
    bx: f32,
    by: f32,
) -> (f32, f32, f32) {
    fn tri_area(ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> f32 {
        0.5 * ((ax * (by - cy)) + (bx * (cy - ay)) + (cx * (ay - by))).abs()
    }
    let panel = tri_area(rx, ry, gx, gy, bx, by);
    if panel <= 0.0001 {
        return (0.0, 0.0, 0.0);
    }
    let srgb_area = tri_area(0.640, 0.330, 0.300, 0.600, 0.150, 0.060);
    let p3_area = tri_area(0.680, 0.320, 0.265, 0.690, 0.150, 0.060);
    let adobe_area = tri_area(0.640, 0.330, 0.210, 0.710, 0.150, 0.060);

    let srgb_pct = ((panel / srgb_area) * 100.0).clamp(0.0, 180.0);
    let p3_pct = ((panel / p3_area) * 100.0).clamp(0.0, 150.0);
    let adobe_pct = ((panel / adobe_area) * 100.0).clamp(0.0, 150.0);
    (srgb_pct, p3_pct, adobe_pct)
}

pub fn format_text_report(snap: &SystemSnapshot) -> String {
    let mut out = String::with_capacity(8192);

    let _ = writeln!(out, "================================================================");
    let _ = writeln!(out, "  T-MONİTÖR BİLGİ // MONİTÖR, BİTRATE & HDCP TANILAMA RAPORU");
    let _ = writeln!(out, "  Tarih / Saat : {}", snap.hdcp.timestamp);
    let _ = writeln!(out, "================================================================");
    let _ = writeln!(out);

    let _ = writeln!(out, "[HDCP ÖZETİ & PRATİK KARŞILIĞI]");
    let _ = writeln!(out, "  Etkin Maksimum Seviye : {}", snap.hdcp.effective_max_label);
    let _ = writeln!(out, "  Pratik İçerik Seviyesi: {}", snap.hdcp.practical_tier_summary);
    let _ = writeln!(out, "  Başlangıç Koruması    : {}", snap.hdcp.initial_protection);
    let _ = writeln!(out, "  HDCP 1.x (Type 0)     : {}", snap.hdcp.hdcp_1x_result);
    let _ = writeln!(out, "  HDCP 2.2+ (Type 1)    : {}", snap.hdcp.hdcp_22_plus_result);
    if let Some(ref drv) = snap.hdcp.driver_hdcp_detail {
        let _ = writeln!(out, "  Sürücü / GPU Probu    : {drv}");
    }
    if let Some(ref err) = snap.hdcp.error {
        let _ = writeln!(out, "  Hata                  : {err}");
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "[HDCP SÜRÜM MATRİSİ VE ÇÖZÜNÜRLÜK/HDR KARŞILIKLARI]");
    for v in &snap.hdcp.versions {
        let _ = writeln!(
            out,
            "  - {:<14} | {:<6} | {:<14} | {:<22} | {}",
            v.version, v.hdcp_type, v.max_res_tier, v.status_label, v.unlocks
        );
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "[AÇILAN YAYIN / PLATFORM / ÇÖZÜNÜRLÜK KARŞILIKLARI]");
    for u in &snap.hdcp.content_unlocks {
        let _ = writeln!(
            out,
            "  - {:<30} : {:<24} ({})",
            u.category, u.status_label, u.explanation
        );
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "[ALGILANAN AKTİF MONİTÖRLER ({})]", snap.monitors.len());
    for mon in &snap.monitors {
        let _ = writeln!(out);
        let _ = writeln!(out, "--- Monitör #{}: {} ---", mon.index, mon.friendly_name);
        let _ = writeln!(out, "  Bağlantı Tipi        : {}", mon.connector);
        let _ = writeln!(out, "  GDI Aygıtı           : {}", mon.gdi_name);
        let _ = writeln!(out, "  Ekran Kartı          : {}", mon.adapter_name);
        let _ = writeln!(
            out,
            "  Aktif Mod            : {} x {} @ {} Hz (Maks {} Hz, {}-bit)",
            mon.width, mon.height, mon.refresh_hz, mon.max_refresh_hz, mon.bits_per_pixel
        );
        let _ = writeln!(
            out,
            "  Ölçek / Yön / Oran   : %{} ({} DPI) | {} | {}",
            mon.scale_percent, mon.dpi_x, mon.orientation, mon.aspect_ratio
        );
        if let (Some(ppi), Some(pitch)) = (mon.ppi, mon.pixel_pitch_mm) {
            let _ = writeln!(out, "  Piksel Yoğunluğu     : {:.1} PPI ({:.3} mm pitch)", ppi, pitch);
        }

        let bw = &mon.bandwidth;
        let _ = writeln!(out, "  [BİTRATE & BANT GENİŞLİĞİ]");
        let _ = writeln!(
            out,
            "    Aktif Piksel Saati : {:.2} MHz ({})",
            bw.pixel_clock_mhz,
            if bw.pixel_clock_exact { "Donanım Sinyali" } else { "Tahmini" }
        );
        if bw.h_total > 0 && bw.v_total > 0 {
            let _ = writeln!(out, "    Toplam Kare Boyutu : {} x {} piksel (blanking dahil)", bw.h_total, bw.v_total);
        }
        let _ = writeln!(out, "    Aktif Saf Görüntü  : {:.2} Gbps ({:.0} bit/piksel)", bw.active_payload_gbps, bw.effective_bpp);
        let _ = writeln!(out, "    Net Video Bitrate  : {:.2} Gbps (blanking dahil)", bw.wire_video_gbps);
        let _ = writeln!(out, "    Brüt Kablo Hızı    : {:.2} Gbps (hat kodlaması dahil)", bw.gross_line_gbps);
        let _ = writeln!(
            out,
            "    Bağlantı Kapasitesi: {} — Maks {:.2} Gbps net / {:.2} Gbps brüt (Kullanım: %{:.1})",
            bw.link_standard_estimate, bw.link_max_net_gbps, bw.link_max_gross_gbps, bw.link_utilization_pct
        );
        if let (Some(pclk), Some(b8), Some(b10)) = (bw.edid_max_pclk_mhz, bw.edid_max_8bit_gbps, bw.edid_max_10bit_gbps) {
            let _ = writeln!(
                out,
                "    EDID Tavan Bitrate : {} MHz PCLK -> {:.2} Gbps (8-bit) / {:.2} Gbps (10-bit)",
                pclk, b8, b10
            );
        }
        for (tier, cap) in &bw.max_capability_notes {
            let _ = writeln!(out, "    Kapasite Karşılığı : {tier} -> {cap}");
        }

        let _ = writeln!(out, "  [HDR & RENK]");
        let _ = writeln!(
            out,
            "    HDR Desteği / Durum: {} / {}",
            if mon.hdr.hdr_supported { "Destekli" } else { "Yok" },
            if mon.hdr.hdr_enabled { "AKTİF" } else { "Kapalı" }
        );
        let _ = writeln!(
            out,
            "    Renk Çıkışı        : {} ({}-bit/kanal)",
            mon.hdr.color_encoding, mon.hdr.bits_per_channel
        );
        let _ = writeln!(out, "    Renk Uzayı         : {}", mon.hdr.color_space);
        if let Some(sdr) = mon.hdr.sdr_white_level_nits {
            let _ = writeln!(out, "    SDR Beyaz Seviyesi : {:.0} nit", sdr);
        }
        if let Some(max_l) = mon.hdr.max_luminance_nits {
            let _ = writeln!(out, "    Tepe Parlaklık     : {:.0} nit", max_l);
        }
        if let Some(ref c) = mon.hdr.chromaticity {
            let _ = writeln!(
                out,
                "    Gamut ({}) : sRGB %{:.0} | DCI-P3 %{:.0} | Adobe RGB %{:.0}",
                c.source, c.srgb_coverage_pct, c.dci_p3_coverage_pct, c.adobe_rgb_coverage_pct
            );
        }

        let _ = writeln!(out, "  [PANEL ÜRETİCİ & İÇ DONANIM MİMARİSİ]");
        let _ = writeln!(out, "    Marka Üretici (PNP): {}", mon.panel.brand_vendor_full);
        let _ = writeln!(out, "    OEM Panel Üreticisi: {} [{}]", mon.panel.panel_oem_supplier, mon.panel.panel_oem_confidence);
        if let Some(ref cell) = mon.panel.raw_panel_cell_code {
            let _ = writeln!(out, "    Panel Hücre Kodu   : {cell}");
        }
        let _ = writeln!(out, "    Panel Mimarisi     : {}", mon.panel.panel_architecture);
        let _ = writeln!(out, "    Bit Derinliği Yapı : {}", mon.panel.bit_depth_mechanism);
        let _ = writeln!(out, "    Arka Aydınlatma    : {}", mon.panel.backlight_gamut_class);
        let _ = writeln!(out, "    Scaler Kontrolcü   : {}", mon.panel.scaler_controller);
        let _ = writeln!(out, "    Fiziksel Portlar   : {}", mon.panel.physical_ports_map);
        let _ = writeln!(out, "    Teknik Not         : {}", mon.panel.engineering_note);

        let _ = writeln!(out, "  [DDC/CI DONANIM]");
        if mon.ddc.supported {
            if let Some(ref src) = mon.ddc.input_source {
                let _ = writeln!(out, "    Aktif Giriş (0x60) : {src}");
            }
            if let Some(ref mccs) = mon.ddc.mccs_version {
                let _ = writeln!(out, "    MCCS Sürümü (0xDF) : {mccs}");
            }
            if let Some(hrs) = mon.ddc.usage_hours {
                let _ = writeln!(out, "    Kullanım (0xC0)    : {hrs} saat");
            }
        } else {
            let _ = writeln!(out, "    Durum              : Kapalı veya desteklenmiyor");
        }

        if let Some(ref edid) = mon.edid {
            let _ = writeln!(out, "  [EDID KODLARI]");
            let _ = writeln!(out, "    Üretici (PNP ID)   : {}", edid.manufacturer_id);
            let _ = writeln!(
                out,
                "    Ürün Kodu          : {} ({})",
                edid.product_code_hex, edid.product_code_dec
            );
            let _ = writeln!(out, "    Seri No (32-bit)   : {}", edid.serial_number_u32);
            let _ = writeln!(
                out,
                "    Üretim Tarihi      : {} / Hafta {}",
                edid.manufacture_year, edid.manufacture_week
            );
            let _ = writeln!(out, "    EDID Sürümü        : {}", edid.edid_version);
            if let Some(ref limits) = edid.range_limits {
                let _ = writeln!(out, "    Aralık Limitleri   : {limits}");
            }
            if let Some(ref cta) = edid.cta_audio_video_summary {
                let _ = writeln!(out, "    CTA-861 / Uzantı   : {cta}");
            }
        }
    }

    out
}
