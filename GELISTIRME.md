# Geliştirme

[English](CONTRIBUTING.md) · **Türkçe**

## Derleme

Rust 1.97.1 ve MinGW-w64 gerekir.

```
rustup target add x86_64-pc-windows-gnu
cargo test
cargo build --release --target x86_64-pc-windows-gnu
python3 araclar/denetle.py target/x86_64-pc-windows-gnu/release/stratus-bridge.exe
```

Daha yeni Rust sürümleri, Ubuntu'daki MinGW ile açılışta çöken exe üretebilir; son komut bunu yakalar.

Linux'ta `cargo run` yalnızca arayüzün önizlemesini açar.

## Arayüz metinleri

Metinler kaynakta Türkçe yazılır ve `tr()` içine alınır. İçinde değişen değer (`{}`) olanlar için `trf()` kullanılır. İngilizceleri `src/i18n.rs` içindeki tablodadır. Çevirisi olmayan metin varsa `cargo test` başarısız olur. `tr()` içine alınmamış ve Türkçe harf içermeyen metni kaçırabilir, bu yüzden her metni sar.

## Yeni sürüm yayınlama

1. Yeni bir dalda `Cargo.toml` içindeki sürümü artır, `cargo check` ile `Cargo.lock` dosyasını güncelle.
2. Sürüm notunu iki dilde ekle: Türkçesi `notlar/v1.2.3.md`, İngilizcesi `notlar/en/v1.2.3.md`. İkisi de zorunludur. `- ` ile başlayan satırlar güncellemeden sonra programda çıkan Yenilikler kartında da görünür.
3. Ana dala bir birleştirme isteği (PR) aç.
4. İstek birleştirilince GitHub exe'yi derler, gerçek Windows'ta açmayı dener ve Releases'a koyar. Yayın sayfasında önce İngilizce, sonra Türkçe not yer alır.

Yayınlanan sürüm, otomatik güncellemesi açık olan herkese gider. Sürüm değişmediyse yayın yapılmaz.

## Dosyalar

| Dosya | Görevi |
|---|---|
| `src/hid.rs`, `src/map.rs` | Kolu okur, raporu Xbox düzenine çevirir |
| `src/worker.rs` | Kol ile sanal kol arasındaki döngü |
| `src/hidhide.rs`, `src/driver.rs` | Gerçek kolu gizleme ve sürücü kurulumu |
| `src/watch.rs`, `src/chord.rs` | Öndeki oyun, pil, bildirimler ve Home kısayolları |
| `src/update.rs`, `src/release.rs`, `src/instance.rs` | Güncelleme ve tek kopya çalışma |
| `src/gui.rs`, `src/tray.rs` | Pencere ve tepsi simgesi |
| `src/i18n.rs` | Arayüz dili ve İngilizce metinler |

`vendor/eframe`, [eframe](https://github.com/emilk/egui) 0.31.1'in bekleme davranışı için tek satır değiştirilmiş kopyasıdır (MIT veya Apache-2.0).
