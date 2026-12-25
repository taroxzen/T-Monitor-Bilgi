# HDCP 1.4–2.3 ve Kablo Bitrate Rehberi

## 1. HDCP Sürümleri Gerçek Hayatta Ne İşe Yarar?

![HDCP Sekmesi](https://raw.githubusercontent.com/taroxzen/T-Monitor-Bilgi/main/docs/screenshots/03-hdcp-tr.png)

| HDCP Sürümü | Tip | Açtığı Çözünürlük, HDR ve Platform Karşılığı |
| --- | --- | --- |
| **HDCP 1.4** | `TYPE 0` | **720p HD & 1080p Full HD (SDR)** — Standart Blu-ray, Netflix / Prime Video / Disney+ 1080p akışları, PS3/PS4/Xbox 1080p. (Kapalıysa yayınlar 480p SD'ye düşer.) |
| **HDCP 2.0 / 2.1** | `TYPE 0` | **1080p Full HD + Kablosuz Akış** — Miracast / WiDi ağ tabanlı korumalı ekran yansıtma. |
| **HDCP 2.2** | `TYPE 1` | **4K UHD (3840×2160 @ 60 Hz) & HDR10 / Dolby Vision** — Netflix 4K, Disney+ 4K HDR, Apple TV+ 4K, Prime Video UHD ve 4K Ultra HD Blu-ray için zorunludur. |
| **HDCP 2.3** | `TYPE 1` | **4K 120–240 Hz & 8K UHD + HDR10+ / Dolby Vision** — Yeni nesil DisplayPort / HDMI 2.1 yüksek kare hızlı DRM akışları ve PS5 / Xbox Series X tam medya uyumu. |

> **Not:** Windows `Windows.Media.Protection.HdcpSession` API'si HDCP 2.2 ve HDCP 2.3 şifrelemesini ortak **`OnWithTypeEnforcement` (Type 1)** çatısı altında doğrular.

---

## 2. Kablo Bitrate ve Bant Genişliği Hesaplaması

![BİTRATE Sekmesi](https://raw.githubusercontent.com/taroxzen/T-Monitor-Bilgi/main/docs/screenshots/04-bitrate-tr.png)

**T-Monitör Bilgi**, kablodan geçen veri hızını üç ayrı katmanda hesaplar:

1. **Saf Aktif Görüntü Verisi (Active Payload):**
   `Genişlik × Yükseklik × Yenileme Hızı × Piksel Başına Bit`
   *(Örn. `1920 × 1080 × 240 Hz × 30 bit (10-bit RGB)` = **`14.93 Gbps`**)*
2. **Net Video Bitrate (Blanking Dahil):**
   Monitör sinyali her karede görünmeyen yatay/dikey senkronizasyon boşlukları (*blanking*) içerir. Windows `DisplayConfig` üzerinden okunan gerçek piksel saatiyle çarpılır:
   *(Örn. `554.10 MHz × 30 bit` = **`16.62 Gbps`**)*
3. **Brüt Fiziksel Hat Bitrate'i (Line Coding Dahil):**
   DisplayPort 1.2/1.4 ve HDMI 2.0 `8b/10b` kodlaması kullandığından her 8 bit veri için kablodan 10 fiziksel bit geçer (`× 1.25`):
   *(Örn. `16.62 Gbps × 1.25` = **`20.78 Gbps`** — DisplayPort HBR2 `21.60 Gbps` brüt / `17.28 Gbps` net tavanının `%96`'sı!)*
