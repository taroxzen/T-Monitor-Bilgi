# English Documentation — T-Monitör Bilgi (T-Monitor Info)

![English Light Mode Overview](https://raw.githubusercontent.com/taroxzen/T-Monitor-Bilgi/main/docs/screenshots/08-overview-en-light.png)

## Overview
**T-Monitör Bilgi** (*T-Monitor Info*) is a native, 100% offline, read-only Windows 10/11 monitor diagnostic utility built in Rust (`egui`/`eframe`) with a custom frameless Nothing-inspired interface.

Switch between **Turkish (`TR`)** and **English (`EN`)** anytime via the top-right `TR / EN` button or in the **`SETTINGS` (`AYAR`)** tab, or launch directly in English:

```powershell
T-Monitor-Bilgi.exe --lang=en
T-Monitor-Bilgi.exe --lang=en --theme=light
```

## Tabs
* **`OVERVIEW`**: Monitor model, live refresh rate & wire bitrate (`Gbps`), 4 capability cards (`HDCP / DRM`, `HDR Support`, `Refresh / VRR`, `Live Bitrate`), and read-only DDC/CI summary (`Active Input VCP 0x60`, `MCCS Version 0xDF`, `Usage Time 0xC0`).
* **`PANEL`**: Full VESA PNP vendor lookup, EDID `0xFE` OEM LCD/OLED cell string scanner, live **`VCP 0xC8` scaler IC manufacturer** (Novatek, Realtek, MStar/MediaTek, etc.), physical input port map, and live vertical/horizontal lock frequency.
* **`HDCP`**: Live WinRT `HdcpSession` verification for `HDCP 1.4` (Type 0) through `HDCP 2.2 / 2.3` (Type 1) with real-world 1080p, 4K UHD, HDR10, Blu-ray, and console unlocks.
* **`BITRATE`**: Hardware pixel clock (`DisplayConfig`), active payload vs. net/gross cable bitrate (`Gbps`), link standard capacity, and maximum uncompressed refresh rates across 1080p / 1440p / 4K / 8K.
* **`HDR`**: Windows `DisplayConfig` + `DXGI 1.6` HDR10 state, wire bit depth, SDR white level (nits), peak luminance, and CIE 1931 `sRGB / DCI-P3 / Adobe RGB` coverage bars.
* **`EDID`**: Complete EDID 1.4 & CTA-861 descriptors, supported resolution/refresh modes, and 256-byte raw hex dump.
* **`SETTINGS`**: Instant `TR / EN` language switch, `DARK / LIGHT` theme switch, full report clipboard export, and developer links ([github.com/taroxzen](https://github.com/taroxzen)).
