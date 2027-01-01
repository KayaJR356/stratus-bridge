# Stratus Bridge

SteelSeries Stratus+ kolunu Windows'ta **Bluetooth üzerinden** Xbox kolu olarak kullanmanı sağlar.

Stratus+ Windows'a Bluetooth ile bağlandığında genel bir oyun kolu olarak görünür ve birçok oyun onu tanımaz. Stratus Bridge kolu okur, oyunlara Xbox 360 kolu olarak iletir.

![Kol ekranı](docs/kol.png)

## Özellikler

- Bütün tuşlar, kademeli tetikler, analoglar, yön tuşları ve Home
- Kolun durumunu canlı gösteren ekran
- Her oyun için ayrı profil; oyun öne gelince kendiliğinden kullanılır
- Tuşlara farklı görev atama
- Ölü bölge, tepki eğrisi, ters eksen ve tetik aralığı ayarı
- Kayan analoglar için kalibrasyon
- Pil göstergesi, düşük pil uyarısı, bağlantı ve profil bildirimleri
- Home tuşuyla ses, oynat/duraklat ve ekran görüntüsü kısayolları (isteğe bağlı)
- Windows ile başlatma ve arka planda çalışma
- Gerçek kolu diğer programlardan gizleme (HidHide ile, isteğe bağlı)
- Gerekli sürücüleri geliştiricisinin sayfasından indirip doğrulama
- Yeni sürümleri GitHub'dan indirip otomatik güncelleme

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

## Derleme

Rust 1.97.1 ve MinGW-w64 gerekir. Daha yeni Rust ile derlersen `python3 araclar/denetle.py stratus-bridge.exe` çalıştırarak exe'yi denetle:

```
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Testler: `cargo test`

### Yeni sürüm yayınlama

1. `Cargo.toml` içindeki sürümü artır, `cargo check` ile `Cargo.lock` dosyasını güncelle.
2. `notlar/v1.2.3.md` adıyla sürüm notunu ekle ve `main` dalına gönder.
3. **Actions > Yayınla > Run workflow** ile çalıştır. GitHub testleri yapar, exe'yi derler, gerçek Windows'ta açmayı dener ve Releases'a koyar.

Yayınlanan sürüm otomatik güncellemesi açık olan herkese gider.

`vendor/eframe`, [eframe](https://github.com/emilk/egui) 0.31.1'in bekleme davranışı için tek satır değiştirilmiş kopyasıdır (MIT veya Apache-2.0).

## Not

Bu bağımsız bir projedir. SteelSeries, Microsoft veya Nefarius ile bağlantısı yoktur.
