//! Ayar ve izleme penceresi.
use crate::i18n::{self, pct, tr, trf};
use crate::map::{Pad, Raw, XINPUT};
use crate::calib::{Calib, Done, DEFAULT_CENTER, ROUNDS};
use crate::settings::{self, Profile, Settings, Stick, CURVES, MAP, SOURCES, TARGETS};
use crate::shared::*;
use eframe::egui::*;

const BG: Color32 = Color32::from_rgb(0x14, 0x18, 0x1B);
const CARD: Color32 = Color32::from_rgb(0x1D, 0x23, 0x27);
const LINE: Color32 = Color32::from_rgb(0x43, 0x4F, 0x57);
const IDLE: Color32 = Color32::from_rgb(0x34, 0x3F, 0x46);
const TEXT: Color32 = Color32::from_rgb(0xE6, 0xEA, 0xEC);
const DIM: Color32 = Color32::from_rgb(0x9A, 0xA5, 0xAC);
const ACCENT: Color32 = Color32::from_rgb(0x4F, 0xC3, 0xB5);
const ON_ACCENT: Color32 = Color32::from_rgb(0x0C, 0x22, 0x1F);
const BAD: Color32 = Color32::from_rgb(0xF0, 0x85, 0x7C);

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Pad,
    Buttons,
    Analog,
    Options,
}

struct App {
    tab: Tab,
    s: Settings,
    dirty: bool,
    autostart: bool,
    error: Option<&'static str>,
    live: Option<(Raw, Pad)>,
    /// Düzenlenen profil
    edit: usize,
    confirm_delete: bool,
    /// "Oyun ekle" listesi: (exe, pencere başlığı)
    apps: Vec<(String, String)>,
    calib: Option<(Calib, std::time::Instant)>,
    done: Option<Done>,
}

pub fn run() -> Result<(), eframe::Error> {
    let icon = IconData { rgba: include_bytes!("../res/icon64.rgba").to_vec(), width: 64, height: 64 };
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_title("Stratus Bridge").with_inner_size([820.0, 720.0]).with_min_inner_size([760.0, 560.0]).with_icon(icon),
        renderer: eframe::Renderer::Glow,
        centered: true,
        ..Default::default()
    };
    let r = eframe::run_native("Stratus Bridge", options, Box::new(|cc| {
        style(&cc.egui_ctx);
        *CTX.lock().unwrap() = Some(cc.egui_ctx.clone());
        PENDING.store(false, std::sync::atomic::Ordering::SeqCst);
        // Oyundan gelindiyse o oyunun profili açılsın
        let s = settings::get();
        let edit = ACTIVE.load(std::sync::atomic::Ordering::Relaxed).min(s.profiles.len() - 1);
        Ok(Box::new(App {
            tab: first_tab(), s, dirty: false, autostart: platform::autostart(), error: None, live: None,
            edit, confirm_delete: false, apps: vec![], calib: None, done: None,
        }))
    }));
    *CTX.lock().unwrap() = None;
    r
}

#[cfg(windows)]
fn first_tab() -> Tab {
    Tab::Pad
}
#[cfg(not(windows))]
fn first_tab() -> Tab {
    match std::env::args().nth(2).as_deref() {
        Some("2") => Tab::Buttons,
        Some("3") => Tab::Analog,
        Some("4") => Tab::Options,
        _ => Tab::Pad,
    }
}

fn style(ctx: &Context) {
    ctx.set_theme(Theme::Dark);
    ctx.style_mut(|s| {
        for (t, size) in [(TextStyle::Body, 15.0), (TextStyle::Button, 15.0), (TextStyle::Small, 13.0), (TextStyle::Heading, 20.0)] {
            s.text_styles.insert(t, FontId::proportional(size));
        }
        s.interaction.selectable_labels = false;
        s.spacing.item_spacing = vec2(10.0, 8.0);
        s.spacing.button_padding = vec2(14.0, 7.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.slider_width = 190.0;
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.extreme_bg_color = IDLE;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT;
        v.slider_trailing_fill = true;
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(6);
            w.expansion = 0.0;
        }
        v.widgets.inactive.weak_bg_fill = IDLE;
        v.widgets.inactive.bg_fill = IDLE;
        v.widgets.hovered.weak_bg_fill = LINE;
        v.widgets.hovered.bg_fill = LINE;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, DIM);
        v.widgets.open.weak_bg_fill = LINE;
    });
}

fn card<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new().fill(CARD).corner_radius(10).inner_margin(16).show(ui, f).inner
}
fn dim(s: impl Into<String>) -> RichText {
    RichText::new(s).color(DIM)
}
fn primary(ui: &mut Ui, text: &str) -> Response {
    ui.add(Button::new(RichText::new(text).color(ON_ACCENT).strong()).fill(ACCENT))
}

impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        BG.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let before = self.s.clone();
        PENDING.store(false, std::sync::atomic::Ordering::SeqCst);
        let live = *LIVE.lock().unwrap();
        if live != self.live {
            // Veri akıyor: aradaki boşlukta girdilere yer kalacak biçimde kendi hızımızda çiz
            self.live = live;
            PENDING.store(true, std::sync::atomic::Ordering::SeqCst);
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        EDIT.store(self.edit, std::sync::atomic::Ordering::Relaxed);
        self.calibrate(ctx, live);

        TopBottomPanel::top("ust").frame(Frame::new().fill(BG).inner_margin(Margin { left: 24, right: 24, top: 18, bottom: 6 })).show_separator_line(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(RichText::new("Stratus Bridge").strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (text, [r, g, b]) = status();
                    ui.label(text);
                    let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 5.0, Color32::from_rgb(r, g, b));
                    if let Some(b) = battery() {
                        ui.add_space(8.0);
                        battery_icon(ui, b);
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 22.0;
                for (t, name) in [(Tab::Pad, tr("Kol")), (Tab::Buttons, tr("Tuşlar")), (Tab::Analog, tr("Analog ve tetik")), (Tab::Options, tr("Ayarlar"))] {
                    let on = self.tab == t;
                    let r = ui.add(Button::new(RichText::new(name).color(if on { TEXT } else { DIM })).frame(false));
                    if on {
                        let y = r.rect.bottom() + 2.0;
                        ui.painter().hline(r.rect.x_range(), y, Stroke::new(2.0_f32, ACCENT));
                    }
                    if r.clicked() {
                        self.tab = t;
                    }
                }
            });
        });

        CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(Margin { left: 24, right: 24, top: 12, bottom: 20 })).show(ctx, |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.driver(ui);
                update_banner(ui);
                self.news(ui);
                match self.tab {
                    Tab::Pad => self.pad_tab(ui, live),
                    Tab::Buttons => self.buttons_tab(ui, live),
                    Tab::Analog => self.analog_tab(ui, live),
                    Tab::Options => self.options_tab(ui),
                }
            });
        });

        // Değişiklik anında etkili olur; dosyaya sürükleme bitince yazılır.
        if self.s != before {
            *settings::CURRENT.lock().unwrap() = self.s.clone();
            if self.s.lang != before.lang {
                i18n::set(self.s.lang);
                drop_errors();
                platform::refresh_tray();
                ctx.request_repaint();
            }
            if self.s.hide != before.hide {
                platform::sync_hide();
            }
            self.dirty = true;
        }
        if self.dirty && !ctx.input(|i| i.pointer.any_down()) {
            self.dirty = false;
            self.error = (!settings::save()).then_some(tr("Ayarlar kaydedilemedi."));
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if self.dirty {
            settings::save();
        }
    }
}

impl App {
    /// Yalnızca sürücüyle ilgili yapılacak bir şey varsa görünür.
    fn driver(&mut self, ui: &mut Ui) {
        let inst = INSTALL.lock().unwrap()[VIGEM].clone();
        let need = matches!(state(), NO_BUS | BUS_ERROR);
        if !need && !matches!(inst, Install::Running | Install::Reboot) {
            return;
        }
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            match &inst {
                Install::Downloading(p) => {
                    ui.label(tr("Sürücü indiriliyor"));
                    ui.add(ProgressBar::new(*p).desired_height(8.0).fill(ACCENT));
                }
                Install::Running => {
                    ui.label(tr("Kurulum açıldı"));
                    ui.label(dim(tr("Windows izin isterse onayla ve kurulum penceresindeki adımları tamamla.")));
                }
                Install::Reboot => {
                    ui.label(tr("Sürücü kuruldu"));
                    ui.label(dim(tr("Kolu kullanmak için bilgisayarı yeniden başlat.")));
                }
                _ => {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(if state() == NO_BUS { tr("Kolun çalışması için bir sürücü gerekiyor") } else { tr("Sürücü yanıt vermiyor") }).strong());
                            ui.label(dim(tr("ViGEmBus 1.22.0, 6 MB. Geliştiricinin GitHub sayfasından indirilir.")));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let text = if matches!(inst, Install::Failed(_)) { tr("Tekrar dene") } else { tr("İndir ve kur") };
                            if primary(ui, text).clicked() {
                                platform::install(VIGEM);
                            }
                        });
                    });
                    if let Install::Failed(e) = &inst {
                        ui.label(RichText::new(e).color(BAD));
                    }
                }
            }
        });
        ui.add_space(4.0);
    }

    fn pad_tab(&mut self, ui: &mut Ui, live: Option<(Raw, Pad)>) {
        let pad = live.map(|l| l.1).unwrap_or_default();
        card(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 360.0), Sense::hover());
            draw_pad(ui.painter(), rect, &pad);
        });
        if state() == WAITING {
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                // Dar pencerede yazı düğmenin altına girmesin, alt satıra geçsin
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 38.0), Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(tr("Bluetooth ayarları")).clicked() {
                        platform::open_bluetooth();
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(Label::new(tr("Kolu aç. İlk kez bağlıyorsan Bluetooth ayarlarından \"SteelSeries Stratus+\" cihazını ekle.")).wrap());
                    });
                });
            });
        } else if matches!(state(), CONNECTED | CONNECTED_SHARED) {
            let p = self.s.profile(profile_index());
            ui.label(dim(trf("Oyunların gördüğü durum. Kullanılan profil: {}", &[&title(p)])));
        }
    }

    fn buttons_tab(&mut self, ui: &mut Ui, live: Option<(Raw, Pad)>) {
        let pressed = live.map_or(0, |l| l.0.pressed);
        self.profile_bar(ui);
        let p = &mut self.s.profiles[self.edit];
        ui.horizontal(|ui| {
            ui.label(dim(tr("Koldaki tuşun oyunda ne yapacağını seç. Bastığın tuş burada renklenir.")));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(p.map != MAP, Button::new(tr("Varsayılana dön"))).clicked() {
                    p.map = MAP;
                }
            });
        });
        ui.columns(2, |cols| {
            for (c, range) in [(0, 0..8), (1, 8..15)] {
                card(&mut cols[c], |ui| {
                    for i in range {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(72.0, 30.0), Sense::hover());
                            let on = pressed >> i & 1 == 1;
                            ui.painter().rect_filled(r, 6, if on { ACCENT } else { IDLE });
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, tr(SOURCES[i]), FontId::proportional(14.0), if on { ON_ACCENT } else { TEXT });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let cur = p.map[i];
                                let text = RichText::new(tr(TARGETS[cur as usize])).color(if cur as usize == i { TEXT } else { ACCENT });
                                ComboBox::from_id_salt(("hedef", i)).width(150.0).height(340.0).selected_text(text).show_ui(ui, |ui| {
                                    for (t, name) in TARGETS.iter().enumerate() {
                                        option(ui, &mut p.map[i], t as u8, tr(name));
                                    }
                                });
                            });
                        });
                    }
                });
            }
        });
    }

    fn analog_tab(&mut self, ui: &mut Ui, live: Option<(Raw, Pad)>) {
        let (raw, pad) = live.unwrap_or_default();
        self.profile_bar(ui);
        let p = &mut self.s.profiles[self.edit];
        ui.columns(2, |c| {
            stick_card(&mut c[0], tr("Sol analog"), &mut p.left, raw.l, (pad.lx, pad.ly));
            stick_card(&mut c[1], tr("Sağ analog"), &mut p.right, raw.r, (pad.rx, pad.ry));
        });
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.columns(2, |c| {
                let ui = &mut c[0];
                ui.label(RichText::new(tr("Tetikler")).strong());
                for (name, v) in [("LT", pad.lt), ("RT", pad.rt)] {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        ui.add(ProgressBar::new(v as f32 / 255.0).desired_height(10.0).desired_width(ui.available_width() - 50.0).fill(ACCENT));
                        ui.label(dim(pct(v as u32 * 100 / 255)));
                    });
                }
                let ui = &mut c[1];
                percent(ui, tr("Başlangıç noktası"), &mut p.trig_lo, 0..=45);
                percent(ui, tr("Tam basılı sayılma noktası"), &mut p.trig_hi, 50..=100);
            });
        });
        let d = Profile::default();
        let changed = (p.left, p.right, p.trig_lo, p.trig_hi) != (d.left, d.right, d.trig_lo, d.trig_hi);
        self.calib_card(ui, live.is_some());
        if ui.add_enabled(changed, Button::new(tr("Bu profili varsayılana döndür"))).clicked() {
            let p = &mut self.s.profiles[self.edit];
            (p.left, p.right, p.trig_lo, p.trig_hi) = (d.left, d.right, d.trig_lo, d.trig_hi);
        }
    }

    /// Hangi oyunun düzenlendiğini seçtirir; oyun ekler ve siler.
    fn profile_bar(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(dim(tr("Profil")));
                let before = self.edit;
                ComboBox::from_id_salt("profil").width(230.0).height(340.0).selected_text(title(&self.s.profiles[self.edit])).show_ui(ui, |ui| {
                    for (i, p) in self.s.profiles.iter().enumerate() {
                        let on = i == self.edit;
                        if ui.selectable_label(on, RichText::new(title(p)).color(if on { ON_ACCENT } else { TEXT })).clicked() {
                            self.edit = i;
                        }
                    }
                });
                if self.edit != before {
                    self.confirm_delete = false;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let menu = ui.menu_button(tr("Oyun ekle"), |ui| {
                        ui.set_min_width(300.0);
                        ui.label(dim(tr("Açık programlar")).small());
                        ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                            for (exe, title) in &self.apps {
                                let short: String = title.chars().take(38).collect();
                                if ui.button(RichText::new(short)).on_hover_text(exe).clicked() {
                                    self.edit = self.s.add(exe, title, self.edit);
                                    self.confirm_delete = false;
                                    ui.close_menu();
                                }
                            }
                        });
                        ui.label(dim(tr("Oyunu göremiyorsan önce oyunu aç, sonra buraya dön.")).small());
                    });
                    if menu.response.clicked() {
                        self.apps = platform::windows();
                    }
                    if self.edit > 0 {
                        let text = if self.confirm_delete { RichText::new(tr("Silmek için tekrar bas")).color(BAD) } else { RichText::new(tr("Sil")) };
                        if ui.button(text).clicked() {
                            if self.confirm_delete {
                                ACTIVE.store(0, std::sync::atomic::Ordering::Relaxed);
                                self.s.profiles.remove(self.edit);
                                self.edit = 0;
                            }
                            self.confirm_delete = !self.confirm_delete;
                            if self.edit == 0 {
                                self.confirm_delete = false;
                            }
                        }
                    }
                });
            });
            if self.edit == 0 {
                ui.label(dim(tr("Kendi profili olmayan bütün oyunlarda kullanılır.")).small());
            } else {
                ui.horizontal(|ui| {
                    ui.label(dim(tr("Ad")));
                    let p = &mut self.s.profiles[self.edit];
                    ui.add(TextEdit::singleline(&mut p.name).char_limit(60).desired_width(200.0));
                    ui.label(dim(trf("{} öndeyken kendiliğinden kullanılır.", &[&p.exe])).small());
                });
            }
        });
    }

    fn calibrate(&mut self, ctx: &Context, live: Option<(Raw, Pad)>) {
        let Some((c, t)) = &mut self.calib else { return };
        match live {
            None => self.calib = None,
            Some((raw, _)) => {
                if let Some(d) = c.tick(t.elapsed().as_millis() as u64, raw.axes) {
                    self.s.center = d.center;
                    self.done = Some(d);
                    self.calib = None;
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(30));
                }
            }
        }
    }

    fn calib_card(&mut self, ui: &mut Ui, connected: bool) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(tr("Analog kalibrasyonu")).strong());
                    if let Some((c, _)) = &self.calib {
                        let [l, r] = c.progress();
                        ui.label(trf("Her iki analogu {} kez sonuna kadar it ve bırak. Her bırakışta bir saniye bekle.", &[&ROUNDS]));
                        ui.label(RichText::new(trf("Sol {}     Sağ {}", &[&format!("{l}/{ROUNDS}"), &format!("{r}/{ROUNDS}")])).color(ACCENT));
                    } else if let Some(d) = self.done {
                        ui.label(trf("Merkez ayarlandı. Önerilen ölü bölge: sol {}, sağ {}", &[&pct(d.dead[0]), &pct(d.dead[1])]));
                    } else {
                        ui.label(dim(tr("Analog dokunmadan kayıyorsa merkezini yeniden ölçer. Bütün profillerde geçerlidir.")).small());
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.calib.is_some() {
                        if ui.button(tr("Vazgeç")).clicked() {
                            self.calib = None;
                        }
                    } else if let Some(d) = self.done {
                        if primary(ui, tr("Uygula")).clicked() {
                            let p = &mut self.s.profiles[self.edit];
                            (p.left.dead, p.right.dead) = (d.dead[0], d.dead[1]);
                            self.done = None;
                        }
                        if ui.button(tr("Kapat")).clicked() {
                            self.done = None;
                        }
                    } else {
                        if ui.add_enabled(connected, Button::new(tr("Kalibre et"))).on_disabled_hover_text(tr("Önce kolu bağla")).clicked() {
                            self.calib = Some((Calib::default(), std::time::Instant::now()));
                        }
                        if self.s.center != DEFAULT_CENTER && ui.button(tr("Sıfırla")).clicked() {
                            self.s.center = DEFAULT_CENTER;
                        }
                    }
                });
            });
        });
    }

    fn options_tab(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut on = self.autostart;
            if toggle(ui, &mut on, tr("Windows ile başlat"), tr("Pencere açılmadan, saatin yanında başlar.")) {
                self.error = (!platform::set_autostart(on)).then_some(tr("Başlangıç ayarı değiştirilemedi."));
                self.autostart = platform::autostart();
            }
            ui.add_space(6.0);
            toggle(ui, &mut self.s.close_to_tray, tr("Pencere kapanınca çalışmaya devam et"), tr("Kapalıysa pencereyi kapatmak programı da kapatır ve kol oyunda çalışmaz."));
            ui.add_space(6.0);
            toggle(ui, &mut self.s.notify, tr("Bildirimler"), tr("Kol bağlanınca, kopunca ve oyun profili devreye girince haber verir."));
            ui.add_space(6.0);
            toggle(ui, &mut self.s.shortcuts, tr("Home kısayolları"), tr("Home basılıyken: yukarı/aşağı ses, sol sessiz, sağ oynat/duraklat, X ekran görüntüsü."));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(tr("Dil"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let names = [tr("Otomatik"), i18n::NAMES[0], i18n::NAMES[1]];
                    ComboBox::from_id_salt("dil").width(140.0).selected_text(names[self.s.lang as usize]).show_ui(ui, |ui| {
                        for (i, n) in names.iter().enumerate() {
                            option(ui, &mut self.s.lang, i as u8, n);
                        }
                    });
                });
            });
            if let Some(e) = self.error {
                ui.label(RichText::new(e).color(BAD));
            }
        });
        self.hide_card(ui);
        self.update_card(ui);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            let row = |ui: &mut Ui, a: &str, b: &str| {
                ui.horizontal(|ui| {
                    ui.label(dim(a));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(b));
                });
            };
            row(ui, tr("Sürücü (ViGEmBus)"), match state() {
                NO_BUS => tr("Kurulu değil"),
                BUS_ERROR => tr("Yanıt vermiyor"),
                STARTING => tr("Denetleniyor"),
                _ => tr("Çalışıyor"),
            });
            let b = match (battery(), state()) {
                (Some(b), _) => pct(b),
                (None, CONNECTED | CONNECTED_SHARED) => tr("Windows bu kol için bilgi vermiyor").into(),
                _ => tr("Kol bağlı değil").into(),
            };
            row(ui, tr("Pil"), &b);
        });
    }

    /// Güncellemeden sonra, "Tamam" denene kadar görünür.
    fn news(&mut self, ui: &mut Ui) {
        let notes = if i18n::english() {
            include_str!(concat!("../notlar/en/v", env!("CARGO_PKG_VERSION"), ".md"))
        } else {
            include_str!(concat!("../notlar/v", env!("CARGO_PKG_VERSION"), ".md"))
        };
        if self.s.seen == env!("CARGO_PKG_VERSION") {
            return;
        }
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(trf("{} sürümüne güncellendi", &[&env!("CARGO_PKG_VERSION")])).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary(ui, tr("Tamam")).clicked() {
                        self.s.seen = env!("CARGO_PKG_VERSION").into();
                    }
                });
            });
            for l in notes.lines().filter_map(|l| l.strip_prefix("- ")) {
                let l = l.replace(['*', '`'], "");
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new("•").color(ACCENT));
                    ui.add(Label::new(dim(l)).wrap());
                });
            }
        });
        ui.add_space(4.0);
    }

    fn update_card(&mut self, ui: &mut Ui) {
        let u = UPDATE.lock().unwrap().clone();
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            toggle(ui, &mut self.s.auto_update, tr("Otomatik güncelle"), tr("Yeni sürüm arka planda iner; pencere ve kol kapalıyken kurulur."));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(trf("Sürüm {}", &[&env!("CARGO_PKG_VERSION")]));
                    let text = match &u {
                        Update::Checking => tr("Denetleniyor"),
                        Update::Latest => tr("En yeni sürümü kullanıyorsun"),
                        Update::Downloading(_) => tr("Yeni sürüm indiriliyor"),
                        Update::Ready(_) => tr("Yeni sürüm hazır"),
                        Update::Idle | Update::Failed(_) => tr("GitHub'daki sürümle karşılaştırılır"),
                    };
                    ui.label(dim(text).small());
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let busy = matches!(u, Update::Checking | Update::Downloading(_) | Update::Ready(_));
                    if ui.add_enabled(!busy, Button::new(tr("Güncellemeleri denetle"))).clicked() {
                        platform::check_update();
                    }
                });
            });
            match &u {
                Update::Downloading(p) => {
                    ui.add(ProgressBar::new(*p).desired_height(8.0).fill(ACCENT));
                }
                Update::Failed(e) => {
                    ui.label(RichText::new(e).color(BAD));
                }
                _ => {}
            }
        });
    }

    fn hide_card(&mut self, ui: &mut Ui) {
        const TITLE: &str = "Gerçek kolu diğer programlardan gizle";
        const HELP: &str = "Steam ve oyunlar yalnızca Xbox kolunu görür, tuşlar çift algılanmaz.";
        let inst = INSTALL.lock().unwrap()[HIDHIDE].clone();
        let h = HIDE.load(std::sync::atomic::Ordering::Relaxed);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            match &inst {
                Install::Downloading(p) => {
                    ui.label(tr("HidHide indiriliyor"));
                    ui.add(ProgressBar::new(*p).desired_height(8.0).fill(ACCENT));
                }
                Install::Running => {
                    ui.label(tr("Kurulum açıldı"));
                    ui.label(dim(tr("Açık işlerini kaydet; kurulum bilgisayarı yeniden başlatmak isteyebilir.")));
                }
                _ if h == H_NONE && inst == Install::Reboot => {
                    ui.label(tr("HidHide kuruldu"));
                    ui.label(dim(tr("Gizlemenin başlaması için bilgisayarı yeniden başlat.")));
                }
                _ if h == H_NONE => {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(tr(TITLE));
                            ui.label(dim(tr(HELP)).small());
                            ui.label(dim(tr("HidHide 1.5.230 gerekir, 8 MB. Kurulumdan sonra bilgisayar yeniden başlatılır.")).small());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary(ui, if matches!(inst, Install::Failed(_)) { tr("Tekrar dene") } else { tr("İndir ve kur") }).clicked() {
                                self.s.hide = true;
                                platform::install(HIDHIDE);
                            }
                        });
                    });
                    if let Install::Failed(e) = &inst {
                        ui.label(RichText::new(e).color(BAD));
                    }
                }
                _ => {
                    toggle(ui, &mut self.s.hide, tr(TITLE), tr(HELP));
                    if self.s.hide {
                        let (text, color) = match h {
                            H_ACTIVE => (tr("Etkin"), ACCENT),
                            H_RECONNECT => (tr("Kolu bir kez kapatıp aç. Steam açıksa onu da yeniden başlat."), TEXT),
                            H_BUSY => (tr("HidHide yanıt vermedi. HidHide penceresi açıksa kapat, sonra kolu kapatıp aç."), BAD),
                            _ => (tr("Kol bağlanınca etkinleşir"), DIM),
                        };
                        ui.label(RichText::new(text).color(color));
                    }
                }
            }
        });
    }
}

/// Pil simgesi ve yüzdesi (sağdan sola dizilir)
fn battery_icon(ui: &mut Ui, b: u32) {
    let color = if b <= 15 { BAD } else { TEXT };
    ui.label(RichText::new(pct(b)).color(color));
    let (r, _) = ui.allocate_exact_size(vec2(25.0, 12.0), Sense::hover());
    let p = ui.painter();
    let body = Rect::from_min_size(r.min, vec2(22.0, 12.0));
    p.rect_stroke(body, 3, Stroke::new(1.0_f32, DIM), StrokeKind::Inside);
    p.rect_filled(Rect::from_center_size(pos2(r.right() - 1.5, r.center().y), vec2(2.0, 5.0)), 1, DIM);
    let inner = body.shrink(2.5);
    p.rect_filled(Rect::from_min_size(inner.min, vec2(inner.width() * b as f32 / 100.0, inner.height())), 1, color);
}

/// Yeni sürüm hazırsa her sekmede görünür.
fn update_banner(ui: &mut Ui) {
    let Update::Ready(v) = UPDATE.lock().unwrap().clone() else { return };
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(trf("Stratus Bridge {} hazır", &[&v])).strong());
                ui.label(dim(tr("Kol birkaç saniye kopar, sonra kendiliğinden bağlanır.")));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if primary(ui, tr("Yeniden başlat")).clicked() {
                    platform::restart();
                }
            });
        });
    });
    ui.add_space(4.0);
}

/// Profilin görünen adı; Genel'in adı dile göre değişir
fn title(p: &Profile) -> String {
    if p.exe.is_empty() { tr("Genel").into() } else { p.name.clone() }
}

fn option(ui: &mut Ui, cur: &mut u8, v: u8, name: &str) {
    let on = *cur == v;
    if ui.selectable_label(on, RichText::new(name).color(if on { ON_ACCENT } else { TEXT })).clicked() {
        *cur = v;
    }
}

fn toggle(ui: &mut Ui, on: &mut bool, title: &str, help: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(title);
            ui.label(dim(help).small());
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (r, mut resp) = ui.allocate_exact_size(vec2(44.0, 24.0), Sense::click());
            if resp.clicked() {
                *on = !*on;
                changed = true;
                resp.mark_changed();
            }
            let t = ui.ctx().animate_bool_responsive(resp.id, *on);
            let p = ui.painter();
            p.rect_filled(r, 12, if *on { ACCENT } else { LINE });
            if resp.hovered() || resp.has_focus() {
                p.rect_stroke(r, 12, Stroke::new(1.0_f32, DIM), StrokeKind::Outside);
            }
            p.circle_filled(pos2(lerp(r.left() + 12.0..=r.right() - 12.0, t), r.center().y), 8.0, if *on { ON_ACCENT } else { TEXT });
        });
    });
    changed
}

fn percent(ui: &mut Ui, name: &str, v: &mut u32, range: std::ops::RangeInclusive<u32>) {
    ui.label(dim(name));
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = ui.available_width() - 60.0;
        ui.add(Slider::new(v, range).show_value(false));
        ui.label(pct(*v));
    });
}

fn stick_card(ui: &mut Ui, name: &str, s: &mut Stick, raw: (f32, f32), out: (i16, i16)) {
    card(ui, |ui| {
        ui.label(RichText::new(name).strong());
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 132.0), Sense::hover());
        let (c, r) = (rect.center(), 62.0);
        let p = ui.painter();
        p.circle(c, r, BG, Stroke::new(1.0_f32, LINE));
        p.hline(c.x - r..=c.x + r, c.y, Stroke::new(1.0_f32, IDLE));
        p.vline(c.x, c.y - r..=c.y + r, Stroke::new(1.0_f32, IDLE));
        p.circle(c, r * s.dead as f32 / 100.0, LINE, Stroke::NONE);
        let at = |x: f32, y: f32| {
            let v = vec2(x, -y);
            c + v * r / v.length().max(1.0)
        };
        p.circle_stroke(at(raw.0, raw.1), 5.0, Stroke::new(1.5_f32, DIM));
        p.circle_filled(at(out.0 as f32 / 32767.0, out.1 as f32 / 32767.0), 5.0, ACCENT);
        percent(ui, tr("Ölü bölge"), &mut s.dead, 0..=40);
        ui.label(dim(tr("Tepki")));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (i, n) in CURVES.iter().enumerate() {
                let on = s.curve as usize == i;
                let b = Button::new(RichText::new(tr(n)).color(if on { ON_ACCENT } else { TEXT })).fill(if on { ACCENT } else { IDLE });
                if ui.add(b).clicked() {
                    s.curve = i as u8;
                }
            }
        });
        toggle(ui, &mut s.invert_y, tr("Dikey ekseni ters çevir"), tr("Yukarı itince aşağı gider."));
    });
}

/// Genel bir oyun kolu çizimi; oyuna giden durumu gösterir.
fn draw_pad(p: &Painter, area: Rect, pad: &Pad) {
    let k = (area.height() / 360.0).min(area.width() / 640.0);
    let o = area.center();
    let at = |x: f32, y: f32| o + vec2(x, y) * k;
    let down = |t: usize| pad.buttons & XINPUT[t] != 0;
    let fill = |on: bool| if on { ACCENT } else { IDLE };
    let ink = |on: bool| if on { ON_ACCENT } else { TEXT };
    let label = |pos: Pos2, s: &str, size: f32, c: Color32| {
        p.text(pos, Align2::CENTER_CENTER, s, FontId::proportional(size * k), c);
    };

    // Tetikler: basıldıkça dolar
    for (x, v, n) in [(-175.0, pad.lt, "LT"), (175.0, pad.rt, "RT")] {
        let r = Rect::from_center_size(at(x, -158.0), vec2(120.0, 26.0) * k);
        p.rect_filled(r, 6, IDLE);
        let f = v as f32 / 255.0;
        p.rect_filled(Rect::from_min_size(r.min, vec2(r.width() * f, r.height())), 6, ACCENT);
        label(r.center(), n, 14.0, ink(f > 0.5));
    }
    for (x, t, n) in [(-175.0, 4, "LB"), (175.0, 5, "RB")] {
        let r = Rect::from_center_size(at(x, -124.0), vec2(120.0, 24.0) * k);
        p.rect_filled(r, 6, fill(down(t)));
        label(r.center(), n, 14.0, ink(down(t)));
    }

    // Gövde
    let body = Color32::from_rgb(0x27, 0x30, 0x36);
    for side in [-1.0, 1.0] {
        p.add(Shape::line(vec![at(side * 205.0, 20.0), at(side * 228.0, 122.0)], Stroke::new(88.0 * k, body)));
        p.circle_filled(at(side * 228.0, 122.0), 44.0 * k, body);
    }
    p.rect_filled(Rect::from_center_size(at(0.0, -2.0), vec2(520.0, 206.0) * k), (80.0 * k) as u8, body);

    // Analoglar
    for (x, y, sx, sy, t, n) in [(-165.0, -30.0, pad.lx, pad.ly, 9, "L3"), (80.0, 44.0, pad.rx, pad.ry, 10, "R3")] {
        let c = at(x, y);
        p.circle(c, 42.0 * k, BG, Stroke::new(1.0_f32, LINE));
        let d = c + vec2(sx as f32, -(sy as f32)) / 32767.0 * 16.0 * k;
        let moved = sx != 0 || sy != 0;
        p.circle(d, 25.0 * k, fill(down(t)), Stroke::new(2.0_f32, if moved { ACCENT } else { LINE }));
        label(d, n, 13.0, ink(down(t)));
    }

    // Yön tuşları
    let c = at(-80.0, 44.0);
    for (t, dx, dy) in [(11, 0.0, -1.0), (12, 0.0, 1.0), (13, -1.0, 0.0), (14, 1.0, 0.0)] {
        let v = vec2(dx, dy);
        let r = Rect::from_center_size(c + v * 25.0 * k, Vec2::splat(25.0 * k));
        p.rect_filled(r, 4, fill(down(t)));
        let m = r.center();
        let side = vec2(-dy, dx);
        p.add(Shape::convex_polygon(vec![m + v * 5.0 * k, m + (side * 5.0 - v * 4.0) * k, m - (side * 5.0 + v * 4.0) * k], ink(down(t)), Stroke::NONE));
    }

    // A B X Y
    for (t, n, dx, dy) in [(0, "A", 0.0, 1.0), (1, "B", 1.0, 0.0), (2, "X", -1.0, 0.0), (3, "Y", 0.0, -1.0)] {
        let m = at(165.0 + dx * 32.0, -30.0 + dy * 32.0);
        p.circle_filled(m, 18.0 * k, fill(down(t)));
        label(m, n, 16.0, ink(down(t)));
    }

    // Orta tuşlar
    for (x, t, n) in [(-48.0, 6, "Back"), (48.0, 7, "Start")] {
        let r = Rect::from_center_size(at(x, -40.0), vec2(46.0, 22.0) * k);
        p.rect_filled(r, 11, fill(down(t)));
        label(r.center(), n, 12.0, ink(down(t)));
    }
    p.circle_filled(at(0.0, -72.0), 17.0 * k, fill(down(8)));
    p.circle_stroke(at(0.0, -72.0), 7.0 * k, Stroke::new(2.0_f32, ink(down(8))));
}

#[cfg(windows)]
mod platform {
    pub use crate::driver::install;
    pub use crate::update::{check_now as check_update, restart};
    pub fn sync_hide() {
        std::thread::spawn(crate::hidhide::sync);
    }
    pub use crate::tray::refresh as refresh_tray;
    pub use crate::watch::windows;
    pub use crate::win::{autostart, open_bluetooth, set_autostart};
}
#[cfg(not(windows))]
mod platform {
    pub fn install(_: usize) {}
    pub fn sync_hide() {}
    pub fn refresh_tray() {}
    pub fn windows() -> Vec<(String, String)> {
        vec![("yaris.exe".into(), "Yarış oyunu".into())]
    }
    pub fn check_update() {}
    pub fn restart() {}
    pub fn open_bluetooth() {}
    pub fn autostart() -> bool {
        false
    }
    pub fn set_autostart(_: bool) -> bool {
        true
    }
}
