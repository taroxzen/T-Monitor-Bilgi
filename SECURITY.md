# Güvenlik Politikası / Security Policy

## Desteklenen Sürümler / Supported Versions

| Sürüm / Version | Destek / Supported |
| --- | --- |
| `1.0.x` | :white_check_mark: |
| `< 1.0.0` | :x: |

## Güvenlik Mimarisi / Security Architecture

**T-Monitör Bilgi**, güvenlik ve gizlilik öncelikli (privacy-by-design) mimariyle tasarlanmıştır:

1. **%100 Çevrimdışı & Sıfır Telemetri (Zero Network / 100% Offline):**
   * Uygulama hiçbir ağ soketi açmaz, HTTP/HTTPS isteği yapmaz ve hiçbir donanım/seri numarası verisini dışarı göndermez. Tüm yazı tipleri (`Doto`, `Space Grotesk`, `Space Mono`) ikili dosyaya gömülüdür.
2. **Salt Okunur Donanım Sorguları (Read-Only Hardware Inspection):**
   * EDID, DXGI 1.6, Windows DisplayConfig, WinRT `HdcpSession` ve DDC/CI (`VCP 0x60`, `0xDF`, `0xC0`, `0xC8`, `Capabilities`) sorgularının tamamı **salt okunurdur**. Monitör EEPROM'una veya VCP parlaklık/kontrast/fabrika kayıtlarına hiçbir yazma işlemi yapılmaz.
3. **Bellek Güvenliği & Win32 FFI Sınır Kontrolleri:**
   * Rust ile yazılmıştır. Tüm `unsafe` Win32 FFI bloklarında kayıt defteri anahtarları (`RegCloseKey`), fiziksel monitör tutamaçları (`DestroyPhysicalMonitors`), dinamik kütüphaneler (`FreeLibrary`), COM oturumları (`CoUninitialize`) ve WinRT HDCP oturumu (`HdcpSession::Close`) her çıkış yolunda temizlenir.
   * EDID ve CTA-861 ayrıştırıcıları sıkı dizin sınır kontrolleri (`bounds-checked`) kullanır.
4. **Bağımlılık ve Güvenlik Denetimi:**
   * GitHub Dependabot (`.github/dependabot.yml`), Otomatik Güvenlik Düzeltmeleri (Automated Security Fixes), Gizli Anahtar Taraması (Secret Scanning & Push Protection) ve Özel Güvenlik Açığı Bildirimi (Private Vulnerability Reporting) depoda aktiftir.

## Güvenlik Açığı Bildirimi / Reporting a Vulnerability

Bir güvenlik açığı fark ederseniz lütfen herkese açık bir Issue açmak yerine GitHub üzerinden **[Security Advisories (Private Vulnerability Reporting)](https://github.com/taroxzen/T-Monitor-Bilgi/security/advisories/new)** aracılığıyla veya doğrudan [@taroxzen](https://github.com/taroxzen) profili üzerinden bildirin. Bildirimler en geç 72 saat içinde incelenir.
