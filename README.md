# T-Monitör Bilgi (T-Monitor Info)

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)
[![Platform: Windows 10/11](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D6.svg)](#)
[![Language: Rust](https://img.shields.io/badge/Built%20With-Rust%20%2B%20egui-orange.svg)](#)
[![Bilingual: TR / EN](https://img.shields.io/badge/Lang-T%C3%BCrk%C3%A7e%20%7C%20English-4A9E5C.svg)](#)

**T-Monitör Bilgi**, Nothing tasarım sistemiyle (özel çerçevesiz OLED `#000000` karanlık & `#F5F5F5` teknik kılavuz aydınlık arayüz, gömülü `Doto`, `Space Grotesk`, `Space Mono` fontları) geliştirilmiş, **%100 çevrimdışı ve salt okunur (read-only)** çalışan gelişmiş bir Windows monitör, panel hücresi, scaler çipi, canlı kablo bitrate'i, HDR/renk gamutu ve HDCP 1.4–2.3 doğrulama yazılımıdır.

> **English Summary:** **T-Monitör Bilgi** (*T-Monitor Info*) is a native, 100% offline, read-only Windows 10/11 display diagnostic instrument written in Rust (`egui`/`eframe` + Vulkan/OpenGL). It features built-in **Turkish & English** language switching, Dark/Light Nothing-inspired UI, live **HDCP 1.4–2.3** cryptographic verification with real-world 1080p/4K/HDR streaming unlocks, hardware **pixel clock & cable bitrate (Gbps)** analysis, **DXGI 1.6 HDR & CIE 1931 gamut** coverage, **OEM panel & DDC/CI scaler IC (`VCP 0xC8`)** identification, and universal **NVIDIA, AMD, and Intel** GPU support.

---

## Ekran Görüntüleri / Screenshots (Her Sayfa / All Pages)

### 1. `[ GENEL ]` — Ana Özet, Canlı Hz/Bitrate & DDC/CI Durumu
![GENEL Sekmesi](docs/screenshots/01-genel-tr.png)

### 2. `[ PANEL ]` — OEM Panel Üreticisi, Hücre Mimarisi & Scaler Çipi (`VCP 0xC8`)
![PANEL Sekmesi](docs/screenshots/02-panel-tr.png)

### 3. `[ HDCP ]` — Canlı HDCP 1.4–2.3 Doğrulaması & 1080p / 4K / HDR Karşılıkları
![HDCP Sekmesi](docs/screenshots/03-hdcp-tr.png)

### 4. `[ BİTRATE ]` — Donanım Piksel Saati, Kablo Bitrate (Gbps) & Maksimum Kapasite
![BİTRATE Sekmesi](docs/screenshots/04-bitrate-tr.png)

### 5. `[ HDR ]` — DXGI 1.6 HDR10, Luminans (Nit) & CIE 1931 Renk Gamutu (`sRGB / DCI-P3 / Adobe RGB`)
![HDR Sekmesi](docs/screenshots/05-hdr-tr.png)

### 6. `[ EDID ]` — Tam EDID 1.4 / CTA-861 Kodları, Desteklenen Modlar & 256-Byte Hex Dökümü
![EDID Sekmesi](docs/screenshots/06-edid-tr.png)

### 7. `[ AYAR ]` — Türkçe / İngilizce Dil Seçimi, Karanlık / Aydınlık Tema & Geliştirici Sayfası
![AYAR Sekmesi](docs/screenshots/07-ayar-tr.png)

### 8. `[ OVERVIEW — ENGLISH & LIGHT MODE ]` — İngilizce & Aydınlık Teknik Kılavuz Görünümü
![English Light Mode](docs/screenshots/08-overview-en-light.png)

---

## Öne Çıkan Özellikler / Key Features

* **İki Dil Desteği (Türkçe & English):** Üst çubuktaki `TR / EN` düğmesinden veya `AYAR` sekmesinden yeniden başlatmaya gerek kalmadan anında dil değiştirme.
* **Evrensel GPU ve Çoklu Monitör Uyumu:** **NVIDIA, AMD Radeon ve Intel Arc/UHD** ekran kartlarında aktif monitörü süren DXGI bağdaştırıcısını ve sürücü sürümünü otomatik algılar; çoklu monitör kurulumlarında tüm sekmelerde ekran seçici sunar.
* **Salt Okunur DDC/CI & Scaler Telemetrisi:** Monitöre hiçbir yazma komutu göndermeden `GENEL` ekranında **Aktif Giriş (`VCP 0x60`)**, **MCCS Sürümü (`VCP 0xDF`)** ve **Toplam Kullanım Süresi (`VCP 0xC0`)** değerlerini; `PANEL` ekranında ise **Scaler Kontrolcü Çipi (`VCP 0xC8` — Novatek, Realtek, MStar/MediaTek vb.)**, fiziksel port haritası ve canlı kilit frekansını okur.
* **Gerçek Kablo Bitrate & Bant Genişliği Analizi:** Windows `DisplayConfig` üzerinden gerçek piksel saatini (MHz) ve toplam sinyal karesini okuyarak saf görüntü verisini, net video bitrate'ini, 8b/10b veya FRL brüt hat hızını (Gbps) ve bağlantının verebileceği maksimum çözünürlük/Hz tavanını hesaplar.
* **HDCP 1.4 – 2.3 Pratik Karşılıkları:** WinRT `HdcpSession` ile canlı Type 0 ve Type 1 el sıkışması yaparak Netflix, Disney+, Prime Video, Apple TV+, 4K UHD Blu-ray ve oyun konsollarında hangi çözünürlük/HDR kademelerinin açık olduğunu gösterir.
* **%100 Çevrimdışı & Güvenli:** Hiçbir internet bağlantısı veya telemetri içermez ([SECURITY.md](SECURITY.md)). Detaylı teknik dokümantasyon için **[GitHub Wiki](../../wiki)** sayfasına göz atabilirsiniz.

---

## Kurulum ve Derleme / Build Instructions

```powershell
git clone https://github.com/taroxzen/T-Monitor-Bilgi.git
cd T-Monitor-Bilgi
cargo build --release
.\target\release\T-Monitor-Bilgi.exe
```

İsteğe bağlı komut satırı parametreleri / Optional CLI flags:
```powershell
.\target\release\T-Monitor-Bilgi.exe --lang=en --theme=light
.\target\release\T-Monitor-Bilgi.exe --tab=panel
```

---

## Geliştirici & Lisans / Developer & License

* **Geliştirici / Developer:** [taroxzen](https://github.com/taroxzen)
* **Lisans / License:** GNU General Public License v3.0 or later ([GPL-3.0-or-later](LICENSE))
* *Google Gemini AI yardımıyla geliştirilmiştir / Developed with assistance from Google Gemini AI.*
