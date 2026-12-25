use std::collections::BTreeMap;
use std::mem::size_of;

use windows::core::{Interface, PCWSTR};
use windows::Win32::Devices::Display::{
    DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig,
    DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
    DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL, DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
    DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO,
    DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EXTERNAL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DVI,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HD15, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HDMI,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_OTHER,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_SDI, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SDR_WHITE_LEVEL,
    DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME,
    DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY, QDC_ONLY_ACTIVE_PATHS,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709, DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020,
    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P2020, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
    DXGI_COLOR_SPACE_RGB_STUDIO_G2084_NONE_P2020, DXGI_COLOR_SPACE_RGB_STUDIO_G22_NONE_P2020,
    DXGI_COLOR_SPACE_RGB_STUDIO_G22_NONE_P709, DXGI_COLOR_SPACE_TYPE,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_OUTPUT_DESC1, IDXGIFactory1, IDXGIOutput6,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW, DMDO_180, DMDO_270,
    DMDO_90, DMDO_DEFAULT, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE,
    KEY_READ, REG_VALUE_TYPE,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

use crate::ddc;
use crate::panel;
use crate::types::{
    compute_gamut_coverages, BandwidthInfo, Chromaticity, DisplayModeSummary, EdidInfo,
    HdrColorInfo, MonitorInfo,
};

fn utf16_slice_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a.max(1)
}

fn format_aspect_ratio(w: u32, h: u32) -> String {
    if w == 0 || h == 0 {
        return "—".to_owned();
    }
    let g = gcd(w, h);
    let rw = w / g;
    let rh = h / g;
    if rw <= 32 && rh <= 32 {
        format!("{rw}:{rh}")
    } else {
        format!("{:.2}:1", w as f32 / h as f32)
    }
}

fn technology_name(tech: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY) -> &'static str {
    match tech {
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HDMI => "HDMI",
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EXTERNAL => "DisplayPort",
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED => "Embedded DisplayPort (eDP)",
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DVI => "DVI",
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HD15 => "VGA (HD15)",
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL => "Dahili Ekran",
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_SDI => "SDI",
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_OTHER => "Diğer",
        _ => "Bilinmiyor",
    }
}

fn describe_color_space(cs: DXGI_COLOR_SPACE_TYPE) -> String {
    match cs {
        DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709 => "RGB Full G2.2 (sRGB / Rec.709)".to_owned(),
        DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709 => "RGB Full Linear (scRGB / Rec.709)".to_owned(),
        DXGI_COLOR_SPACE_RGB_STUDIO_G22_NONE_P709 => "RGB Studio G2.2 (Rec.709)".to_owned(),
        DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020 => "RGB Full PQ (HDR10 / Rec.2020)".to_owned(),
        DXGI_COLOR_SPACE_RGB_STUDIO_G2084_NONE_P2020 => {
            "RGB Studio PQ (HDR10 / Rec.2020)".to_owned()
        }
        DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P2020 => "RGB Full G2.2 (Rec.2020)".to_owned(),
        DXGI_COLOR_SPACE_RGB_STUDIO_G22_NONE_P2020 => "RGB Studio G2.2 (Rec.2020)".to_owned(),
        other => format!("DXGI ColorSpace ({})", other.0),
    }
}

fn find_adapter_name(gdi_name: &str) -> String {
    let mut index = 0u32;
    loop {
        let mut device = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        let ok = unsafe { EnumDisplayDevicesW(PCWSTR::null(), index, &mut device, 0) };
        if !ok.as_bool() {
            break;
        }
        let dev_name = utf16_slice_to_string(&device.DeviceName);
        if dev_name.eq_ignore_ascii_case(gdi_name) {
            return utf16_slice_to_string(&device.DeviceString);
        }
        index += 1;
    }
    "Bilinmiyor".to_string()
}

fn enumerate_supported_modes(gdi_wide: &[u16]) -> (Vec<DisplayModeSummary>, u32) {
    let mut map: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
    let mut max_hz = 0u32;
    let mut idx = 0u32;

    loop {
        let mut dm = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        let ok = unsafe {
            EnumDisplaySettingsW(
                PCWSTR(gdi_wide.as_ptr()),
                ENUM_DISPLAY_SETTINGS_MODE(idx),
                &mut dm,
            )
        };
        if !ok.as_bool() {
            break;
        }
        if dm.dmPelsWidth >= 640 && dm.dmPelsHeight >= 480 && dm.dmBitsPerPel >= 32 {
            let entry = map.entry((dm.dmPelsWidth, dm.dmPelsHeight)).or_default();
            if dm.dmDisplayFrequency > 0 && !entry.contains(&dm.dmDisplayFrequency) {
                entry.push(dm.dmDisplayFrequency);
                if dm.dmDisplayFrequency > max_hz {
                    max_hz = dm.dmDisplayFrequency;
                }
            }
        }
        idx += 1;
        if idx > 2048 {
            break;
        }
    }

    let mut list: Vec<DisplayModeSummary> = map
        .into_iter()
        .map(|((w, h), mut hz)| {
            hz.sort_unstable_by(|a, b| b.cmp(a));
            DisplayModeSummary {
                width: w,
                height: h,
                refresh_rates: hz,
            }
        })
        .collect();
    // En yüksek çözünürlük en üstte
    list.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));
    (list, max_hz)
}

fn query_dxgi_output_desc1(gdi_name: &str) -> Option<DXGI_OUTPUT_DESC1> {
    if gdi_name.is_empty() {
        return None;
    }
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut adapter_idx = 0u32;
        while let Ok(adapter) = factory.EnumAdapters1(adapter_idx) {
            let mut out_idx = 0u32;
            while let Ok(output) = adapter.EnumOutputs(out_idx) {
                if let Ok(output6) = output.cast::<IDXGIOutput6>() {
                    if let Ok(desc1) = output6.GetDesc1() {
                        let dev = utf16_slice_to_string(&desc1.DeviceName);
                        if dev.eq_ignore_ascii_case(gdi_name) {
                            return Some(desc1);
                        }
                    }
                }
                out_idx += 1;
            }
            adapter_idx += 1;
        }
    }
    None
}

fn query_hdr_color_info(
    path: &DISPLAYCONFIG_PATH_INFO,
    gdi_name: &str,
    edid_chrom: Option<&Chromaticity>,
) -> HdrColorInfo {
    let mut hdr = HdrColorInfo {
        color_encoding: "RGB".to_owned(),
        bits_per_channel: 8,
        color_space: "RGB Full G2.2 (sRGB / Rec.709)".to_owned(),
        ..Default::default()
    };

    // 1. DisplayConfig Advanced Color Info (HDR support, enabled, bit depth, encoding)
    let mut adv = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO::default();
    adv.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO;
    adv.header.size = size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32;
    adv.header.adapterId = path.targetInfo.adapterId;
    adv.header.id = path.targetInfo.id;

    if unsafe { DisplayConfigGetDeviceInfo(&mut adv.header) } == 0 {
        let bits = unsafe { adv.Anonymous.value };
        hdr.hdr_supported = (bits & 0x01) != 0;
        hdr.hdr_enabled = (bits & 0x02) != 0;
        hdr.wide_color_enforced = (bits & 0x04) != 0;
        hdr.force_disabled = (bits & 0x08) != 0;
        if adv.bitsPerColorChannel > 0 {
            hdr.bits_per_channel = adv.bitsPerColorChannel;
        }
        hdr.color_encoding = match adv.colorEncoding.0 {
            0 => "RGB".to_owned(),
            1 => "YCbCr 4:4:4".to_owned(),
            2 => "YCbCr 4:2:2".to_owned(),
            3 => "YCbCr 4:2:0".to_owned(),
            4 => "Intensity".to_owned(),
            other => format!("Kod {other}"),
        };
    }

    // 2. DisplayConfig SDR White Level (Windows HDR slider in nits)
    let mut sdr = DISPLAYCONFIG_SDR_WHITE_LEVEL::default();
    sdr.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL;
    sdr.header.size = size_of::<DISPLAYCONFIG_SDR_WHITE_LEVEL>() as u32;
    sdr.header.adapterId = path.targetInfo.adapterId;
    sdr.header.id = path.targetInfo.id;

    if unsafe { DisplayConfigGetDeviceInfo(&mut sdr.header) } == 0 && sdr.SDRWhiteLevel > 0 {
        hdr.sdr_white_level_nits = Some((sdr.SDRWhiteLevel as f32 / 1000.0) * 80.0);
    }

    // 3. DXGI 1.6 Output6 Desc1 (Color space, active wire bpc, luminance & CIE 1931 gamut)
    if let Some(desc1) = query_dxgi_output_desc1(gdi_name) {
        if desc1.BitsPerColor > 0 {
            hdr.bits_per_channel = desc1.BitsPerColor;
        }
        hdr.color_space = describe_color_space(desc1.ColorSpace);
        if desc1.MaxLuminance > 0.0 {
            hdr.max_luminance_nits = Some(desc1.MaxLuminance);
        }
        if desc1.MaxFullFrameLuminance > 0.0 {
            hdr.max_full_frame_nits = Some(desc1.MaxFullFrameLuminance);
        }
        if desc1.MinLuminance >= 0.0 && desc1.MaxLuminance > 0.0 {
            hdr.min_luminance_nits = Some(desc1.MinLuminance);
        }

        let rx = desc1.RedPrimary[0];
        let ry = desc1.RedPrimary[1];
        let gx = desc1.GreenPrimary[0];
        let gy = desc1.GreenPrimary[1];
        let bx = desc1.BluePrimary[0];
        let by = desc1.BluePrimary[1];
        let wx = desc1.WhitePoint[0];
        let wy = desc1.WhitePoint[1];

        if rx > 0.0 && gy > 0.0 && bx > 0.0 {
            let (srgb_pct, p3_pct, adobe_pct) = compute_gamut_coverages(rx, ry, gx, gy, bx, by);
            hdr.chromaticity = Some(Chromaticity {
                rx,
                ry,
                gx,
                gy,
                bx,
                by,
                wx,
                wy,
                srgb_coverage_pct: srgb_pct,
                dci_p3_coverage_pct: p3_pct,
                adobe_rgb_coverage_pct: adobe_pct,
                source: "DXGI 1.6".to_owned(),
            });
        }
    }

    if hdr.chromaticity.is_none() {
        hdr.chromaticity = edid_chrom.cloned();
    }

    hdr
}

fn query_dpi_for_gdi(gdi_name: &str) -> (u32, u32) {
    if let Some(hmon) = ddc::find_hmonitor_by_gdi(gdi_name) {
        let mut dpi_x = 96u32;
        let mut dpi_y = 96u32;
        if unsafe { GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }.is_ok()
            && dpi_x > 0
        {
            let pct = ((dpi_x as f32 / 96.0) * 100.0).round() as u32;
            return (dpi_x, pct);
        }
    }
    (96, 100)
}

fn parse_instance_id_from_device_path(device_path: &str) -> Option<String> {
    let trimmed = device_path
        .strip_prefix(r"\\?\")
        .or_else(|| device_path.strip_prefix(r"\\.\"))
        .unwrap_or(device_path);
    let parts: Vec<&str> = trimmed.split('#').collect();
    if parts.len() >= 3 {
        Some(format!("{}\\{}\\{}", parts[0], parts[1], parts[2]))
    } else {
        None
    }
}

fn read_registry_binary(root: HKEY, subkey: &str, value_name: &str) -> Option<Vec<u8>> {
    let subkey_w = to_wide_null(subkey);
    let mut hkey = HKEY::default();
    if unsafe { RegOpenKeyExW(root, PCWSTR(subkey_w.as_ptr()), 0, KEY_READ, &mut hkey) }.is_err() {
        return None;
    }

    let val_w = to_wide_null(value_name);
    let mut reg_type = REG_VALUE_TYPE::default();
    let mut data_len = 0u32;

    let size_res = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            Some(&mut reg_type),
            None,
            Some(&mut data_len),
        )
    };
    if size_res.is_err() || data_len == 0 {
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        return None;
    }

    let mut buf = vec![0u8; data_len as usize];
    let read_res = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            Some(&mut reg_type),
            Some(buf.as_mut_ptr()),
            Some(&mut data_len),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }

    if read_res.is_ok() {
        buf.truncate(data_len as usize);
        Some(buf)
    } else {
        None
    }
}

fn enumerate_subkeys(root: HKEY, subkey: &str) -> Vec<String> {
    let mut out = Vec::new();
    let subkey_w = to_wide_null(subkey);
    let mut hkey = HKEY::default();
    if unsafe { RegOpenKeyExW(root, PCWSTR(subkey_w.as_ptr()), 0, KEY_READ, &mut hkey) }.is_err() {
        return out;
    }

    let mut idx = 0u32;
    let mut name_buf = [0u16; 256];
    loop {
        let mut name_len = name_buf.len() as u32;
        let res = unsafe {
            RegEnumKeyExW(
                hkey,
                idx,
                windows::core::PWSTR(name_buf.as_mut_ptr()),
                &mut name_len,
                None,
                windows::core::PWSTR::null(),
                None,
                None,
            )
        };
        if res.is_err() {
            break;
        }
        out.push(String::from_utf16_lossy(&name_buf[..name_len as usize]));
        idx += 1;
    }

    unsafe {
        let _ = RegCloseKey(hkey);
    }
    out
}

fn read_edid_bytes(
    instance_id: &str,
    expected_mfg_id: u16,
    expected_prod_code: u16,
) -> Option<Vec<u8>> {
    if !instance_id.is_empty() {
        let key_path = format!("SYSTEM\\CurrentControlSet\\Enum\\{instance_id}\\Device Parameters");
        if let Some(bytes) = read_registry_binary(HKEY_LOCAL_MACHINE, &key_path, "EDID") {
            if bytes.len() >= 128 {
                return Some(bytes);
            }
        }
    }

    let base = r"SYSTEM\CurrentControlSet\Enum\DISPLAY";
    for model_key in enumerate_subkeys(HKEY_LOCAL_MACHINE, base) {
        let model_path = format!("{base}\\{model_key}");
        for inst_key in enumerate_subkeys(HKEY_LOCAL_MACHINE, &model_path) {
            let dp_path = format!("{model_path}\\{inst_key}\\Device Parameters");
            if let Some(bytes) = read_registry_binary(HKEY_LOCAL_MACHINE, &dp_path, "EDID") {
                if bytes.len() >= 128 {
                    let mfg = u16::from_le_bytes([bytes[8], bytes[9]]);
                    let prod = u16::from_le_bytes([bytes[10], bytes[11]]);
                    if (expected_mfg_id == 0 && expected_prod_code == 0)
                        || (mfg == expected_mfg_id && prod == expected_prod_code)
                    {
                        return Some(bytes);
                    }
                }
            }
        }
    }

    None
}

fn decode_pnp_manufacturer(b8: u8, b9: u8) -> String {
    let raw = u16::from_be_bytes([b8, b9]);
    let c1 = ((raw >> 10) & 0x1F) as u8;
    let c2 = ((raw >> 5) & 0x1F) as u8;
    let c3 = (raw & 0x1F) as u8;
    let to_char = |v: u8| -> char {
        if (1..=26).contains(&v) {
            (b'A' + v - 1) as char
        } else {
            '?'
        }
    };
    format!("{}{}{}", to_char(c1), to_char(c2), to_char(c3))
}

fn parse_edid_chromaticity(b: &[u8]) -> Option<Chromaticity> {
    if b.len() < 35 {
        return None;
    }
    let rx_10 = ((b[27] as u16) << 2) | (((b[25] >> 6) & 0x03) as u16);
    let ry_10 = ((b[28] as u16) << 2) | (((b[25] >> 4) & 0x03) as u16);
    let gx_10 = ((b[29] as u16) << 2) | (((b[25] >> 2) & 0x03) as u16);
    let gy_10 = ((b[30] as u16) << 2) | ((b[25] & 0x03) as u16);
    let bx_10 = ((b[31] as u16) << 2) | (((b[26] >> 6) & 0x03) as u16);
    let by_10 = ((b[32] as u16) << 2) | (((b[26] >> 4) & 0x03) as u16);
    let wx_10 = ((b[33] as u16) << 2) | (((b[26] >> 2) & 0x03) as u16);
    let wy_10 = ((b[34] as u16) << 2) | ((b[26] & 0x03) as u16);

    let rx = rx_10 as f32 / 1024.0;
    let ry = ry_10 as f32 / 1024.0;
    let gx = gx_10 as f32 / 1024.0;
    let gy = gy_10 as f32 / 1024.0;
    let bx = bx_10 as f32 / 1024.0;
    let by = by_10 as f32 / 1024.0;
    let wx = wx_10 as f32 / 1024.0;
    let wy = wy_10 as f32 / 1024.0;

    if rx <= 0.0 || gy <= 0.0 || bx <= 0.0 {
        return None;
    }

    let (srgb_pct, p3_pct, adobe_pct) = compute_gamut_coverages(rx, ry, gx, gy, bx, by);
    Some(Chromaticity {
        rx,
        ry,
        gx,
        gy,
        bx,
        by,
        wx,
        wy,
        srgb_coverage_pct: srgb_pct,
        dci_p3_coverage_pct: p3_pct,
        adobe_rgb_coverage_pct: adobe_pct,
        source: "EDID 10-bit".to_owned(),
    })
}

fn parse_edid_ascii_descriptor(slice: &[u8]) -> Option<String> {
    let end = slice
        .iter()
        .position(|&b| b == 0x0A || b == 0x00)
        .unwrap_or(slice.len());
    let s: String = slice[..end]
        .iter()
        .map(|&b| if (0x20..=0x7E).contains(&b) { b as char } else { ' ' })
        .collect();
    let trimmed = s.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn parse_cta861_summary(raw: &[u8]) -> (Option<String>, bool, bool) {
    let ext_count = raw.len() / 128;
    if ext_count < 2 {
        return (None, false, false);
    }

    let mut parts: Vec<String> = Vec::new();
    let mut any_vrr = false;
    let mut any_hdr = false;

    for block_idx in 1..ext_count {
        let block = &raw[block_idx * 128..(block_idx + 1) * 128];
        let tag = block[0];
        if tag == 0x02 {
            let rev = block[1];
            let dtd_offset = block[2] as usize;
            let flags = block[3];

            let mut features: Vec<String> = Vec::new();
            if (flags & 0x40) != 0 {
                features.push("Ses".to_string());
            }
            if (flags & 0x20) != 0 {
                features.push("YCbCr4:4:4".to_string());
            }
            if (flags & 0x10) != 0 {
                features.push("YCbCr4:2:2".to_string());
            }

            let mut has_hdmi = false;
            let mut has_hdmi2 = false;
            let mut has_hdr = false;
            let mut has_vrr = false;

            if dtd_offset > 4 && dtd_offset <= 127 {
                let mut pos = 4usize;
                while pos < dtd_offset {
                    let header = block[pos];
                    let block_tag = (header >> 5) & 0x07;
                    let block_len = (header & 0x1F) as usize;
                    let data_start = pos + 1;
                    let data_end = (data_start + block_len).min(dtd_offset);
                    let data = &block[data_start..data_end];

                    match block_tag {
                        3 if data.len() >= 3 => {
                            let oui = (data[0], data[1], data[2]);
                            match oui {
                                (0x03, 0x0C, 0x00) => has_hdmi = true,
                                (0xD8, 0x5D, 0xC4) => has_hdmi2 = true,
                                (0x1A, 0x00, 0x00) => has_vrr = true,
                                _ => {}
                            }
                        }
                        7 if !data.is_empty() => {
                            if data[0] == 0x06 {
                                has_hdr = true;
                            }
                        }
                        _ => {}
                    }

                    pos = data_start + block_len;
                }
            }

            if has_hdmi2 {
                features.push("HDMI 2.0/2.1 Forum".to_string());
            } else if has_hdmi {
                features.push("HDMI".to_string());
            }
            if has_hdr {
                any_hdr = true;
                features.push("HDR Statik Metadata".to_string());
            }
            if has_vrr {
                any_vrr = true;
                features.push("FreeSync/VRR".to_string());
            }

            let mut summary = format!("CTA-861 Rev {rev}");
            if !features.is_empty() {
                summary.push_str(" (");
                summary.push_str(&features.join(", "));
                summary.push(')');
            }
            parts.push(summary);
        } else if tag == 0x70 {
            let rev = block[1];
            parts.push(format!("DisplayID v{}.{}", rev >> 4, rev & 0x0F));
        }
    }

    let summary = if parts.is_empty() {
        None
    } else {
        Some(parts.join(" | "))
    };
    (summary, any_vrr, any_hdr)
}

pub fn parse_edid(raw: Vec<u8>) -> Option<EdidInfo> {
    if raw.len() < 128 {
        return None;
    }

    let b = &raw[..128];
    let checksum_valid = b.iter().fold(0u8, |acc, &x| acc.wrapping_add(x)) == 0;

    let manufacturer_id = decode_pnp_manufacturer(b[8], b[9]);
    let product_code_dec = u16::from_le_bytes([b[10], b[11]]);
    let product_code_hex = format!("0x{product_code_dec:04X}");
    let serial_number_u32 = u32::from_le_bytes([b[12], b[13], b[14], b[15]]);
    let manufacture_week = b[16];
    let manufacture_year = 1990u16 + (b[17] as u16);
    let edid_version = format!("{}.{}", b[18], b[19]);

    let input_byte = b[20];
    let (video_input_type, color_bit_depth) = if (input_byte & 0x80) != 0 {
        let iface = match input_byte & 0x0F {
            1 => "Digital (DVI)",
            2 => "Digital (HDMI-a)",
            3 => "Digital (HDMI-b)",
            4 => "Digital (MDDI)",
            5 => "Digital (DisplayPort)",
            _ => "Digital",
        };
        let depth = match (input_byte >> 4) & 0x07 {
            1 => "6-bit",
            2 => "8-bit",
            3 => "10-bit",
            4 => "12-bit",
            5 => "14-bit",
            6 => "16-bit",
            _ => "Tanımsız",
        };
        (iface.to_string(), depth.to_string())
    } else {
        ("Analog".to_string(), "Analog".to_string())
    };

    let physical_width_cm = b[21];
    let physical_height_cm = b[22];
    let diagonal_inches = if physical_width_cm > 0 && physical_height_cm > 0 {
        ((physical_width_cm as f32).hypot(physical_height_cm as f32)) / 2.54
    } else {
        0.0
    };

    let gamma = if b[23] == 0xFF {
        None
    } else {
        Some((b[23] as f32 + 100.0) / 100.0)
    };

    let chromaticity = parse_edid_chromaticity(b);

    let mut serial_string: Option<String> = None;
    let mut monitor_name: Option<String> = None;
    let mut alphanumeric_data_0xfe: Option<String> = None;
    let mut preferred_timing: Option<String> = None;
    let mut range_limits: Option<String> = None;
    let mut max_pclk_mhz: Option<u32> = None;

    for desc_idx in 0..4 {
        let offset = 54 + desc_idx * 18;
        let d = &b[offset..offset + 18];

        if d[0] == 0 && d[1] == 0 {
            match d[3] {
                0xFC if monitor_name.is_none() => {
                    monitor_name = parse_edid_ascii_descriptor(&d[5..18]);
                }
                0xFF if serial_string.is_none() => {
                    serial_string = parse_edid_ascii_descriptor(&d[5..18]);
                }
                0xFE if alphanumeric_data_0xfe.is_none() => {
                    alphanumeric_data_0xfe = parse_edid_ascii_descriptor(&d[5..18]);
                }
                0xFD if range_limits.is_none() => {
                    let off_flags = d[4];
                    let min_v = (d[5] as u16) + if (off_flags & 0x01) != 0 { 255 } else { 0 };
                    let max_v = (d[6] as u16) + if (off_flags & 0x02) != 0 { 255 } else { 0 };
                    let min_h = (d[7] as u16) + if (off_flags & 0x04) != 0 { 255 } else { 0 };
                    let max_h = (d[8] as u16) + if (off_flags & 0x08) != 0 { 255 } else { 0 };
                    let pclk = (d[9] as u32) * 10;
                    if pclk > 0 && d[9] != 0xFF {
                        max_pclk_mhz = Some(pclk);
                        range_limits = Some(format!(
                            "V: {min_v}-{max_v} Hz | H: {min_h}-{max_h} kHz | Max PCLK: {pclk} MHz"
                        ));
                    } else {
                        range_limits = Some(format!("V: {min_v}-{max_v} Hz | H: {min_h}-{max_h} kHz"));
                    }
                }
                _ => {}
            }
        } else if preferred_timing.is_none() {
            let pclk_10khz = u16::from_le_bytes([d[0], d[1]]) as u32;
            let h_active = (d[2] as u32) | (((d[4] as u32) & 0xF0) << 4);
            let h_blank = (d[3] as u32) | (((d[4] as u32) & 0x0F) << 8);
            let v_active = (d[5] as u32) | (((d[7] as u32) & 0xF0) << 4);
            let v_blank = (d[6] as u32) | (((d[7] as u32) & 0x0F) << 8);

            let h_total = h_active + h_blank;
            let v_total = v_active + v_blank;
            if h_active > 0 && v_active > 0 && h_total > 0 && v_total > 0 && pclk_10khz > 0 {
                let hz = (pclk_10khz as f64 * 10_000.0) / (h_total as f64 * v_total as f64);
                let pclk_mhz = pclk_10khz as f64 / 100.0;
                preferred_timing = Some(format!(
                    "{h_active}x{v_active} @ {hz:.1} Hz ({pclk_mhz:.2} MHz)"
                ));
            }
        }
    }

    let extension_blocks = b[126];
    let (cta_audio_video_summary, vrr_supported, hdr_metadata_present) = parse_cta861_summary(&raw);

    Some(EdidInfo {
        manufacturer_id,
        product_code_hex,
        product_code_dec,
        serial_number_u32,
        serial_string,
        monitor_name,
        alphanumeric_data_0xfe,
        manufacture_year,
        manufacture_week,
        edid_version,
        video_input_type,
        color_bit_depth,
        physical_width_cm,
        physical_height_cm,
        diagonal_inches,
        gamma,
        preferred_timing,
        range_limits,
        max_pclk_mhz,
        extension_blocks,
        checksum_valid,
        raw_bytes: raw,
        cta_audio_video_summary,
        chromaticity,
        vrr_supported,
        hdr_metadata_present,
    })
}

fn extract_target_signal(
    path: &DISPLAYCONFIG_PATH_INFO,
    modes: &[DISPLAYCONFIG_MODE_INFO],
) -> Option<(u64, u32, u32)> {
    let idx = unsafe { path.targetInfo.Anonymous.modeInfoIdx } as usize;
    let mode = modes.get(idx)?;
    // DISPLAYCONFIG_MODE_INFO_TYPE_TARGET == 2
    if mode.infoType.0 != 2 {
        return None;
    }
    let sig = unsafe { mode.Anonymous.targetMode.targetVideoSignalInfo };
    if sig.pixelRate > 0 {
        Some((sig.pixelRate, sig.totalSize.cx, sig.totalSize.cy))
    } else {
        None
    }
}

fn compute_bandwidth_info(
    connector: &str,
    width: u32,
    height: u32,
    refresh_hz: u32,
    max_refresh_hz: u32,
    hdr: &HdrColorInfo,
    edid_max_pclk_mhz: Option<u32>,
    hw_signal: Option<(u64, u32, u32)>,
) -> BandwidthInfo {
    let bpc = (hdr.bits_per_channel.max(8)) as f64;
    let chroma_mult = if hdr.color_encoding.contains("4:2:0") {
        1.5
    } else if hdr.color_encoding.contains("4:2:2") {
        2.0
    } else {
        3.0 // RGB veya YCbCr 4:4:4
    };
    let effective_bpp = bpc * chroma_mult;

    let active_pixels_per_sec = (width as f64) * (height as f64) * (refresh_hz as f64);
    let active_payload_gbps = (active_pixels_per_sec * effective_bpp) / 1_000_000_000.0;

    let (pixel_rate_hz, pixel_clock_exact, h_total, v_total) = match hw_signal {
        Some((rate_hz, ht, vt)) if rate_hz > 1_000_000 => (rate_hz as f64, true, ht, vt),
        _ => {
            // CVT-RBv2 yaklaşık blanking (%13.5 ek yük)
            let est_hz = active_pixels_per_sec * 1.135;
            (est_hz, false, 0, 0)
        }
    };

    let pixel_clock_mhz = pixel_rate_hz / 1_000_000.0;
    let wire_video_gbps = (pixel_rate_hz * effective_bpp) / 1_000_000_000.0;

    let edid_max_8bit_gbps = edid_max_pclk_mhz.map(|m| (m as f64 * 24.0) / 1000.0);
    let edid_max_10bit_gbps = edid_max_pclk_mhz.map(|m| (m as f64 * 30.0) / 1000.0);

    // Bağlantı standardı ve maksimum tavan kapasitesi
    let conn_upper = connector.to_ascii_uppercase();
    let (link_standard_estimate, link_max_net_gbps, link_max_gross_gbps, coding_overhead) =
        if conn_upper.contains("DISPLAYPORT") || conn_upper.contains("EDP") {
            if wire_video_gbps > 25.92 {
                ("DisplayPort 2.1 (UHBR10 4×10G)", 38.69, 40.00, 132.0 / 128.0)
            } else if wire_video_gbps > 17.28 || edid_max_pclk_mhz.unwrap_or(0) > 720 {
                ("DisplayPort 1.4 (HBR3 4×8.1G)", 25.92, 32.40, 1.25)
            } else if wire_video_gbps > 8.64 || edid_max_pclk_mhz.unwrap_or(0) >= 360 {
                ("DisplayPort 1.2a / 1.4 (HBR2 4×5.4G)", 17.28, 21.60, 1.25)
            } else {
                ("DisplayPort 1.1 (HBR 4×2.7G)", 8.64, 10.80, 1.25)
            }
        } else if conn_upper.contains("HDMI") {
            if wire_video_gbps > 14.40 || edid_max_pclk_mhz.unwrap_or(0) > 620 {
                ("HDMI 2.1 FRL (4×12G)", 42.67, 48.00, 18.0 / 16.0)
            } else if wire_video_gbps > 8.16 || edid_max_pclk_mhz.unwrap_or(0) > 340 {
                ("HDMI 2.0b TMDS (3×6G)", 14.40, 18.00, 1.25)
            } else {
                ("HDMI 1.4 TMDS (3×3.4G)", 8.16, 10.20, 1.25)
            }
        } else if conn_upper.contains("DVI") {
            ("Dual-Link DVI", 7.92, 9.90, 1.25)
        } else {
            ("Dijital Video Hattı", 17.28_f64.max(wire_video_gbps), 21.60_f64.max(wire_video_gbps * 1.25), 1.25)
        };

    let gross_line_gbps = wire_video_gbps * coding_overhead;
    let link_utilization_pct = if link_max_net_gbps > 0.0 {
        ((wire_video_gbps / link_max_net_gbps) * 100.0).clamp(0.0, 100.0) as f32
    } else {
        0.0
    };

    // Sıkıştırmasız (DSC'siz) etkin piksel hızı tavanı: hem hat kapasitesi hem EDID Max PCLK dikkate alınır
    let calc_max_hz = |w: u32, h: u32, bits_per_pix: f64| -> u32 {
        let max_pclk_by_link_hz = (link_max_net_gbps * 1_000_000_000.0) / bits_per_pix;
        let max_pclk_hz = if let Some(edid_mhz) = edid_max_pclk_mhz {
            max_pclk_by_link_hz.min((edid_mhz as f64) * 1_000_000.0)
        } else {
            max_pclk_by_link_hz
        };
        // CVT-RBv2 ~%12.5 blanking payı ile ulaşılabilir maksimum yenileme hızı
        let total_pixels_per_frame = (w as f64) * (h as f64) * 1.125;
        (max_pclk_hz / total_pixels_per_frame).floor() as u32
    };

    let cap_1080_8 = calc_max_hz(1920, 1080, 24.0);
    let cap_1080_10 = calc_max_hz(1920, 1080, 30.0);
    let cap_1440_8 = calc_max_hz(2560, 1440, 24.0);
    let cap_1440_10 = calc_max_hz(2560, 1440, 30.0);
    let cap_4k_8 = calc_max_hz(3840, 2160, 24.0);
    let cap_4k_10 = calc_max_hz(3840, 2160, 30.0);

    let max_capability_notes = vec![
        (
            "1080P (1920×1080)".to_owned(),
            format!(
                "Bant karşılığı — 8-bit: ~{cap_1080_8} Hz · 10-bit: ~{cap_1080_10} Hz (Panel Maks: {} Hz)",
                max_refresh_hz.max(refresh_hz)
            ),
        ),
        (
            "1440P (2560×1440)".to_owned(),
            format!("Bant karşılığı — 8-bit: ~{cap_1440_8} Hz  //  10-bit HDR: ~{cap_1440_10} Hz"),
        ),
        (
            "4K UHD (3840×2160)".to_owned(),
            format!("Bant karşılığı — 8-bit: ~{cap_4k_8} Hz  //  10-bit HDR: ~{cap_4k_10} Hz"),
        ),
        (
            "8K UHD (7680×4320)".to_owned(),
            if link_max_net_gbps >= 32.0 {
                "DSC sıkıştırma ile 60 Hz HDR taşınabilir".to_owned()
            } else {
                format!("{:.2} Gbps hat sınırı sıkıştırmasız 8K için yetersiz (DSC / HDMI 2.1 gerekir)", link_max_net_gbps)
            },
        ),
    ];

    BandwidthInfo {
        pixel_clock_mhz,
        pixel_clock_exact,
        h_total,
        v_total,
        effective_bpp,
        active_payload_gbps,
        wire_video_gbps,
        gross_line_gbps,
        edid_max_pclk_mhz,
        edid_max_8bit_gbps,
        edid_max_10bit_gbps,
        link_standard_estimate: link_standard_estimate.to_owned(),
        link_max_net_gbps,
        link_max_gross_gbps,
        link_utilization_pct,
        max_capability_notes,
    }
}

pub fn collect_monitors() -> Vec<MonitorInfo> {
    let mut path_count = 0u32;
    let mut mode_count = 0u32;
    if unsafe {
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count)
    }
    .is_err()
    {
        return Vec::new();
    }

    let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
    let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];

    if unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            None,
        )
    }
    .is_err()
    {
        return Vec::new();
    }

    let mut result = Vec::with_capacity(path_count as usize);

    for (i, path) in paths.iter().take(path_count as usize).enumerate() {
        let mut target_name = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
        target_name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
        target_name.header.size = size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
        target_name.header.adapterId = path.targetInfo.adapterId;
        target_name.header.id = path.targetInfo.id;

        let target_ok = unsafe { DisplayConfigGetDeviceInfo(&mut target_name.header) } == 0;

        let mut source_name = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
        source_name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
        source_name.header.size = size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
        source_name.header.adapterId = path.sourceInfo.adapterId;
        source_name.header.id = path.sourceInfo.id;

        let source_ok = unsafe { DisplayConfigGetDeviceInfo(&mut source_name.header) } == 0;

        let friendly_name = if target_ok {
            let s = utf16_slice_to_string(&target_name.monitorFriendlyDeviceName);
            if s.is_empty() {
                "İsimsiz Monitör".to_string()
            } else {
                s
            }
        } else {
            "Okunamadı".to_string()
        };

        let connector = if target_ok {
            technology_name(target_name.outputTechnology).to_string()
        } else {
            "Bilinmiyor".to_string()
        };

        let device_path = if target_ok {
            utf16_slice_to_string(&target_name.monitorDevicePath)
        } else {
            String::new()
        };

        let instance_id = parse_instance_id_from_device_path(&device_path).unwrap_or_default();

        let gdi_name = if source_ok {
            utf16_slice_to_string(&source_name.viewGdiDeviceName)
        } else {
            String::new()
        };

        let adapter_name = if !gdi_name.is_empty() {
            find_adapter_name(&gdi_name)
        } else {
            "Bilinmiyor".to_string()
        };

        let mut width = 0u32;
        let mut height = 0u32;
        let mut refresh_hz = 0u32;
        let mut bits_per_pixel = 0u32;
        let mut orientation = "Yatay (0°)".to_owned();
        let mut supported_modes = Vec::new();
        let mut max_refresh_hz = 0u32;

        if source_ok {
            let mut dm = DEVMODEW {
                dmSize: size_of::<DEVMODEW>() as u16,
                ..Default::default()
            };
            let ok = unsafe {
                EnumDisplaySettingsW(
                    PCWSTR(source_name.viewGdiDeviceName.as_ptr()),
                    ENUM_CURRENT_SETTINGS,
                    &mut dm,
                )
            };
            if ok.as_bool() {
                width = dm.dmPelsWidth;
                height = dm.dmPelsHeight;
                refresh_hz = dm.dmDisplayFrequency;
                bits_per_pixel = dm.dmBitsPerPel;
                let orient = unsafe { dm.Anonymous1.Anonymous2.dmDisplayOrientation };
                orientation = match orient {
                    DMDO_DEFAULT => "Yatay (0°)".to_owned(),
                    DMDO_90 => "Dikey (90°)".to_owned(),
                    DMDO_180 => "Ters Yatay (180°)".to_owned(),
                    DMDO_270 => "Ters Dikey (270°)".to_owned(),
                    _ => "Yatay (0°)".to_owned(),
                };
            }
            let (modes_list, max_hz) = enumerate_supported_modes(&source_name.viewGdiDeviceName);
            supported_modes = modes_list;
            max_refresh_hz = max_hz.max(refresh_hz);
        }

        let edid = if target_ok {
            read_edid_bytes(
                &instance_id,
                target_name.edidManufactureId,
                target_name.edidProductCodeId,
            )
            .and_then(parse_edid)
        } else {
            None
        };

        let (ppi, pixel_pitch_mm) = if let Some(ref e) = edid {
            if e.physical_width_cm > 0 && e.physical_height_cm > 0 && width > 0 && height > 0 {
                let diag_px = (width as f32).hypot(height as f32);
                let ppi_val = if e.diagonal_inches > 0.0 {
                    Some(diag_px / e.diagonal_inches)
                } else {
                    None
                };
                let pitch_mm = Some((e.physical_width_cm as f32 * 10.0) / width as f32);
                (ppi_val, pitch_mm)
            } else {
                (None, None)
            }
        } else {
            (None, None)
        };

        let (dpi_x, scale_percent) = query_dpi_for_gdi(&gdi_name);
        let aspect_ratio = format_aspect_ratio(width, height);
        let hdr = query_hdr_color_info(path, &gdi_name, edid.as_ref().and_then(|e| e.chromaticity.as_ref()));
        let hw_signal = extract_target_signal(path, &modes);
        let bandwidth = compute_bandwidth_info(
            &connector,
            width,
            height,
            refresh_hz,
            max_refresh_hz,
            &hdr,
            edid.as_ref().and_then(|e| e.max_pclk_mhz),
            hw_signal,
        );
        let ddc = ddc::query_ddc_info(&gdi_name);
        let panel = panel::analyze_panel_identity(
            &friendly_name,
            width,
            height,
            max_refresh_hz,
            pixel_pitch_mm,
            &hdr,
            &ddc,
            edid.as_ref(),
        );

        result.push(MonitorInfo {
            index: i + 1,
            friendly_name,
            connector,
            gdi_name,
            adapter_name,
            instance_id,
            device_path,
            width,
            height,
            refresh_hz,
            max_refresh_hz,
            bits_per_pixel,
            dpi_x,
            scale_percent,
            orientation,
            aspect_ratio,
            ppi,
            pixel_pitch_mm,
            supported_modes,
            hdr,
            bandwidth,
            ddc,
            panel,
            edid,
        });
    }

    result
}
