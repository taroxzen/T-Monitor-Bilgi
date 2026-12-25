# Mimari ve Kullanılan Windows API'leri

**T-Monitör Bilgi**, harici bir arka plan servisi, sürücü (kernel driver) veya internet bağlantısı kullanmadan doğrudan Windows'un resmi kullanıcı modu (user-mode) API'leriyle konuşur.

![PANEL & SCALER Sekmesi](https://raw.githubusercontent.com/taroxzen/T-Monitor-Bilgi/main/docs/screenshots/02-panel-tr.png)

## Katmanlar ve Modüller

### 1. `src/monitor.rs` — CCD DisplayConfig, EDID 1.4 / CTA-861 & DXGI 1.6
* **`QueryDisplayConfig` & `DisplayConfigGetDeviceInfo`:** Aktif ekran yollarını (`QDC_ONLY_ACTIVE_PATHS`), bağlantı tipini (`DisplayPort`, `HDMI`, `eDP`, `DVI`), Windows HDR durumunu (`DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO`), SDR beyaz seviyesini (`DISPLAYCONFIG_SDR_WHITE_LEVEL`) ve GPU sinyal üretecinin gerçek **piksel saatini (`targetVideoSignalInfo.pixelRate`)** okur.
* **Kayıt Defteri Ham EDID Okuyucu:** `HKLM\SYSTEM\CurrentControlSet\Enum\DISPLAY\...\Device Parameters\EDID` üzerinden 128/256+ baytlık ham EDID verisini okur; üretici PNP kimliğini, ürün kodunu, 10-bit CIE 1931 renk koordinatlarını, `0xFC/0xFD/0xFE/0xFF` tanımlayıcılarını ve `CTA-861` uzantı bloklarını (HDR Statik Metadata, FreeSync/VRR OUI, HDMI Forum VSDB) çözümler.
* **`IDXGIOutput6::GetDesc1` (DXGI 1.6):** Aktif renk uzayını (`Rec.709` / `Rec.2020 PQ`), kanal başına bit derinliğini (`8/10/12-bit`), parlaklık sınırlarını (`Min/Max/MaxFullFrame Luminance`) ve birincil renk koordinatlarını alır.

### 2. `src/ddc.rs` & `src/panel.rs` — Salt Okunur I2C / DDC-CI & OEM Panel Kimliği
* `dxva2.dll` (`GetPhysicalMonitorsFromHMONITOR`, `GetVCPFeatureAndVCPFeatureReply`, `CapabilitiesRequestAndCapabilitiesReply`) üzerinden monitörün anakartındaki scaler işlemcisine **yalnızca okuma** sorguları gönderir:
  * **`VCP 0x60`:** Aktif giriş portu (`DisplayPort-1`, `HDMI-1`, `HDMI-2` vb.)
  * **`VCP 0xDF`:** VESA MCCS protokol sürümü (`MCCS 2.1`, `2.2` vb.)
  * **`VCP 0xC0`:** Panelin toplam açık kalma / çalışma saati
  * **`VCP 0xC8`:** Görüntü kontrolcü / scaler çip üreticisi (`0x12` Novatek, `0x09` Realtek, `0x05` MStar/MediaTek vb.)
  * **`VCP 0xB6`, `0xAE`, `0xAC`, `0x14`, `0x16/0x18/0x1A`:** Panel teknoloji tipi, canlı dikey/yatay tarama kilidi, renk sıcaklığı ve R/G/B donanım kazançları.

### 3. `src/hdcp.rs` — Çoklu GPU (NVIDIA / AMD / Intel) & WinRT `HdcpSession`
* **Evrensel GPU Tespiti:** DXGI üzerinden aktif monitörü süren donanım bağdaştırıcısını (`VEN_10DE` NVIDIA, `VEN_1002` AMD, `VEN_8086` Intel) bulur; NVIDIA varsa `nvapi64.dll`, AMD/Intel varsa Windows Display Class Registry üzerinden sürücü sürümünü okur.
* **Canlı HDCP Doğrulama:** `Windows::Media::Protection::HdcpSession` üzerinden sırasıyla `HdcpProtection::On` (Type 0 / HDCP 1.x) ve `HdcpProtection::OnWithTypeEnforcement` (Type 1 / HDCP 2.2+) el sıkışmasını canlı test eder ve oturumu `Close()` ile anında serbest bırakır.

### 4. `src/theme.rs`, `src/app.rs` & `src/i18n.rs` — Nothing Design Arayüz
* `eframe` (`wgpu` Vulkan/OpenGL) üzerinde çerçevesiz özel pencere, gömülü `Doto`, `Space Grotesk`, `Space Mono` yazı tipleri ve anlık Türkçe/İngilizce (`TR / EN`) + Karanlık/Aydınlık mod desteği sunar.
