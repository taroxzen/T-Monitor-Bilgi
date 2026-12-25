//! DDC/CI (Display Data Channel / Command Interface) donanım okuyucu ve kontrol modülü.
//!
//! Windows `dxva2.dll` (`Win32::Devices::Display`) üzerinden fiziksel monitörle I2C/DDC
//! aracılığıyla haberleşerek hem parlaklık/kontrast kontrolü yapar hem de derin fabrika/donanım
//! kimliğini okur:
//! - VCP `0xC8`: Scaler / Display Controller IC üreticisi (Novatek, Realtek, MStar/MediaTek vb.)
//! - VCP `0xC9` & `0xC6`: Firmware seviyesi ve donanım uygulama anahtarı
//! - VCP `0xB6`: Panel teknoloji tipi (TFT LCD, OLED vb.)
//! - VCP `0xAE` & `0xAC`: Scaler'ın kilitlendiği canlı dikey/yatay tarama frekansı
//! - VCP `0x14` & `0x16/0x18/0x1A`: Aktif renk sıcaklığı ön ayarı ve donanım R/G/B kazançları
//! - VCP `0x60`, `0x62`, `0xC0`, `0xD6`, `0xDC`, `0xDF`: Giriş, ses, kullanım saati, güç ve MCCS
//! - `CapabilitiesRequestAndCapabilitiesReply`: Fiziksel port haritası, WHQL onayı ve EEPROM bilgisi

use std::mem::size_of;

use windows::Win32::Devices::Display::{
    CapabilitiesRequestAndCapabilitiesReply, DestroyPhysicalMonitors, GetCapabilitiesStringLength,
    GetNumberOfPhysicalMonitorsFromHMONITOR, GetPhysicalMonitorsFromHMONITOR,
    GetVCPFeatureAndVCPFeatureReply, PHYSICAL_MONITOR,
};
use windows::Win32::Foundation::{BOOL, HANDLE, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};

use crate::types::DdcCiInfo;

fn utf16_slice_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

pub fn decode_vcp_input_source(val: u32) -> String {
    match val & 0xFF {
        0x01 => "VGA-1 (Analog)".to_owned(),
        0x02 => "VGA-2 (Analog)".to_owned(),
        0x03 => "DVI-1".to_owned(),
        0x04 => "DVI-2".to_owned(),
        0x05 => "Composite-1".to_owned(),
        0x06 => "Composite-2".to_owned(),
        0x07 => "S-Video-1".to_owned(),
        0x08 => "S-Video-2".to_owned(),
        0x0F => "DisplayPort-1".to_owned(),
        0x10 => "DisplayPort-2".to_owned(),
        0x11 => "HDMI-1".to_owned(),
        0x12 => "HDMI-2".to_owned(),
        0x13 => "HDMI-3".to_owned(),
        0x14 => "HDMI-4".to_owned(),
        0x1B => "USB-C / DP Alt Mode".to_owned(),
        other => format!("Port 0x{other:02X}"),
    }
}

/// VESA MCCS 2.2a VCP `0xC8` Display Controller Type (Scaler IC üreticisi).
fn decode_vcp_controller(cur: u32) -> String {
    let mfg_id = cur & 0xFF;
    let chip_hi = (cur >> 8) & 0xFFFF;
    let vendor = match mfg_id {
        0x01 => "Conexant",
        0x02 => "Genesis Microchip",
        0x03 => "Macronix",
        0x04 => "MRT (Media Reality)",
        0x05 => "MStar Semiconductor (MediaTek)",
        0x06 => "Myson Century",
        0x07 => "Philips Semiconductors (NXP)",
        0x08 => "PixelWorks",
        0x09 => "Realtek Semiconductor",
        0x0A => "Sage",
        0x0B => "Silicon Image (Lattice)",
        0x0C => "SmartASIC",
        0x0D => "STMicroelectronics",
        0x0E => "Topro",
        0x0F => "Trumpion",
        0x10 => "Welltrend",
        0x11 => "Samsung Electronics (S-LSI)",
        0x12 => "Novatek Microelectronics",
        0x13 => "STK",
        0x14 => "Silicon Optix",
        0x15 => "Texas Instruments",
        0x16 => "MediaTek Inc.",
        0x17 => "Analogix",
        _ => "Özel / Bilinmeyen Scaler IC",
    };
    if chip_hi > 0 && chip_hi != 0xFFFF {
        format!("{vendor} (ID: 0x{mfg_id:02X}, Çip Rev: 0x{chip_hi:04X})")
    } else {
        format!("{vendor} (ID: 0x{mfg_id:02X})")
    }
}

fn decode_vcp_panel_tech(cur: u32) -> Option<String> {
    match cur & 0xFF {
        0x01 => Some("CRT (Gölge Maskeli)".to_owned()),
        0x02 => Some("CRT (Aperture Grill)".to_owned()),
        0x03 => Some("LCD (Aktif Matris TFT)".to_owned()),
        0x04 => Some("LCOS".to_owned()),
        0x05 => Some("Plazma (PDP)".to_owned()),
        0x06 => Some("OLED (Organik LED)".to_owned()),
        0x07 => Some("EL (Elektrolüminesan)".to_owned()),
        0x08 => Some("MEM / Mikro-LED".to_owned()),
        _ => None,
    }
}

fn decode_vcp_color_preset(cur: u32) -> String {
    match cur & 0xFF {
        0x01 => "sRGB Standart (0x01)".to_owned(),
        0x02 => "Fabrika Doğal / Native (0x02)".to_owned(),
        0x03 => "4000K Çok Sıcak (0x03)".to_owned(),
        0x04 => "5000K Sıcak / Warm (0x04)".to_owned(),
        0x05 => "6500K Normal / D65 (0x05)".to_owned(),
        0x06 => "7500K Orta Soğuk (0x06)".to_owned(),
        0x07 => "8200K Soğuk (0x07)".to_owned(),
        0x08 => "9300K Soğuk / Cool (0x08)".to_owned(),
        0x09 => "10000K Çok Soğuk (0x09)".to_owned(),
        0x0A => "11500K (0x0A)".to_owned(),
        0x0B => "Kullanıcı Özel RGB / User (0x0B)".to_owned(),
        other => format!("Özel Renk Profili (0x{other:02X})"),
    }
}

fn decode_vcp_power_mode(cur: u32) -> Option<String> {
    match cur & 0xFF {
        0x01 => Some("Açık (DPM On)".to_owned()),
        0x02 => Some("Bekleme (Standby)".to_owned()),
        0x03 => Some("Askıda (Suspend)".to_owned()),
        0x04 => Some("Yazılımsal Kapalı (DPM Off)".to_owned()),
        0x05 => Some("Donanımsal Kapalı".to_owned()),
        _ => None,
    }
}

fn decode_vcp_display_mode(cur: u32) -> Option<String> {
    match cur & 0xFF {
        0x00 => Some("Standart / Kullanıcı Modu (0x00)".to_owned()),
        0x01 => Some("Üretkenlik / Ofis Modu (0x01)".to_owned()),
        0x02 => Some("Karışık / Dinamik Oyun Modu (0x02)".to_owned()),
        0x03 => Some("Sinema / Film Modu (0x03)".to_owned()),
        0x04 => Some("Özel Kullanıcı Modu (0x04)".to_owned()),
        0x05 => Some("Oyun / FPS Modu (0x05)".to_owned()),
        0x06 => Some("sRGB Kalibrasyon Modu (0x06)".to_owned()),
        other => Some(format!("Fabrika Görüntü Profili (0x{other:02X})")),
    }
}

/// Capabilities string içerisinden `key(val)` alanını çeker.
fn extract_cap_field<'a>(caps: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key}(");
    let start = caps.find(&needle)? + needle.len();
    let rest = &caps[start..];
    let mut depth = 1i32;
    for (idx, ch) in rest.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(rest[..idx].trim());
                }
            }
            _ => {}
        }
    }
    None
}

/// `vcp(... 60(0F 11 12 ) ...)` içindeki desteklenen fiziksel giriş portlarını çözümler.
fn parse_available_inputs_from_caps(caps: &str) -> Vec<String> {
    let Some(vcp_body) = extract_cap_field(caps, "vcp") else {
        return Vec::new();
    };
    let Some(in_body) = extract_cap_field(vcp_body, "60") else {
        return Vec::new();
    };
    in_body
        .split_whitespace()
        .filter_map(|tok| u32::from_str_radix(tok, 16).ok())
        .map(decode_vcp_input_source)
        .collect()
}

struct EnumCtx {
    target_gdi: String,
    found: Option<HMONITOR>,
}

unsafe extern "system" fn enum_proc(
    hmon: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let ctx = &mut *(data.0 as *mut EnumCtx);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmon, &mut info.monitorInfo).as_bool() {
        let name = utf16_slice_to_string(&info.szDevice);
        if name.eq_ignore_ascii_case(&ctx.target_gdi) {
            ctx.found = Some(hmon);
            return BOOL(0);
        }
    }
    BOOL(1)
}

pub fn find_hmonitor_by_gdi(gdi_name: &str) -> Option<HMONITOR> {
    if gdi_name.is_empty() {
        return None;
    }
    let mut ctx = EnumCtx {
        target_gdi: gdi_name.to_owned(),
        found: None,
    };
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(enum_proc),
            LPARAM(&mut ctx as *mut _ as isize),
        );
    }
    ctx.found
}

fn with_physical_monitor<F, R>(gdi_name: &str, f: F) -> Option<R>
where
    F: FnOnce(HANDLE, String) -> R,
{
    let hmon = find_hmonitor_by_gdi(gdi_name)?;
    unsafe {
        let mut count = 0u32;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_err() || count == 0 {
            return None;
        }
        let mut mons = vec![
            PHYSICAL_MONITOR {
                hPhysicalMonitor: HANDLE(std::ptr::null_mut()),
                szPhysicalMonitorDescription: [0; 128],
            };
            count as usize
        ];
        if GetPhysicalMonitorsFromHMONITOR(hmon, &mut mons).is_err() {
            return None;
        }
        let desc_arr = mons[0].szPhysicalMonitorDescription;
        let desc = utf16_slice_to_string(&desc_arr);
        let result = f(mons[0].hPhysicalMonitor, desc);
        let _ = DestroyPhysicalMonitors(&mons);
        Some(result)
    }
}

unsafe fn read_vcp(handle: HANDLE, code: u8) -> Option<(u32, u32)> {
    let mut vct = Default::default();
    let mut cur = 0u32;
    let mut max = 0u32;
    if GetVCPFeatureAndVCPFeatureReply(handle, code, Some(&mut vct), &mut cur, Some(&mut max)) != 0
    {
        Some((cur, max))
    } else {
        None
    }
}

/// Verilen GDI monitöründen (`\\.\DISPLAY1`) tüm DDC/CI, Scaler, VCP ve Capabilities verilerini okur.
pub fn query_ddc_info(gdi_name: &str) -> DdcCiInfo {
    with_physical_monitor(gdi_name, |handle, desc| {
        let mut info = DdcCiInfo {
            description: if desc.is_empty() { None } else { Some(desc) },
            ..Default::default()
        };

        unsafe {
            // MCCS Capabilities String (port haritası, WHQL, EEPROM, MCCS rev)
            let mut cap_len = 0u32;
            if GetCapabilitiesStringLength(handle, &mut cap_len) != 0
                && cap_len > 0
                && cap_len < 8192
            {
                let mut buf = vec![0u8; cap_len as usize];
                if CapabilitiesRequestAndCapabilitiesReply(handle, &mut buf) != 0 {
                    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
                    let caps = String::from_utf8_lossy(&buf[..end]).trim().to_owned();
                    if !caps.is_empty() {
                        info.supported = true;
                        info.available_inputs = parse_available_inputs_from_caps(&caps);
                        if let Some(whql) = extract_cap_field(&caps, "mswhql") {
                            info.whql_certified = Some(whql == "1" || whql.eq_ignore_ascii_case("yes"));
                        }
                        if let Some(eep) = extract_cap_field(&caps, "asset_eep") {
                            if let Ok(bytes) = u32::from_str_radix(eep, 16) {
                                info.eeprom_bytes = Some(bytes);
                            }
                        }
                        if let Some(ver) = extract_cap_field(&caps, "mccs_ver") {
                            info.mccs_version = Some(format!("MCCS {ver}"));
                        }
                        info.capabilities_raw = Some(caps);
                    }
                }
            }

            // VCP 0x60: Aktif giriş kaynağı
            if let Some((cur, _)) = read_vcp(handle, 0x60) {
                info.input_source = Some(decode_vcp_input_source(cur));
                info.supported = true;
            }

            // VCP 0xDF: VCP / MCCS sürümü (Capabilities'ten gelmediyse)
            if let Some((cur, _)) = read_vcp(handle, 0xDF) {
                if cur > 0 && info.mccs_version.is_none() {
                    let major = (cur >> 8) & 0xFF;
                    let minor = cur & 0xFF;
                    info.mccs_version = Some(format!("MCCS {major}.{minor}"));
                    info.supported = true;
                }
            }

            // VCP 0xC8: Scaler / Display Controller IC üreticisi
            if let Some((cur, _)) = read_vcp(handle, 0xC8) {
                if cur > 0 {
                    info.controller_mfg = Some(decode_vcp_controller(cur));
                    info.supported = true;
                }
            }

            // VCP 0xC9 (Firmware Level) & VCP 0xC6 (Application Enable Key)
            let fw = read_vcp(handle, 0xC9).map(|(c, _)| c);
            let app_key = read_vcp(handle, 0xC6).map(|(c, _)| c);
            match (fw, app_key) {
                (Some(f), Some(k)) if f > 0 => {
                    info.firmware_info = Some(format!(
                        "FW v{}.{} (0x{f:04X}) // AppKey 0x{k:04X}",
                        (f >> 8) & 0xFF,
                        f & 0xFF
                    ));
                }
                (Some(f), None) if f > 0 => {
                    info.firmware_info = Some(format!(
                        "FW v{}.{} (0x{f:04X})",
                        (f >> 8) & 0xFF,
                        f & 0xFF
                    ));
                }
                (_, Some(k)) if k > 0 => {
                    info.firmware_info =
                        Some(format!("Fabrika FW (Gizli) // Donanım AppKey: 0x{k:04X}"));
                }
                _ => {}
            }

            // VCP 0xB6: Panel teknolojisi
            if let Some((cur, _)) = read_vcp(handle, 0xB6) {
                info.panel_tech_vcp = decode_vcp_panel_tech(cur);
            }

            // VCP 0xAE: Canlı dikey frekans (0.01 Hz birim)
            if let Some((cur, _)) = read_vcp(handle, 0xAE) {
                if (1000..=100_000).contains(&cur) {
                    info.live_v_freq_hz = Some(cur as f32 / 100.0);
                }
            }

            // VCP 0xAC: Canlı yatay frekans
            if let Some((cur, _)) = read_vcp(handle, 0xAC) {
                if cur > 0 {
                    // Bazı scaler'lar Hz, bazıları 0.01/0.1 kHz döndürür
                    let khz = if cur > 10_000 {
                        cur as f32 / 1000.0
                    } else if cur > 1000 {
                        cur as f32 / 10.0
                    } else {
                        cur as f32
                    };
                    if (15.0..=900.0).contains(&khz) {
                        info.live_h_freq_khz = Some(khz);
                    }
                }
            }

            // VCP 0x14 & 0x16/0x18/0x1A: Renk sıcaklığı ve R/G/B donanım kazançları
            if let Some((cur, _)) = read_vcp(handle, 0x14) {
                info.color_preset = Some(decode_vcp_color_preset(cur));
            }
            if let (Some((r, _)), Some((g, _)), Some((b, _))) = (
                read_vcp(handle, 0x16),
                read_vcp(handle, 0x18),
                read_vcp(handle, 0x1A),
            ) {
                info.rgb_gain = Some((r, g, b));
            }

            // VCP 0x62: Kulaklık / hoparlör ses seviyesi
            if let Some((cur, max)) = read_vcp(handle, 0x62) {
                if max > 0 && max <= 255 {
                    info.audio_volume = Some((cur, max));
                }
            }

            // VCP 0xD6: DPMS Güç durumu & VCP 0xDC: Görüntü modu
            if let Some((cur, _)) = read_vcp(handle, 0xD6) {
                info.power_mode = decode_vcp_power_mode(cur);
            }
            if let Some((cur, _)) = read_vcp(handle, 0xDC) {
                info.display_mode_vcp = decode_vcp_display_mode(cur);
            }

            // VCP 0xC0: Toplam kullanım saati
            if let Some((cur, _)) = read_vcp(handle, 0xC0) {
                if cur < 500_000 {
                    info.usage_hours = Some(cur);
                    info.supported = true;
                }
            }
        }

        info
    })
    .unwrap_or_default()
}
