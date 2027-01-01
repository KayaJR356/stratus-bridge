<div align="center">

<img src="docs/simge.png" width="96" alt="">

# Stratus Bridge

[English](README.md) · **Türkçe**

SteelSeries Stratus+ kolunu Windows'ta **Bluetooth üzerinden** Xbox kolu olarak kullan.

[![Son sürüm](https://img.shields.io/github/v/release/KayaJR356/stratus-bridge?label=s%C3%BCr%C3%BCm&color=2a9d8f)](https://github.com/KayaJR356/stratus-bridge/releases/latest)
![Windows 10 ve 11](https://img.shields.io/badge/Windows-10%20%7C%2011-4a5a63)

**[Son sürümü indir](https://github.com/KayaJR356/stratus-bridge/releases/latest/download/stratus-bridge.exe)** · [Sürüm notları](https://github.com/KayaJR356/stratus-bridge/releases) · [Hata bildir](https://github.com/KayaJR356/stratus-bridge/issues/new/choose)

<img src="docs/kol.png" width="640" alt="Kolun durumunu canlı gösteren ekran">

</div>

Stratus+ Windows'a Bluetooth ile bağlandığında genel bir oyun kolu olarak görünür ve birçok oyun onu tanımaz. Stratus Bridge kolu okur, oyunlara Xbox 360 kolu olarak iletir.

## Özellikler

- **Tam destek:** Bütün tuşlar, kademeli tetikler, analoglar, yön tuşları ve Home
- **Oyun profilleri:** Her oyun için ayrı tuş düzeni ve analog ayarı, oyun öne gelince kendiliğinden
- **Analog ayarları:** Ölü bölge, tepki eğrisi, ters eksen, tetik aralığı ve kayan analoglar için kalibrasyon
- **Bilgi:** Pil yüzdesi, düşük pil uyarısı, bağlantı ve profil bildirimleri
- **Home kısayolları:** Ses, oynat/duraklat ve ekran görüntüsü (isteğe bağlı)
- **Çift girişi önleme:** Gerçek kolu Steam'den ve oyunlardan gizleme (isteğe bağlı)
- **Otomatik güncelleme:** Yeni sürümler oyunu bölmeden kurulur
- **Türkçe ve İngilizce arayüz:** Dil Windows'a göre seçilir. **Ayarlar > Dil** ile değiştirebilirsin

| Tuşlar | Analog ve tetik | Ayarlar |
|---|---|---|
| ![Tuşlar](docs/tuslar.png) | ![Analog ve tetik](docs/analog.png) | ![Ayarlar](docs/ayarlar.png) |

## Kurulum

1. Kolu Windows'un Bluetooth ayarlarından eşleştir.
2. [Releases](https://github.com/KayaJR356/stratus-bridge/releases/latest) sayfasından `stratus-bridge.exe` dosyasını indir, kalıcı bir klasöre koy ve aç. Program Files yerine kendi klasörlerinden birini seç, yoksa program kendini güncelleyemez.
3. Sürücü istenirse **İndir ve kur** düğmesine bas ve kurulumu tamamla.

Program imzasız olduğu için Windows ilk açılışta uyarı gösterebilir. Pencereyi kapatınca program saatin yanındaki simgede çalışmaya devam eder; tamamen kapatmak için simgeye sağ tıklayıp **Çıkış**'ı seç.

### Kullanılan sürücüler

| Sürücü | Sürüm | Ne için |
|---|---|---|
| [ViGEmBus](https://github.com/nefarius/ViGEmBus) | 1.22.0 | Sanal Xbox kolu (zorunlu) |
| [HidHide](https://github.com/nefarius/HidHide) | 1.5.230 | Gerçek kolu gizleme (isteğe bağlı, yeniden başlatma gerekir) |

İndirilen kurucunun SHA-256 değeri programdakiyle eşleşmezse kurulum başlatılmaz.

Gerçek kolu gizlemek için **Ayarlar > Gerçek kolu diğer programlardan gizle** ayarını aç.

## Oyun profilleri

1. Oyunu aç, sonra Stratus Bridge penceresine dön.
2. **Tuşlar** veya **Analog ve tetik** sekmesinde **Oyun ekle**'ye bas ve oyunu seç.
3. Tuşları ve ayarları değiştir. Stratus Bridge penceresi öndeyken seçili profil denenir.

Profili olmayan oyunlar **Genel** profilini kullanır.

## Analog kalibrasyonu

Analog dokunmadan kayıyorsa **Analog ve tetik > Kalibre et**'e bas, her iki analogu üç kez sonuna kadar itip bırak. Program merkezi yeniden ölçer ve bir ölü bölge önerir. Merkez bütün profillerde geçerlidir.

## Güncelleme

Program yeni sürümleri [Releases](https://github.com/KayaJR356/stratus-bridge/releases) sayfasından kendisi bulur ve kurar.

- Açılışta ve altı saatte bir denetler, yeni sürümü arka planda indirir.
- Oyunu bölmez: pencere kapalıyken ve kol en az iki dakikadır bağlı değilken yeni sürüme geçer.
- Beklemek istemezsen pencerede çıkan **Yeniden başlat** düğmesine bas.
- İndirilen dosya GitHub'ın verdiği SHA-256 değeriyle ve sürüm numarasıyla doğrulanır, sonra bu bilgisayarda açılıp açılmadığı denenir. Biri başarısız olursa kurulmaz.
- **Ayarlar > Otomatik güncelle** ile kapatabilir, **Güncellemeleri denetle** ile elle bakabilirsin.

Otomatik güncelleme 0.4.0 ile geldi. Daha eski bir sürüm kullanıyorsan yenisini bir kez elle indir. 0.5.0 ve 0.5.1 bazı bilgisayarlarda açılırken çöker; bunlardan biri varsa da en yeni sürümü elle indir.

## Bilinen sınırlar

- Kolda titreşim yoktur.
- Pil yüzdesi Windows'tan okunur. Windows kol için bu bilgiyi vermiyorsa gösterilmez.
- ViGEmBus artık geliştirilmiyor.
- Sıkı hile koruması olan oyunlar sanal kolları kabul etmeyebilir.
- Yalnızca 64 bit Windows 10 ve 11 içindir.
- Yalnızca Bluetooth bağlantısı içindir. Kol kabloyla takılınca Windows onu zaten Xbox kolu olarak tanır.

## Katkı

Derleme ve sürüm yayınlama adımları [GELISTIRME.md](GELISTIRME.md) dosyasında.

## Lisans

[MIT](LICENSE). `vendor/eframe` kendi lisansıyla gelir (MIT veya Apache-2.0).

Bu bağımsız bir projedir. SteelSeries, Microsoft veya Nefarius ile bağlantısı yoktur.
