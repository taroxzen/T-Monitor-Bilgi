// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::c_void;
use windows::core::{s, w, PCWSTR};
use windows::Media::Protection::{HdcpProtection, HdcpSession, HdcpSetProtectionResult};
use windows::Win32::Foundation::{FreeLibrary, RPC_E_CHANGED_MODE};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_DESC1, DXGI_ADAPTER_FLAG_SOFTWARE,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE,
    KEY_READ, REG_SZ, REG_VALUE_TYPE,
};
use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::types::{
    HdcpContentUnlock, HdcpReport, HdcpVersionEntry, MonitorInfo, VersionStatus,
};

fn local_timestamp() -> String {
    let st = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond
    )
}

fn describe_protection(p: HdcpProtection) -> &'static str {
    match p {
        HdcpProtection::Off => "Kapalı (Off)",
        HdcpProtection::On => "Aktif - HDCP 1.x / Type 0 (On)",
        HdcpProtection::OnWithTypeEnforcement => {
            "Aktif - HDCP 2.2+ / Type 1 (OnWithTypeEnforcement)"
        }
        _ => "Bilinmiyor",
    }
}

fn describe_result(r: HdcpSetProtectionResult) -> &'static str {
    match r {
        HdcpSetProtectionResult::Success => "Başarılı (Success)",
        HdcpSetProtectionResult::TimedOut => "Zaman Aşımı (TimedOut)",
        HdcpSetProtectionResult::NotSupported => "Desteklenmiyor (NotSupported)",
        HdcpSetProtectionResult::UnknownFailure => "Bilinmeyen Hata (UnknownFailure)",
        _ => "Bilinmeyen Durum",
    }
}

fn effective_protection_str(session: &HdcpSession) -> String {
    match session.GetEffectiveProtection() {
        Ok(pref) => match pref.Value() {
            Ok(level) => describe_protection(level).to_string(),
            Err(_) => "Henüz belirlenmedi / aktif koruma yok".to_string(),
        },
        Err(_) => "Henüz aktif koruma yok / bilinmiyor".to_string(),
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn utf16_slice_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

fn read_registry_string(root: HKEY, subkey: &str, value_name: &str) -> Option<String> {
    let subkey_w = to_wide_null(subkey);
    let mut hkey = HKEY::default();
    if unsafe { RegOpenKeyExW(root, PCWSTR(subkey_w.as_ptr()), 0, KEY_READ, &mut hkey) }.is_err() {
        return None;
    }

    let val_w = to_wide_null(value_name);
    let mut reg_type = REG_VALUE_TYPE::default();
    let mut data_len = 0u32;

    let size_ok = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            Some(&mut reg_type),
            None,
            Some(&mut data_len),
        )
    }
    .is_ok();

    if !size_ok || data_len < 2 || reg_type != REG_SZ {
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        return None;
    }

    let mut buf = vec![0u16; (data_len as usize).div_ceil(2)];
    let read_ok = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            Some(&mut reg_type),
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut data_len),
        )
    }
    .is_ok();

    unsafe {
        let _ = RegCloseKey(hkey);
    }

    if read_ok {
        let s = utf16_slice_to_string(&buf);
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    } else {
        None
    }
}

/// Windows Display Class Registry üzerinden NVIDIA, AMD veya Intel sürücü sürümünü okur.
fn probe_display_driver_version_from_registry(adapter_name: &str) -> Option<String> {
    let base = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let base_w = to_wide_null(base);
    let mut hkey = HKEY::default();
    if unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(base_w.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        )
    }
    .is_err()
    {
        return None;
    }

    let mut subkeys = Vec::new();
    let mut idx = 0u32;
    let mut name_buf = [0u16; 64];
    loop {
        let mut name_len = name_buf.len() as u32;
        if unsafe {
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
        }
        .is_err()
        {
            break;
        }
        let s = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        if s.chars().all(|c| c.is_ascii_digit()) {
            subkeys.push(s);
        }
        idx += 1;
    }
    unsafe {
        let _ = RegCloseKey(hkey);
    }

    let target_low = adapter_name.trim().to_ascii_lowercase();
    for sk in subkeys {
        let path = format!("{base}\\{sk}");
        let desc = read_registry_string(HKEY_LOCAL_MACHINE, &path, "DriverDesc")
            .unwrap_or_default();
        if !target_low.is_empty() && !desc.to_ascii_lowercase().contains(&target_low) && !target_low.contains(&desc.to_ascii_lowercase()) {
            continue;
        }
        let ver = read_registry_string(HKEY_LOCAL_MACHINE, &path, "DriverVersion");
        let amd_rel = read_registry_string(HKEY_LOCAL_MACHINE, &path, "RadeonSoftwareVersion");
        if let Some(rel) = amd_rel {
            return Some(format!("AMD Adrenalin {rel} ({})", ver.unwrap_or_default()));
        }
        if let Some(v) = ver {
            return Some(format!("WDDM Sürücü {v}"));
        }
    }
    None
}

/// Yalnızca NVIDIA sürücüsü kuruluysa `nvapi64.dll` üzerinden sürüm bilgisini okur; AMD/Intel'de sessizce `None` döner.
fn probe_nvapi_driver() -> Option<String> {
    type QueryInterfaceFn = unsafe extern "C" fn(u32) -> *const c_void;
    type NvApiInitFn = unsafe extern "C" fn() -> i32;
    type NvApiUnloadFn = unsafe extern "C" fn() -> i32;
    type NvApiGetDriverVerFn = unsafe extern "C" fn(*mut u32, *mut u8) -> i32;

    const NVAPI_INITIALIZE: u32 = 0x0150E828;
    const NVAPI_UNLOAD: u32 = 0xD22BDD7E;
    const NVAPI_SYS_GET_DRIVER_AND_BRANCH_VERSION: u32 = 0x2926AAAD;

    unsafe {
        let module = LoadLibraryW(w!("nvapi64.dll")).ok()?;
        let result = (|| -> Option<String> {
            let qi_ptr = GetProcAddress(module, s!("nvapi_QueryInterface"))?;
            let query_interface: QueryInterfaceFn = std::mem::transmute(qi_ptr);

            let init_ptr = query_interface(NVAPI_INITIALIZE);
            let unload_ptr = query_interface(NVAPI_UNLOAD);
            let ver_ptr = query_interface(NVAPI_SYS_GET_DRIVER_AND_BRANCH_VERSION);

            if init_ptr.is_null() || unload_ptr.is_null() || ver_ptr.is_null() {
                return None;
            }

            let nv_init: NvApiInitFn = std::mem::transmute(init_ptr);
            let nv_unload: NvApiUnloadFn = std::mem::transmute(unload_ptr);
            let nv_get_ver: NvApiGetDriverVerFn = std::mem::transmute(ver_ptr);

            if nv_init() != 0 {
                return None;
            }

            let mut driver_ver: u32 = 0;
            let mut branch = [0u8; 64];
            let status = nv_get_ver(&mut driver_ver, branch.as_mut_ptr());
            let _ = nv_unload();

            if status == 0 && driver_ver > 0 {
                let end = branch.iter().position(|&b| b == 0).unwrap_or(branch.len());
                let branch_str = String::from_utf8_lossy(&branch[..end]).trim().to_string();
                let major = driver_ver / 100;
                let minor = driver_ver % 100;
                if branch_str.is_empty() {
                    Some(format!("NVAPI Sürücü {major}.{minor:02}"))
                } else {
                    Some(format!("NVAPI Sürücü {major}.{minor:02} ({branch_str})"))
                }
            } else {
                None
            }
        })();

        let _ = FreeLibrary(module);
        result
    }
}

fn vendor_label(vendor_id: u32) -> &'static str {
    match vendor_id {
        0x10DE => "NVIDIA",
        0x1002 | 0x1022 => "AMD",
        0x8086 => "Intel",
        0x1414 => "Microsoft",
        _ => "GPU",
    }
}

/// Birincil monitörü süren gerçek DXGI donanım bağdaştırıcısını (NVIDIA / AMD / Intel) bulur.
fn probe_dxgi_adapter_for_monitors(monitors: &[MonitorInfo]) -> Option<(DXGI_ADAPTER_DESC1, String)> {
    let target_gdi = monitors.first().map(|m| m.gdi_name.as_str()).unwrap_or("");
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut fallback: Option<(DXGI_ADAPTER_DESC1, String)> = None;

        let mut adapter_idx = 0u32;
        while let Ok(adapter) = factory.EnumAdapters1(adapter_idx) {
            if let Ok(desc) = adapter.GetDesc1() {
                if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) == 0 {
                    let name = utf16_slice_to_string(&desc.Description);
                    let vram_mb = desc.DedicatedVideoMemory / (1024 * 1024);
                    let vram_label = if vram_mb > 0 {
                        format!("{vram_mb} MB VRAM")
                    } else {
                        let shared_mb = desc.SharedSystemMemory / (1024 * 1024);
                        format!("{shared_mb} MB Paylaşımlı")
                    };
                    let formatted = format!(
                        "{}: {name} [VEN_{:04X}&DEV_{:04X}, {vram_label}]",
                        vendor_label(desc.VendorId),
                        desc.VendorId,
                        desc.DeviceId
                    );

                    if !target_gdi.is_empty() {
                        let mut out_idx = 0u32;
                        while let Ok(output) = adapter.EnumOutputs(out_idx) {
                            if let Ok(odesc) = output.GetDesc() {
                                let dev = utf16_slice_to_string(&odesc.DeviceName);
                                if dev.eq_ignore_ascii_case(target_gdi) {
                                    return Some((desc, formatted));
                                }
                            }
                            out_idx += 1;
                        }
                    }

                    if fallback.is_none() {
                        fallback = Some((desc, formatted));
                    }
                }
            }
            adapter_idx += 1;
        }
        fallback
    }
}

fn probe_driver_detail(monitors: &[MonitorInfo]) -> Option<String> {
    let mut parts = Vec::new();
    let dxgi = probe_dxgi_adapter_for_monitors(monitors);

    if let Some((desc, dxgi_str)) = dxgi {
        if desc.VendorId == 0x10DE {
            if let Some(nv) = probe_nvapi_driver() {
                parts.push(nv);
            } else if let Some(reg_ver) =
                probe_display_driver_version_from_registry(&utf16_slice_to_string(&desc.Description))
            {
                parts.push(reg_ver);
            }
        } else if let Some(reg_ver) =
            probe_display_driver_version_from_registry(&utf16_slice_to_string(&desc.Description))
        {
            parts.push(reg_ver);
        }
        parts.push(dxgi_str);
    } else if let Some(nv) = probe_nvapi_driver() {
        parts.push(nv);
    }

    if let Some(primary) = monitors.first() {
        if !primary.connector.is_empty() && primary.connector != "Bilinmiyor" {
            parts.push(format!("Bağlantı: {}", primary.connector));
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" | "))
    }
}

fn build_version_matrix_and_unlocks(
    hdcp_1x_passed: bool,
    hdcp_1x_res: &str,
    hdcp_22_plus_passed: bool,
    hdcp_22_plus_res: &str,
    monitors: &[MonitorInfo],
) -> (Vec<HdcpVersionEntry>, Vec<HdcpContentUnlock>, String, String) {
    let primary = monitors.first();
    let monitor_name = primary
        .map(|m| m.friendly_name.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Bağlı Monitör");

    let mut versions = Vec::with_capacity(4);

    // 1. HDCP 1.4 (Type 0)
    versions.push(HdcpVersionEntry {
        version: "HDCP 1.4".to_string(),
        hdcp_type: "TYPE 0".to_string(),
        status: if hdcp_1x_passed {
            VersionStatus::Verified
        } else {
            VersionStatus::Failed
        },
        status_label: if hdcp_1x_passed {
            "DOĞRULANDI".to_string()
        } else {
            "BAŞARISIZ".to_string()
        },
        max_res_tier: "720P / 1080P SDR".to_string(),
        unlocks: "Karşılığı: 720p HD & 1080p Full HD (SDR) · Standart Blu-ray · Netflix / Prime / Disney+ 1080p · PS3/PS4/Xbox 1080p".to_string(),
        detail: if hdcp_1x_passed {
            "WinRT HdcpSession::On (Type 0) canlı kriptografik el sıkışma geçti.".to_string()
        } else {
            format!("WinRT HdcpSession::On başarısız: {hdcp_1x_res}")
        },
    });

    // 2. HDCP 2.0 / 2.1 (Type 0)
    versions.push(HdcpVersionEntry {
        version: "HDCP 2.0 / 2.1".to_string(),
        hdcp_type: "TYPE 0".to_string(),
        status: if hdcp_22_plus_passed {
            VersionStatus::Compatible
        } else if hdcp_1x_passed {
            VersionStatus::Degraded
        } else {
            VersionStatus::Failed
        },
        status_label: if hdcp_22_plus_passed {
            "UYUMLU (TYPE 0/1)".to_string()
        } else if hdcp_1x_passed {
            "YALNIZCA TYPE 0".to_string()
        } else {
            "BAŞARISIZ".to_string()
        },
        max_res_tier: "1080P + MİRACAST".to_string(),
        unlocks: "Karşılığı: 1080p Full HD ağ/kablosuz korumalı görüntü aktarımı (Miracast / WiDi)".to_string(),
        detail: if hdcp_22_plus_passed {
            "Aktif Type 1 (HDCP 2.2+) oturumu üzerinden geriye dönük tam uyumlu.".to_string()
        } else if hdcp_1x_passed {
            "HDCP 1.x (Type 0) aktif ancak Type 1 (2.2+) kurulamadı.".to_string()
        } else {
            "HDCP el sıkışması kurulamadı.".to_string()
        },
    });

    // 3. HDCP 2.2 (Type 1)
    versions.push(HdcpVersionEntry {
        version: "HDCP 2.2".to_string(),
        hdcp_type: "TYPE 1".to_string(),
        status: if hdcp_22_plus_passed {
            VersionStatus::Verified
        } else {
            VersionStatus::Failed
        },
        status_label: if hdcp_22_plus_passed {
            "DOĞRULANDI".to_string()
        } else {
            "BAŞARISIZ".to_string()
        },
        max_res_tier: "4K 60HZ + HDR10".to_string(),
        unlocks: "Karşılığı: 4K UHD (2160p) @ 60 Hz · HDR10 & Dolby Vision · Netflix / Disney+ / Prime / Apple TV+ 4K HDR · 4K UHD Blu-ray".to_string(),
        detail: if hdcp_22_plus_passed {
            "WinRT HdcpSession::OnWithTypeEnforcement (Type 1) canlı doğrulama geçti.".to_string()
        } else {
            format!("WinRT OnWithTypeEnforcement başarısız: {hdcp_22_plus_res}")
        },
    });

    // 4. HDCP 2.3 (Type 1)
    versions.push(HdcpVersionEntry {
        version: "HDCP 2.3".to_string(),
        hdcp_type: "TYPE 1".to_string(),
        status: if hdcp_22_plus_passed {
            VersionStatus::Compatible
        } else {
            VersionStatus::Failed
        },
        status_label: if hdcp_22_plus_passed {
            "TYPE 1 AKTİF (2.2/2.3)".to_string()
        } else {
            "BAŞARISIZ".to_string()
        },
        max_res_tier: "4K 120+ / 8K HDR".to_string(),
        unlocks: "Karşılığı: 4K @ 120–240 Hz & 8K UHD (4320p) · HDR10+ / Dolby Vision · PS5 / Xbox Series X yüksek kare hızlı DRM akışları".to_string(),
        detail: if hdcp_22_plus_passed {
            format!(
                "WinRT Type 1 (HDCP 2.2/2.3) aktif; {monitor_name} üzerinde Type 1 şifreleme çalışıyor (Windows API 2.2 ile 2.3'ü ayrı raporlamaz)."
            )
        } else {
            format!("Type 1 koruma (HDCP 2.2/2.3) kurulamadı: {hdcp_22_plus_res}")
        },
    });

    let panel_w = primary.map(|m| m.width).unwrap_or(1920);
    let panel_h = primary.map(|m| m.height).unwrap_or(1080);
    let panel_hz = primary.map(|m| m.refresh_hz).unwrap_or(60);
    let hdr_enabled = primary.map(|m| m.hdr.hdr_enabled).unwrap_or(false);
    let hdr_supported = primary
        .map(|m| {
            m.hdr.hdr_supported
                || m.edid
                    .as_ref()
                    .map(|e| e.hdr_metadata_present)
                    .unwrap_or(false)
        })
        .unwrap_or(false);
    let link_gbps = primary
        .map(|m| m.bandwidth.link_max_net_gbps)
        .unwrap_or(17.28);

    let mut unlocks = Vec::with_capacity(5);

    unlocks.push(HdcpContentUnlock {
        category: "1080P FULL HD YAYIN & BLU-RAY (SDR)".to_string(),
        status: if hdcp_1x_passed {
            VersionStatus::Verified
        } else {
            VersionStatus::Failed
        },
        status_label: if hdcp_1x_passed {
            "TAM AÇIK (1080P)".to_string()
        } else {
            "480P SD KISITLI".to_string()
        },
        explanation: if hdcp_1x_passed {
            "Netflix (Edge/Uygulama), Amazon Prime Video, Disney+ ve Blu-ray içerikleri kalite düşümü olmadan 1080p oynatılır.".to_string()
        } else {
            "HDCP 1.4 kapalı olduğu için dijital platformlar görüntüyü 480p SD çözünürlüğe düşürür veya siyah ekran verir.".to_string()
        },
    });

    let (hdr_stat, hdr_lbl, hdr_exp) = if hdcp_22_plus_passed && hdr_enabled {
        (
            VersionStatus::Verified,
            "AKTİF (10-BİT HDR10)".to_string(),
            "Hem Type 1 HDCP (2.2/2.3) hem de Windows HDR açık: Netflix, Disney+, YouTube HDR ve oyunlarda 10-bit HDR10 akışı aktif.".to_string(),
        )
    } else if hdcp_22_plus_passed && hdr_supported {
        (
            VersionStatus::Degraded,
            "HAZIR (WINDOWS HDR KAPALI)".to_string(),
            "HDCP Type 1 hazır ve monitör HDR destekliyor; Windows Ayarlar → Ekran → HDR açıldığında HDR yayınlar devreye girer.".to_string(),
        )
    } else if !hdcp_22_plus_passed {
        (
            VersionStatus::Failed,
            "DRM ENGELİ (TYPE 1 YOK)".to_string(),
            "Korumalı HDR10 / Dolby Vision yayınlar HDCP 2.2+ (Type 1) zorunlu tutar; yalnızca YouTube gibi DRM'siz HDR videolar açılır.".to_string(),
        )
    } else {
        (
            VersionStatus::Failed,
            "PANEL SDR".to_string(),
            "HDCP 2.2+ aktif ancak monitör EDID/DisplayConfig üzerinde HDR desteği bildirmiyor.".to_string(),
        )
    };
    unlocks.push(HdcpContentUnlock {
        category: "HDR10 & DOLBY VISION KORUMALI YAYIN".to_string(),
        status: hdr_stat,
        status_label: hdr_lbl,
        explanation: hdr_exp,
    });

    let (uhd_stat, uhd_lbl, uhd_exp) = if hdcp_22_plus_passed {
        if panel_w >= 3840 && panel_h >= 2160 {
            (
                VersionStatus::Verified,
                "DOĞAL 4K UHD AÇIK".to_string(),
                "Type 1 HDCP ve doğal 4K panel ile Netflix / Disney+ / Apple TV+ / UHD Blu-ray tam 3840×2160 yüksek bitrate çalışır.".to_string(),
            )
        } else {
            (
                VersionStatus::Compatible,
                format!("DRM AÇIK ({panel_w}×{panel_h} PANEL)"),
                format!(
                    "4K HDCP 2.2+ şifreleme engeli YOK (yüksek bitrate 4K/HDR DRM lisansı geçer); fiziksel panel {panel_w}×{panel_h} olduğu için görüntü panele ölçeklenir."
                ),
            )
        }
    } else {
        (
            VersionStatus::Failed,
            "ENGEL (HDCP 2.2+ GEREKLİ)".to_string(),
            "Type 1 HDCP doğrulanamadığı için 4K UHD yayınlar ve 4K Blu-ray oynatılamaz (1080p veya altına düşer).".to_string(),
        )
    };
    unlocks.push(HdcpContentUnlock {
        category: "4K UHD (3840×2160) & 4K BLU-RAY DRM".to_string(),
        status: uhd_stat,
        status_label: uhd_lbl,
        explanation: uhd_exp,
    });

    let (hi_stat, hi_lbl, hi_exp) = if hdcp_22_plus_passed {
        if link_gbps >= 32.0 {
            (
                VersionStatus::Verified,
                "TAM BANT (4K 120+ / 8K)".to_string(),
                format!("HDCP Type 1 ve {link_gbps:.1} Gbps yüksek hızlı bağlantı ile 4K 120Hz+ / 8K akışlar taşınabilir."),
            )
        } else {
            (
                VersionStatus::Compatible,
                format!("DRM AÇIK ({panel_h}P {panel_hz}HZ)"),
                format!(
                    "HDCP Type 1 şifreleme {panel_w}×{panel_h} @ {panel_hz} Hz akışı sorunsuz koruyor (mevcut hat tavanı {link_gbps:.2} Gbps net)."
                ),
            )
        }
    } else {
        (
            VersionStatus::Failed,
            "DESTEKLENMİYOR".to_string(),
            "Yüksek kare hızlı yeni nesil DRM akışları için HDCP 2.2+ Type 1 gereklidir.".to_string(),
        )
    };
    unlocks.push(HdcpContentUnlock {
        category: "YÜKSEK HZ & 8K DRM AKIŞI".to_string(),
        status: hi_stat,
        status_label: hi_lbl,
        explanation: hi_exp,
    });

    unlocks.push(HdcpContentUnlock {
        category: "KONSOL & MEDYA KUTUSU (PS5 / XBOX / ATV)".to_string(),
        status: if hdcp_22_plus_passed {
            VersionStatus::Verified
        } else if hdcp_1x_passed {
            VersionStatus::Degraded
        } else {
            VersionStatus::Failed
        },
        status_label: if hdcp_22_plus_passed {
            "TYPE 1 DRM HAZIR".to_string()
        } else if hdcp_1x_passed {
            "YALNIZCA 1080P SDR".to_string()
        } else {
            "MEDYA UYGULAMALARI KİLİTLİ".to_string()
        },
        explanation: if hdcp_22_plus_passed {
            "Type 1 HDCP aktif olduğu için PS5, Xbox Series X ve Apple TV 4K medya uygulamaları (4K/HDR DRM) tam yetkiyle çalışır.".to_string()
        } else {
            "Konsollardaki medya uygulamaları (Netflix, Blu-ray, TV) için HDCP gereklidir.".to_string()
        },
    });

    let effective_max_label = if hdcp_22_plus_passed {
        "HDCP 2.2+".to_string()
    } else if hdcp_1x_passed {
        "HDCP 1.4".to_string()
    } else {
        "OFF".to_string()
    };

    let practical_tier_summary = if hdcp_22_plus_passed && hdr_enabled {
        format!("4K HDR & UHD BLU-RAY DRM AÇIK // PANEL: {panel_w}×{panel_h} @ {panel_hz} HZ HDR")
    } else if hdcp_22_plus_passed {
        format!("4K HDR & UHD BLU-RAY DRM AÇIK // PANEL: {panel_w}×{panel_h} @ {panel_hz} HZ SDR")
    } else if hdcp_1x_passed {
        "YALNIZCA 1080P SDR KORUMALI YAYIN AÇIK (4K & HDR KİLİTLİ)".to_string()
    } else {
        "KORUMALI YAYIN KAPALI (480P SD KISITLAMASI)".to_string()
    };

    (versions, unlocks, effective_max_label, practical_tier_summary)
}

pub fn run_hdcp_check(monitors: &[MonitorInfo]) -> HdcpReport {
    let timestamp = local_timestamp();
    let driver_hdcp_detail = probe_driver_detail(monitors);

    let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let need_uninit = hr.is_ok();
    if hr.is_err() && hr != RPC_E_CHANGED_MODE {
        let err_msg = format!("COM başlatılamadı: {hr:?}");
        let (versions, content_unlocks, effective_max_label, practical_tier_summary) =
            build_version_matrix_and_unlocks(false, &err_msg, false, &err_msg, monitors);
        return HdcpReport {
            initial_protection: "Bilinmiyor".to_string(),
            initial_at_least_on: false,
            initial_at_least_type1: false,
            hdcp_1x_result: err_msg.clone(),
            hdcp_1x_passed: false,
            hdcp_22_plus_result: err_msg.clone(),
            hdcp_22_plus_passed: false,
            effective_max_label,
            practical_tier_summary,
            driver_hdcp_detail,
            versions,
            content_unlocks,
            timestamp,
            error: Some(err_msg),
        };
    }

    let report = (|| -> windows::core::Result<HdcpReport> {
        let session = HdcpSession::new()?;

        let initial_protection = effective_protection_str(&session);
        let initial_at_least_on = session
            .IsEffectiveProtectionAtLeast(HdcpProtection::On)
            .unwrap_or(false);
        let initial_at_least_type1 = session
            .IsEffectiveProtectionAtLeast(HdcpProtection::OnWithTypeEnforcement)
            .unwrap_or(false);

        let res_on = session
            .SetDesiredMinProtectionAsync(HdcpProtection::On)?
            .get()?;
        let hdcp_1x_passed = res_on == HdcpSetProtectionResult::Success;
        let hdcp_1x_result = format!(
            "{} — {}",
            describe_result(res_on),
            effective_protection_str(&session)
        );

        let res_t1 = session
            .SetDesiredMinProtectionAsync(HdcpProtection::OnWithTypeEnforcement)?
            .get()?;
        let hdcp_22_plus_passed = res_t1 == HdcpSetProtectionResult::Success;
        let hdcp_22_plus_result = format!(
            "{} — {}",
            describe_result(res_t1),
            effective_protection_str(&session)
        );

        let _ = session.Close();

        let (versions, content_unlocks, effective_max_label, practical_tier_summary) =
            build_version_matrix_and_unlocks(
                hdcp_1x_passed,
                &hdcp_1x_result,
                hdcp_22_plus_passed,
                &hdcp_22_plus_result,
                monitors,
            );

        Ok(HdcpReport {
            initial_protection,
            initial_at_least_on,
            initial_at_least_type1,
            hdcp_1x_result,
            hdcp_1x_passed,
            hdcp_22_plus_result,
            hdcp_22_plus_passed,
            effective_max_label,
            practical_tier_summary,
            driver_hdcp_detail: driver_hdcp_detail.clone(),
            versions,
            content_unlocks,
            timestamp: timestamp.clone(),
            error: None,
        })
    })();

    if need_uninit {
        unsafe { CoUninitialize() };
    }

    match report {
        Ok(r) => r,
        Err(err) => {
            let err_msg = format!("WinRT HdcpSession hatası: {err}");
            let (versions, content_unlocks, effective_max_label, practical_tier_summary) =
                build_version_matrix_and_unlocks(false, &err_msg, false, &err_msg, monitors);
            HdcpReport {
                initial_protection: "Okunamadı".to_string(),
                initial_at_least_on: false,
                initial_at_least_type1: false,
                hdcp_1x_result: err_msg.clone(),
                hdcp_1x_passed: false,
                hdcp_22_plus_result: err_msg.clone(),
                hdcp_22_plus_passed: false,
                effective_max_label,
                practical_tier_summary,
                driver_hdcp_detail,
                versions,
                content_unlocks,
                timestamp,
                error: Some(err_msg),
            }
        }
    }
}
