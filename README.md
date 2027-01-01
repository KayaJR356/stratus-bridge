# Stratus Bridge

SteelSeries Stratus+ kolunu Windows'ta **Bluetooth üzerinden** Xbox kolu olarak kullanmanı sağlar.

Stratus+ Windows'a Bluetooth ile bağlandığında genel bir oyun kolu olarak görünür ve birçok oyun onu tanımaz. Stratus Bridge kolu okur, oyunlara Xbox 360 kolu olarak iletir.

![Kol ekranı](docs/kol.png)

## Özellikler

- Bütün tuşlar, kademeli tetikler, analoglar, yön tuşları ve Home
- Kolun durumunu canlı gösteren ekran
- Tuşlara farklı görev atama
- Ölü bölge, tepki eğrisi, ters eksen ve tetik aralığı ayarı
- Windows ile başlatma ve arka planda çalışma
- Gerçek kolu diğer programlardan gizleme (HidHide ile, isteğe bağlı)
- Gerekli sürücüleri geliştiricisinin sayfasından indirip doğrulama
- Yeni sürümleri GitHub'dan indirip otomatik güncelleme

| Tuşlar | Analog ve tetik | Ayarlar |
|---|---|---|
| ![Tuşlar](docs/tuslar.png) | ![Analog ve tetik](docs/analog.png) | ![Ayarlar](docs/ayarlar.png) |

## Kurulum

1. Kolu Windows'un Bluetooth ayarlarından eşleştir.
2. [Releases](https://github.com/KayaJR356/stratus-bridge/releases/latest) sayfasından `stratus-bridge.exe` dosyasını indirip aç.
3. Sürücü istenirse **İndir ve kur** düğmesine bas ve kurulumu tamamla.

Program imzasız olduğu için Windows ilk açılışta uyarı gösterebilir.

### Kullanılan sürücüler

| Sürücü | Sürüm | Ne için |
|---|---|---|
| [ViGEmBus](https://github.com/nefarius/ViGEmBus) | 1.22.0 | Sanal Xbox kolu (zorunlu) |
| [HidHide](https://github.com/nefarius/HidHide) | 1.5.230 | Gerçek kolu gizleme (isteğe bağlı, yeniden başlatma gerekir) |

İndirilen kurucunun SHA-256 değeri programdakiyle eşleşmezse kurulum başlatılmaz.

## Güncelleme

Program açılışta ve altı saatte bir bu depodaki son sürümü denetler. Yeni sürümü indirir, GitHub'ın verdiği SHA-256 değeriyle doğrular ve yalnızca pencere ile kol kapalıyken yeniden başlar; oyunu bölmez. Ayarlar'dan kapatılabilir veya elle denetlenebilir.

Yeni sürüm yayınlamak için `Cargo.toml` içindeki sürümü artır, derle ve `v1.2.3` biçiminde bir etiketle `stratus-bridge.exe` adlı dosyayı sürüme ekle. Etiket ile dosyanın sürümü uyuşmazsa program güncellemeyi kurmaz.

## Bilinen sınırlar

- Kolda titreşim yoktur.
- ViGEmBus artık geliştirilmiyor.
- Sıkı hile koruması olan oyunlar sanal kolları kabul etmeyebilir.
- Yalnızca 64 bit Windows 10 ve 11 içindir.
- Yalnızca Bluetooth bağlantısı içindir. Kol kabloyla takılınca Windows onu zaten Xbox kolu olarak tanır.

## Derleme

Rust ve MinGW-w64 gerekir:

```
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Testler: `cargo test`

`vendor/eframe`, [eframe](https://github.com/emilk/egui) 0.31.1'in bekleme davranışı için tek satır değiştirilmiş kopyasıdır (MIT veya Apache-2.0).

## Not

Bu bağımsız bir projedir. SteelSeries, Microsoft veya Nefarius ile bağlantısı yoktur.
