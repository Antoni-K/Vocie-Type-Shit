//! Okno programu (egui / eframe).

use crate::devices::{self, Backend, Device, LinuxVirtualMic, VB_CABLE_URL};
use crate::dsp::{FilterKind, VoiceSettings};
use crate::engine::Engine;
use crate::presets::PRESETS;
use crate::soundboard::{self, Cache, Sound};
use eframe::egui::{self, Color32, Key, RichText};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Config {
    settings: Option<VoiceSettings>,
    preset: Option<String>,
    input: Option<String>,
    output: Option<String>,
    monitor_dev: Option<String>,
    monitor: bool,
    sound_volume: Option<f32>,
    fx_on_sounds: bool,
}

fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("glosmod").join("settings.json"))
}

impl Config {
    fn load() -> Self {
        config_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    fn save(&self) {
        if let Some(p) = config_path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _ = std::fs::write(p, serde_json::to_string_pretty(self).unwrap_or_default());
        }
    }
}

const KEYS: [Key; 10] = [
    Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5,
    Key::Num6, Key::Num7, Key::Num8, Key::Num9, Key::Num0,
];
const FKEYS: [Key; 12] = [
    Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6,
    Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12,
];

pub struct App {
    engine: Engine,
    use_pulse: bool,
    vmic: Option<LinuxVirtualMic>,
    inputs: Vec<Device>,
    outputs: Vec<Device>,
    sel_in: usize,
    sel_out: usize,
    sel_mon: usize,
    monitor: bool,
    settings: VoiceSettings,
    preset: Option<&'static str>,
    message: Option<String>,
    cfg: Config,
    sound_dir: PathBuf,
    sounds: Vec<Sound>,
    cache: Cache,
    sound_volume: f32,
    fx_on_sounds: bool,
    frames: u32,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.selection.bg_fill = Color32::from_rgb(124, 92, 255);
        cc.egui_ctx.set_visuals(visuals);

        let use_pulse = devices::pulse_available();
        let cfg = Config::load();
        let mut app = Self {
            engine: Engine::new(),
            use_pulse,
            vmic: use_pulse.then(LinuxVirtualMic::default),
            inputs: vec![],
            outputs: vec![],
            sel_in: 0,
            sel_out: 0,
            sel_mon: 0,
            monitor: cfg.monitor,
            settings: cfg.settings.unwrap_or_default(),
            preset: cfg
                .preset
                .as_deref()
                .and_then(|p| PRESETS.iter().find(|(n, _)| *n == p).map(|(n, _)| *n)),
            message: None,
            sound_dir: soundboard::sounds_dir(),
            sounds: vec![],
            cache: Cache::default(),
            sound_volume: cfg.sound_volume.unwrap_or(1.0),
            fx_on_sounds: cfg.fx_on_sounds,
            frames: 0,
            cfg,
        };
        app.sounds = soundboard::scan(&app.sound_dir);
        app.engine.shared.set_sound_volume(app.sound_volume);
        app.engine.shared.fx_on_sounds.store(app.fx_on_sounds, Ordering::Relaxed);
        if app.cfg.settings.is_none() {
            app.apply_preset(0);
        }
        app.refresh_devices();
        app.push_settings();
        app
    }

    fn monitors(&self) -> Vec<&Device> {
        self.outputs.iter().filter(|d| !d.is_virtual).collect()
    }

    fn refresh_devices(&mut self) {
        let keep = |list: &[Device], idx: usize, saved: &Option<String>| {
            list.get(idx).map(Device::key).or_else(|| saved.clone())
        };
        let ki = keep(&self.inputs, self.sel_in, &self.cfg.input);
        let ko = keep(&self.outputs, self.sel_out, &self.cfg.output);
        let km = self.monitors().get(self.sel_mon).map(|d| d.key()).or_else(|| self.cfg.monitor_dev.clone());
        match devices::list_devices(self.use_pulse) {
            Ok((i, o)) => {
                self.inputs = i;
                self.outputs = o;
            }
            Err(e) => self.message = Some(format!("Nie mogę pobrać listy urządzeń: {e:#}")),
        }
        let find = |list: &[&Device], k: &Option<String>| {
            k.as_ref().and_then(|k| list.iter().position(|d| &d.key() == k)).unwrap_or(0)
        };
        self.sel_in = find(&self.inputs.iter().collect::<Vec<_>>(), &ki);
        self.sel_out = find(&self.outputs.iter().collect::<Vec<_>>(), &ko);
        self.sel_mon = find(&self.monitors(), &km);
    }

    fn push_settings(&self) {
        *self.engine.shared.settings.lock().unwrap() = self.settings;
    }

    fn apply_preset(&mut self, i: usize) {
        let (name, make) = PRESETS[i];
        let keep = self.settings;
        self.settings = VoiceSettings { gate_db: keep.gate_db, volume: keep.volume, ..make() };
        self.preset = Some(name);
        self.push_settings();
    }

    fn start(&mut self) {
        let (Some(inp), Some(out)) = (self.inputs.get(self.sel_in).cloned(), self.outputs.get(self.sel_out).cloned())
        else {
            self.message = Some("Wybierz mikrofon i wyjście.".into());
            return;
        };
        let mon = self.monitors().get(self.sel_mon).map(|d| (*d).clone());
        let res = (|| -> anyhow::Result<()> {
            if let (Some(v), true) = (self.vmic.as_mut(), out.is_virtual) {
                v.ensure()?;
            }
            let app_mon = mon.as_ref().filter(|m| self.monitor && m.backend == Backend::Cpal);
            self.engine.start(&inp, &out, app_mon)?;
            Ok(())
        })();
        match res {
            Ok(()) => {
                self.message = None;
                self.apply_linux_monitor();
                self.save();
            }
            Err(e) => self.message = Some(format!("{e:#}")),
        }
    }

    fn stop(&mut self) {
        self.engine.stop();
        if let Some(v) = self.vmic.as_mut() {
            let _ = v.set_monitor(None);
        }
    }

    fn apply_linux_monitor(&mut self) {
        let out_virtual = self.outputs.get(self.sel_out).is_some_and(|d| d.is_virtual);
        let mon = self.monitors().get(self.sel_mon).map(|d| d.id.clone());
        let want = self.engine.running() && self.monitor && out_virtual;
        if let Some(v) = self.vmic.as_mut() {
            if let Err(e) = v.set_monitor(if want { mon.as_deref() } else { None }) {
                self.message = Some(format!("Odsłuch: {e:#}"));
            }
        }
    }

    fn on_monitor_changed(&mut self) {
        if !self.engine.running() {
            return;
        }
        if self.vmic.is_some() {
            self.apply_linux_monitor();
        } else {
            // Windows/macOS: odsłuch jest częścią silnika – restart
            self.stop();
            self.start();
        }
    }

    fn save(&mut self) {
        self.cfg.settings = Some(self.settings);
        self.cfg.preset = self.preset.map(str::to_owned);
        self.cfg.input = self.inputs.get(self.sel_in).map(Device::key);
        self.cfg.output = self.outputs.get(self.sel_out).map(Device::key);
        self.cfg.monitor_dev = self.monitors().get(self.sel_mon).map(|d| d.key());
        self.cfg.monitor = self.monitor;
        self.cfg.sound_volume = Some(self.sound_volume);
        self.cfg.fx_on_sounds = self.fx_on_sounds;
        self.cfg.save();
    }

    fn play_sound(&mut self, i: usize) {
        let Some(snd) = self.sounds.get(i).cloned() else { return };
        if !self.engine.running() {
            self.message = Some("Najpierw kliknij Start – dźwięki lecą przez wirtualny mikrofon.".into());
            return;
        }
        match self.cache.get(&snd.path, self.engine.in_rate) {
            Ok(data) => self.engine.toggle_sound(&snd.name, data),
            Err(e) => self.message = Some(format!("{}: {e:#}", snd.name)),
        }
    }

    fn refresh_sounds(&mut self) {
        self.cache.clear();
        self.sounds = soundboard::scan(&self.sound_dir);
    }

    fn ui_soundboard(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Otwórz folder").clicked() {
                soundboard::open_folder(&self.sound_dir);
            }
            if ui.button("Odśwież").clicked() {
                self.refresh_sounds();
            }
            if ui.button("■ Zatrzymaj dźwięki").clicked() {
                self.engine.stop_sounds();
            }
            ui.label("Głośność");
            if ui
                .add(egui::Slider::new(&mut self.sound_volume, 0.0..=2.0)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)))
                .changed()
            {
                self.engine.shared.set_sound_volume(self.sound_volume);
            }
            if ui.checkbox(&mut self.fx_on_sounds, "Efekty głosu na dźwiękach").changed() {
                self.engine.shared.fx_on_sounds.store(self.fx_on_sounds, Ordering::Relaxed);
            }
        });
        if self.sounds.is_empty() {
            ui.label(
                RichText::new(format!(
                    "Brak dźwięków. Przeciągnij pliki mp3 / wav / ogg / flac na to okno \
                     albo wrzuć je do folderu {}",
                    self.sound_dir.display()
                ))
                .weak(),
            );
            return;
        }
        let w = (ui.available_width() - 4.0 * ui.spacing().item_spacing.x) / 5.0;
        let mut clicked = None;
        egui::Grid::new("sounds").spacing([ui.spacing().item_spacing.x, 6.0]).show(ui, |ui| {
            for (i, snd) in self.sounds.iter().enumerate() {
                let progress = self.engine.sound_progress(&snd.name);
                let key = if i < 12 { format!("  (F{})", i + 1) } else { String::new() };
                let text = format!("{}{}{}", if progress.is_some() { "▶ " } else { "" }, snd.name, key);
                ui.vertical(|ui| {
                    let r = ui.add_sized([w, 30.0], egui::SelectableLabel::new(progress.is_some(), text));
                    if r.clicked() {
                        clicked = Some(i);
                    }
                    r.on_hover_text("Kliknij, żeby zagrać. Kliknij znowu, żeby zatrzymać.");
                    ui.add(egui::ProgressBar::new(progress.unwrap_or(0.0)).desired_width(w).desired_height(3.0));
                });
                if i % 5 == 4 {
                    ui.end_row();
                }
            }
        });
        if let Some(i) = clicked {
            self.play_sound(i);
        }
    }

    // -------------------------------------------------------------------
    fn ui_devices(&mut self, ui: &mut egui::Ui) {
        let running = self.engine.running();
        egui::Grid::new("dev").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Mikrofon:");
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!running, |ui| {
                    combo(ui, "in", &self.inputs.iter().collect::<Vec<_>>(), &mut self.sel_in, 420.0);
                });
                if ui.button("Odśwież").clicked() {
                    self.refresh_devices();
                }
            });
            ui.end_row();

            ui.label("Wyjście:");
            ui.add_enabled_ui(!running, |ui| {
                combo(ui, "out", &self.outputs.iter().collect::<Vec<_>>(), &mut self.sel_out, 420.0);
            });
            ui.end_row();

            let mut changed = ui.checkbox(&mut self.monitor, "Odsłuch").changed();
            let mons: Vec<Device> = self.monitors().into_iter().cloned().collect();
            changed |= combo(ui, "mon", &mons.iter().collect::<Vec<_>>(), &mut self.sel_mon, 420.0);
            if changed {
                self.on_monitor_changed();
            }
            ui.end_row();
        });

        let hint = if self.use_pulse {
            "Wyjście: „Wirtualny mikrofon Glosmod”. W Discordzie / grze ustaw mikrofon „Glosmod-Mikrofon” \
             (program sam go tworzy przy starcie)."
                .to_owned()
        } else if self.outputs.iter().any(|d| d.is_virtual) {
            "Wyjście: „CABLE Input”. W Discordzie / grze ustaw mikrofon „CABLE Output”.".to_owned()
        } else {
            String::new()
        };
        if hint.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(Color32::from_rgb(255, 190, 80), "Nie znaleziono wirtualnego kabla. Zainstaluj darmowy");
                ui.hyperlink_to("VB-Audio Virtual Cable", VB_CABLE_URL);
                ui.label("i wybierz „CABLE Input” jako wyjście.");
            });
        } else {
            ui.label(RichText::new(hint).weak());
        }
    }

    fn ui_presets(&mut self, ui: &mut egui::Ui) {
        let w = (ui.available_width() - 4.0 * ui.spacing().item_spacing.x) / 5.0;
        let mut clicked = None;
        egui::Grid::new("presets").spacing([ui.spacing().item_spacing.x, 6.0]).show(ui, |ui| {
            for (i, (name, _)) in PRESETS.iter().enumerate() {
                let sel = self.preset == Some(*name);
                let text = if i < 10 { format!("{name}  ({})", (i + 1) % 10) } else { name.to_string() };
                if ui.add_sized([w, 32.0], egui::SelectableLabel::new(sel, text)).clicked() {
                    clicked = Some(i);
                }
                if i % 5 == 4 {
                    ui.end_row();
                }
            }
        });
        if let Some(i) = clicked {
            self.apply_preset(i);
        }
    }

    fn ui_sliders(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.settings;
        let mut fx = false; // zmiana efektu -> odznacz preset
        let mut any = false;
        let pct = |v: f64, _r: std::ops::RangeInclusive<usize>| format!("{:.0}%", v * 100.0);
        egui::Grid::new("sliders").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            let mut row = |ui: &mut egui::Ui, label: &str, slider: egui::Slider, is_fx: bool| {
                ui.label(label);
                if ui.add(slider).changed() {
                    any = true;
                    fx |= is_fx;
                }
            };
            row(ui, "Wysokość", egui::Slider::new(&mut s.pitch, -12.0..=12.0).step_by(1.0).suffix(" półt."), true);
            row(ui, "Przester", egui::Slider::new(&mut s.drive, 0.0..=1.0).custom_formatter(pct), true);
            ui.end_row();
            row(ui, "Robot", egui::Slider::new(&mut s.robot, 0.0..=1.0).custom_formatter(pct), true);
            row(ui, "Metal / kosmita", egui::Slider::new(&mut s.ring_mix, 0.0..=1.0).custom_formatter(pct), true);
            ui.end_row();
            row(ui, "8-bit", egui::Slider::new(&mut s.crush, 0.0..=1.0).custom_formatter(pct), true);
            row(ui, "Chorus", egui::Slider::new(&mut s.chorus, 0.0..=1.0).custom_formatter(pct), true);
            ui.end_row();
            row(ui, "Echo", egui::Slider::new(&mut s.echo, 0.0..=1.0).custom_formatter(pct), true);
            row(ui, "Pogłos", egui::Slider::new(&mut s.reverb, 0.0..=1.0).custom_formatter(pct), true);
            ui.end_row();
            row(ui, "Wielkość sali", egui::Slider::new(&mut s.room, 0.0..=1.0).custom_formatter(pct), true);
            row(ui, "Bramka szumów", egui::Slider::new(&mut s.gate_db, -80.0..=-20.0).suffix(" dB"), false);
            ui.end_row();
            row(ui, "Głośność", egui::Slider::new(&mut s.volume, 0.0..=2.0).custom_formatter(pct), false);
            ui.label("Filtr");
            egui::ComboBox::from_id_salt("filter").selected_text(s.filter.label()).show_ui(ui, |ui| {
                for k in FilterKind::ALL {
                    if ui.selectable_value(&mut s.filter, k, k.label()).changed() {
                        any = true;
                        fx = true;
                    }
                }
            });
            ui.end_row();
        });
        if fx {
            self.preset = None;
        }
        if any {
            self.push_settings();
        }
    }
}

/// Lista rozwijana urządzeń. Zwraca true przy zmianie.
fn combo(ui: &mut egui::Ui, id: &str, list: &[&Device], sel: &mut usize, width: f32) -> bool {
    let text = list.get(*sel).map(|d| label(d)).unwrap_or_else(|| "—".into());
    let mut changed = false;
    egui::ComboBox::from_id_salt(id).width(width).selected_text(text).show_ui(ui, |ui| {
        for (i, d) in list.iter().enumerate() {
            changed |= ui.selectable_value(sel, i, label(d)).changed();
        }
    });
    changed
}

fn label(d: &Device) -> String {
    if d.is_virtual {
        format!("★ {}", d.label)
    } else {
        d.label.clone()
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // skróty klawiszowe 1..0
        let pressed = ctx.input(|i| KEYS.iter().position(|k| i.key_pressed(*k)));
        if let Some(i) = pressed.filter(|&i| i < PRESETS.len()) {
            self.apply_preset(i);
        }
        let fpressed = ctx.input(|i| FKEYS.iter().position(|k| i.key_pressed(*k)));
        if let Some(i) = fpressed {
            self.play_sound(i);
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !dropped.is_empty() {
            let n = soundboard::import(&self.sound_dir, &dropped);
            self.message = Some(if n > 0 {
                format!("Dodano dźwięki: {n}")
            } else {
                "Obsługiwane pliki: mp3, wav, ogg, flac".into()
            });
            self.refresh_sounds();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
          egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(2.0);
            ui.group(|ui| self.ui_devices(ui));
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                let running = self.engine.running();
                let w = ui.available_width();
                let txt = if running { "■  Stop" } else { "▶  Start" };
                if ui.add_sized([w * 0.65, 40.0], egui::Button::new(RichText::new(txt).size(18.0))).clicked() {
                    if running {
                        self.stop()
                    } else {
                        self.start()
                    }
                }
                let mut bypass = self.engine.shared.bypass.load(Ordering::Relaxed);
                if ui.add_sized([ui.available_width(), 40.0], egui::SelectableLabel::new(bypass, "Bez efektów")).clicked() {
                    bypass = !bypass;
                    self.engine.shared.bypass.store(bypass, Ordering::Relaxed);
                }
            });

            let sh = &self.engine.shared;
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 120.0) / 2.0;
                ui.label("Wejście");
                ui.add(egui::ProgressBar::new(sh.in_peak().min(1.0)).desired_width(w).desired_height(8.0));
                ui.label("Wyjście");
                ui.add(egui::ProgressBar::new(sh.out_peak().min(1.0)).desired_width(w).desired_height(8.0));
            });

            let status = if self.engine.running() {
                let mut t = format!(
                    "Działa · wejście {} Hz · wyjście {} Hz · opóźnienie ≈ {:.0} ms",
                    self.engine.in_rate,
                    self.engine.out_rate,
                    self.engine.latency_ms()
                );
                if let Some(e) = sh.error.lock().unwrap().as_ref() {
                    t += &format!(" · {e}");
                }
                t
            } else {
                "Zatrzymany".into()
            };
            ui.label(status);
            if let Some(m) = &self.message {
                ui.colored_label(Color32::from_rgb(255, 110, 110), m);
            }

            ui.add_space(6.0);
            ui.label(RichText::new("Głosy").strong());
            ui.group(|ui| self.ui_presets(ui));
            ui.add_space(6.0);
            ui.label(RichText::new("Własne ustawienia").strong());
            ui.group(|ui| self.ui_sliders(ui));
            ui.add_space(6.0);
            ui.label(RichText::new("Soundboard").strong());
            ui.group(|ui| self.ui_soundboard(ui));
          });
        });

        ctx.request_repaint_after(Duration::from_millis(33));
        self.screenshot_mode(ctx);
    }
}

impl App {
    /// GLOSMOD_SCREENSHOT=plik.ppm: zapisuje zrzut okna i zamyka program (do dokumentacji).
    fn screenshot_mode(&mut self, ctx: &egui::Context) {
        let Some(path) = std::env::var_os("GLOSMOD_SCREENSHOT") else { return };
        self.frames += 1;
        if self.frames == 2 && std::env::var_os("GLOSMOD_DEMO").is_some() {
            self.start();
        }
        if self.frames == 6 && std::env::var_os("GLOSMOD_DEMO").is_some() {
            self.play_sound(2);
        }
        if self.frames == 40 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        }
        let shot = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = shot {
            let [w, h] = img.size;
            let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
            for p in &img.pixels {
                ppm.extend_from_slice(&[p.r(), p.g(), p.b()]);
            }
            let _ = std::fs::write(path, ppm);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.save();
        self.engine.stop();
        if let Some(v) = self.vmic.as_mut() {
            v.remove();
        }
    }
}
