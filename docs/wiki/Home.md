# T-Monitör Bilgi — Resmi Wiki

**T-Monitör Bilgi** (*T-Monitor Info*), Windows 10 ve Windows 11 üzerinde çalışan; monitör paneli, scaler çipi, EDID 1.4 / CTA-861 tanımlayıcıları, canlı kablo bitrate'i (Gbps), DXGI 1.6 HDR / CIE 1931 renk gamutu ve canlı HDCP 1.4–2.3 şifreleme durumunu **%100 çevrimdışı ve salt okunur (read-only)** olarak analiz eden açık kaynaklı (GPL-3.0) bir Rust masaüstü aracıdır.

![Ana Ekran — GENEL](https://raw.githubusercontent.com/taroxzen/T-Monitor-Bilgi/main/docs/screenshots/01-genel-tr.png)

## Wiki İçindekiler
1. **[Mimari ve Windows API'leri](Mimari-ve-Windows-API)** — EDID, DisplayConfig, DXGI 1.6, WinRT `HdcpSession` ve DDC/CI VCP protokollerinin nasıl çalıştığı.
2. **[HDCP 1.4–2.3 ve Bitrate Rehberi](HDCP-ve-Bitrate-Rehberi)** — Type 0 / Type 1 HDCP seviyelerinin 1080p, 4K UHD, HDR10, Netflix/Disney+/Blu-ray karşılıkları ve kablo bant genişliği matematiği.
3. **[Güvenlik ve Gizlilik Mimarisi](Guvenlik-ve-Gizlilik)** — Salt okunur donanım erişimi, sıfır ağ/telemetri garantisi ve Rust FFI bellek güvenliği.
4. **[English Documentation](English-Guide)** — Complete English user & technical guide.

## Sekmeler Özeti
| Sekme (TR / EN) | Açıklama |
| --- | --- |
| **`GENEL` / `OVERVIEW`** | Monitör modeli, anlık Hz / Gbps, 4 yetenek kartı (HDCP, HDR, VRR, Bitrate) ve salt okunur DDC/CI özeti (`Aktif Giriş 0x60`, `MCCS 0xDF`, `Kullanım Saati 0xC0`). |
| **`PANEL`** | VESA PNP marka sözlüğü, EDID `0xFE` OEM hücre parça numarası taraması, `VCP 0xC8` scaler kontrolcü çipi (Novatek, Realtek, MStar/MediaTek vb.), fiziksel port haritası ve canlı kilit frekansı. |
| **`HDCP`** | WinRT `HdcpSession` ile canlı Type 0 (`HDCP 1.4`) ve Type 1 (`HDCP 2.2 / 2.3`) kriptografik doğrulama ve gerçek içerik/platform karşılıkları. |
| **`BİTRATE` / `BITRATE`** | Gerçek donanım piksel saati (MHz), saf görüntü verisi, net video bitrate'i, brüt kablo hızı (Gbps) ve çözünürlüğe göre maksimum sıkıştırmasız Hz tablosu. |
| **`HDR`** | Windows `DisplayConfig` + `DXGI 1.6` HDR10 durumu, SDR beyaz seviyesi (nit), tepe parlaklık ve CIE 1931 `sRGB / DCI-P3 / Adobe RGB` gamut barları. |
| **`EDID`** | Tam EDID 1.4 & CTA-861 donanım kodları, desteklenen tüm çözünürlük/Hz modları ve 256-byte ham EDID hex dökümü. |
| **`AYAR` / `SETTINGS`** | Türkçe / İngilizce anlık dil seçimi, Karanlık (OLED) / Aydınlık tema geçişi, rapor kopyalama ve geliştirici ([taroxzen](https://github.com/taroxzen)) bilgileri. |

---
*Geliştirici: [taroxzen](https://github.com/taroxzen) · Lisans: GPL-3.0-or-later · Google Gemini AI yardımıyla geliştirilmiştir.*
