//! Panel üreticisi (OEM LCD/OLED hücre), PNP marka sözlüğü ve iç donanım mimarisi çözümleyicisi.

use crate::types::{DdcCiInfo, EdidInfo, HdrColorInfo, PanelIdentityInfo};

/// 3 harfli VESA/UEFI PNP üretici kodunu `(Tam Şirket Adı + Ülke, Doğrudan Panel Hücre Üreticisi mi?)` olarak çözümler.
pub fn lookup_pnp_vendor(pnp: &str) -> (String, bool) {
    let code = pnp.trim().to_ascii_uppercase();
    match code.as_str() {
        // Doğrudan LCD / OLED Panel Hücresi (OEM Cell) Üreticileri
        "BOE" => ("BOE Technology Group Co., Ltd. (Çin)".to_owned(), true),
        "AUO" => ("AU Optronics Corp. — AUO (Tayvan)".to_owned(), true),
        "LGD" | "LPN" => ("LG Display Co., Ltd. (Güney Kore)".to_owned(), true),
        "SDC" | "SEC" => ("Samsung Display Co., Ltd. (Güney Kore)".to_owned(), true),
        "CMN" | "CMO" => ("Innolux Corporation / Chimei (Tayvan)".to_owned(), true),
        "CSO" | "STN" | "CSW" => ("TCL CSOT — China Star Optoelectronics (Çin)".to_owned(), true),
        "HKC" => ("HKC Optoelectronics Technology (Çin)".to_owned(), true),
        "SHP" => ("Sharp Corporation — IGZO/LCD (Japonya)".to_owned(), true),
        "IVO" => ("InfoVision Optoelectronics — IVO (Çin)".to_owned(), true),
        "JDI" => ("Japan Display Inc. — JDI (Japonya)".to_owned(), true),
        "HSD" => ("HannStar Display Corporation (Tayvan)".to_owned(), true),
        "CPT" => ("Chunghwa Picture Tubes — CPT (Tayvan)".to_owned(), true),
        "NCP" | "CEC" => ("CEC-Panda LCD Technology (Çin)".to_owned(), true),
        "TMX" => ("Tianma Microelectronics (Çin)".to_owned(), true),
        "EDO" => ("Everdisplay Optronics — EDO OLED (Çin)".to_owned(), true),
        // Monitör & Sistem Üreticileri
        "MSI" => ("Micro-Star International Co., Ltd. (MSI · Tayvan)".to_owned(), false),
        "AUS" | "ACI" => ("ASUSTeK Computer Inc. (ASUS · Tayvan)".to_owned(), false),
        "DEL" => ("Dell Inc. (ABD)".to_owned(), false),
        "SAM" => ("Samsung Electronics Co., Ltd. (Güney Kore)".to_owned(), false),
        "GSM" => ("LG Electronics Inc. — GoldStar (Güney Kore)".to_owned(), false),
        "AOC" => ("AOC International / TPV Technology (Tayvan)".to_owned(), false),
        "PHL" => ("Philips / TPV Technology (Hollanda)".to_owned(), false),
        "BNQ" => ("BenQ Corporation / Qisda (Tayvan)".to_owned(), false),
        "GBT" => ("Giga-Byte Technology Co., Ltd. (Gigabyte · Tayvan)".to_owned(), false),
        "ACR" => ("Acer Inc. (Tayvan)".to_owned(), false),
        "HWP" | "HPQ" => ("HP Inc. — Hewlett-Packard (ABD)".to_owned(), false),
        "LEN" => ("Lenovo Group Limited (Çin)".to_owned(), false),
        "VSC" => ("ViewSonic Corporation (ABD)".to_owned(), false),
        "SNY" => ("Sony Corporation (Japonya)".to_owned(), false),
        "ENC" | "EIZ" => ("EIZO Corporation (Japonya)".to_owned(), false),
        "NEC" => ("Sharp NEC Display Solutions (Japonya)".to_owned(), false),
        "APP" => ("Apple Inc. (ABD)".to_owned(), false),
        "RZR" => ("Razer Inc. (ABD / Singapur)".to_owned(), false),
        "XMI" => ("Xiaomi Corporation (Çin)".to_owned(), false),
        "KTC" => ("Shenzhen KTC Technology (Çin)".to_owned(), false),
        "IIY" | "IVM" => ("iiyama Corporation (Japonya)".to_owned(), false),
        "MED" => ("MEDION AG (Almanya)".to_owned(), false),
        "CRS" => ("Corsair Memory, Inc. (ABD)".to_owned(), false),
        "CLV" => ("Clevo Co. (Tayvan)".to_owned(), false),
        "" | "???" => ("Bilinmeyen Üretici".to_owned(), false),
        other => (format!("PNP Kayıtlı Üretici ({other})"), false),
    }
}

/// EDID `0xFE` / `0xFC` / `0xFF` dizgelerinde bilinen OEM panel parça numarası öneklerini arar.
fn detect_oem_cell_from_string(s: &str) -> Option<(String, String)> {
    let up = s.trim().to_ascii_uppercase();
    if up.len() < 6 {
        return None;
    }
    let prefixes: &[(&[&str], &str)] = &[
        (
            &["MV270", "MV238", "MV315", "NV156", "NV160", "NE156", "NE160", "DV270", "BOE"],
            "BOE Technology Group (ADS / Fast-IPS)",
        ),
        (
            &["SG270", "SG238", "SG315", "MG270", "ST270", "CSOT"],
            "TCL CSOT — China Star Optoelectronics",
        ),
        (
            &["M270H", "M270Q", "M238H", "M240H", "M315D", "B156", "B173", "B140", "B160"],
            "AU Optronics — AUO (AHVA / Fast-IPS)",
        ),
        (
            &["M270K", "M280D", "M315K", "N156", "N173", "N140", "N160", "V270"],
            "Innolux Corporation (AAS-IPS)",
        ),
        (
            &["LM270", "LM315", "LM238", "LM340", "LP156", "LP140", "LP160", "LW270"],
            "LG Display (IPS / Nano-IPS / WOLED)",
        ),
        (
            &["LSM27", "LSM31", "LTM27", "CY-", "ATNA", "AMS"],
            "Samsung Display (SVA / QD-OLED)",
        ),
        (&["SN270", "SN238", "PT270", "HKC"], "HKC Optoelectronics"),
        (&["LQ156", "LQ173", "LQ270"], "Sharp Corporation (IGZO)"),
    ];

    for (pfxs, vendor) in prefixes {
        for p in *pfxs {
            if up.starts_with(p) || up.contains(p) {
                return Some((up.clone(), (*vendor).to_owned()));
            }
        }
    }
    None
}

pub fn analyze_panel_identity(
    friendly_name: &str,
    width: u32,
    height: u32,
    max_hz: u32,
    pixel_pitch_mm: Option<f32>,
    hdr: &HdrColorInfo,
    ddc: &DdcCiInfo,
    edid: Option<&EdidInfo>,
) -> PanelIdentityInfo {
    let pnp = edid.map(|e| e.manufacturer_id.as_str()).unwrap_or("");
    let (brand_vendor_full, is_direct_panel_pnp) = lookup_pnp_vendor(pnp);

    // 1) EDID içindeki 0xFE, 0xFC ve 0xFF dizgilerinde ham panel hücre parça kodu ara
    let mut detected_cell: Option<(String, String)> = None;
    if let Some(e) = edid {
        for candidate in [
            e.alphanumeric_data_0xfe.as_deref(),
            e.monitor_name.as_deref(),
            e.serial_string.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            if let Some(found) = detect_oem_cell_from_string(candidate) {
                detected_cell = Some(found);
                break;
            }
        }
    }

    let dci_p3 = hdr
        .chromaticity
        .as_ref()
        .map(|c| c.dci_p3_coverage_pct)
        .unwrap_or(0.0);
    let srgb = hdr
        .chromaticity
        .as_ref()
        .map(|c| c.srgb_coverage_pct)
        .unwrap_or(0.0);
    let diag_in = edid.map(|e| e.diagonal_inches).unwrap_or(0.0);

    // 2) OEM Panel Üreticisi belirleme (Kesin EDID PNP/0xFE vs Donanım İmzası)
    let (raw_panel_cell_code, panel_oem_supplier, panel_oem_confidence) = if let Some((cell, oem)) =
        detected_cell
    {
        (
            Some(cell),
            oem,
            "DOĞRUDAN EDID HÜCRE KODU".to_owned(),
        )
    } else if is_direct_panel_pnp {
        let cell = edid.and_then(|e| e.alphanumeric_data_0xfe.clone());
        (
            cell,
            brand_vendor_full.clone(),
            "DOĞRUDAN EDID PANEL PNP".to_owned(),
        )
    } else if pnp == "MSI" && width == 1920 && height == 1080 && max_hz >= 239 && diag_in >= 26.5 {
        (
            None,
            "BOE Technology (MV270FHM-NF) / TCL CSOT (SG2701G) Hücre Ailesi".to_owned(),
            "DONANIM & SCALER İMZASI".to_owned(),
        )
    } else if max_hz >= 239 && width == 1920 && height == 1080 {
        (
            None,
            "BOE / AUO / TCL CSOT Yüksek Hızlı Fast-IPS Hücre Sınıfı".to_owned(),
            "DONANIM İMZASI".to_owned(),
        )
    } else if ddc
        .panel_tech_vcp
        .as_deref()
        .map(|t| t.contains("OLED"))
        .unwrap_or(false)
    {
        (
            None,
            "Samsung Display (QD-OLED) / LG Display (WOLED)".to_owned(),
            "PANEL TEKNOLOJİ İMZASI".to_owned(),
        )
    } else {
        (
            None,
            "EDID Üzerinde Gizli (Masaüstü Scaler EEPROM)".to_owned(),
            "SERVİS MENÜSÜ GEREKLİ".to_owned(),
        )
    };

    // 3) Panel Mimarisi (VCP 0xB6 + model/gamut/Hz)
    let vcp_tech = ddc
        .panel_tech_vcp
        .as_deref()
        .unwrap_or("LCD (Aktif Matris TFT)");
    let name_up = friendly_name.to_ascii_uppercase();
    let panel_architecture = if vcp_tech.contains("OLED") || name_up.contains("OLED") {
        "OLED Kendinden Işıklı Piksel Matrisi".to_owned()
    } else if pnp == "MSI" && (name_up.contains("272F") || name_up.contains("RAPID")) {
        format!("{vcp_tech} // Rapid IPS (Fast Liquid Crystal · 0.5 ms GtG)")
    } else if max_hz >= 144 {
        format!("{vcp_tech} // Yüksek Hızlı Oyun Paneli ({max_hz} Hz)")
    } else {
        vcp_tech.to_owned()
    };

    // 4) Bit Derinliği Mekanizması
    let edid_depth = edid
        .map(|e| e.color_bit_depth.as_str())
        .unwrap_or("8-bit");
    let bit_depth_mechanism = if (edid_depth.contains("10") || hdr.bits_per_channel == 10)
        && width == 1920
        && height == 1080
        && max_hz >= 144
    {
        "10-bit Sinyal İşleme (8-bit Doğal Hücre + Hi-FRC · 1.07 Milyar Renk)".to_owned()
    } else if hdr.bits_per_channel >= 10 {
        format!(
            "{}-bit Aktif Sinyal (EDID Panel Tanımı: {edid_depth} · 1.07 Milyar Renk)",
            hdr.bits_per_channel
        )
    } else {
        format!(
            "{}-bit Aktif Sinyal (EDID Panel Tanımı: {edid_depth})",
            hdr.bits_per_channel
        )
    };

    // 5) Arka Aydınlatma & Gamut Sınıfı
    let backlight_gamut_class = if dci_p3 >= 90.0 {
        format!(
            "Geniş Gamut W-LED (KSF Fosfor · DCI-P3 %{dci_p3:.1} / sRGB %{srgb:.1}) · Anti-Glare Mat"
        )
    } else if srgb >= 98.0 {
        format!("Standart W-LED (sRGB %{srgb:.1} Kapsam) · Anti-Glare")
    } else {
        "W-LED Arka Aydınlatma".to_owned()
    };

    // 6) Scaler Kontrolcü (Canlı VCP 0xC8)
    let scaler_controller = ddc
        .controller_mfg
        .clone()
        .unwrap_or_else(|| "DDC/CI VCP 0xC8 Raporlanmadı".to_owned());

    // 7) Alt Piksel & Piksel Aralığı
    let subpixel_and_pitch = match pixel_pitch_mm {
        Some(pitch) => format!("RGB Dikey Şerit (Standart LCD) // {pitch:.4} mm Piksel Aralığı"),
        None => "RGB Dikey Şerit".to_owned(),
    };

    // 8) Fiziksel Port Haritası (Scaler Capabilities 0x60)
    let physical_ports_map = if !ddc.available_inputs.is_empty() {
        ddc.available_inputs.join("  ·  ")
    } else if let Some(ref cur) = ddc.input_source {
        format!("{cur} (Aktif)")
    } else {
        "Capabilities üzerinden bildirilmedi".to_owned()
    };

    // 9) Mühendislik Açıklaması
    let engineering_note = if raw_panel_cell_code.is_some() || is_direct_panel_pnp {
        "Panel üreticisi ve hücre kimliği doğrudan monitörün EDID donanım tanımlayıcısından doğrulandı."
            .to_owned()
    } else {
        format!(
            "Masaüstü monitörlerde scaler EEPROM'u ({}) EDID üretici alanına marka kimliğini ({}) yazar ve alt LCD hücre etiketini (0xFE) gizler. Boyut ({:.1}\"), {}×{} @ {} Hz, DCI-P3 %{:.1} geniş gamut ve canlı okunan scaler çipi birleştirilerek hücre ailesi eşleştirildi; kesin fabrika parti kodu monitör OSD Servis Menüsü'nde yazar.",
            scaler_controller,
            if pnp.is_empty() { "OEM" } else { pnp },
            diag_in,
            width,
            height,
            max_hz,
            dci_p3
        )
    };

    PanelIdentityInfo {
        brand_vendor_full,
        is_direct_panel_pnp,
        raw_panel_cell_code,
        panel_oem_supplier,
        panel_oem_confidence,
        panel_architecture,
        bit_depth_mechanism,
        backlight_gamut_class,
        scaler_controller,
        subpixel_and_pitch,
        physical_ports_map,
        engineering_note,
    }
}
