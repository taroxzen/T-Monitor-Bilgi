# Güvenlik ve Gizlilik Mimarisi

**T-Monitör Bilgi**, sisteminizde güvenli bir şekilde çalıştırabileceğiniz şeffaf ve açık kaynaklı (GPL-3.0) bir tanılama aracıdır.

## Temel Güvenlik İlkeleri

1. **Salt Okunur (Read-Only) Donanım Erişimi:**
   * Uygulama monitörün DDC/CI ayarlarını (parlaklık, kontrast, fabrika kalibrasyonu veya EEPROM) **değiştirmez**. Yalnızca durum okuma sorguları (`GetVCPFeatureAndVCPFeatureReply`, `CapabilitiesRequestAndCapabilitiesReply`, `QueryDisplayConfig`, `GetDesc1`) çalıştırır.
2. **%100 Çevrimdışı & Sıfır Telemetri:**
   * Uygulama içerisinde hiçbir HTTP istemcisi, telemetri SDK'sı veya otomatik güncelleme ağ kodu yoktur. Yalnızca kullanıcı `AYAR` sekmesindeki GitHub düğmesine kendi tıkladığında Windows varsayılan tarayıcısı üzerinden proje sayfasını açar.
3. **NVIDIA G-SYNC Uygulama Profili İzolasyonu:**
   * Yalnızca NVIDIA ekran kartlı sistemlerde, NVIDIA sürücüsünün uygulama penceresi üzerine "G-SYNC / NORMAL" katmanı çizmesini önlemek için sadece `t-monitor-bilgi.exe` adına özel bir uygulama profili tanımlanır; sistemin genel G-SYNC ayarına veya oyunlara dokunulmaz. AMD ve Intel sistemlerde bu modül pasif kalır.
4. **Sürekli Güvenlik Denetimi (CI & Audit):**
   * Depodaki `.github/workflows/ci.yml` iş akışı her kod değişikliğinde ve haftalık olarak `cargo clippy -D warnings` ve **RustSec `audit-check`** zafiyet taramasını çalıştırır.
   * **Dependabot** (`.github/dependabot.yml`) tüm Rust kütüphanelerini haftalık denetler.
