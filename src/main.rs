// bez okna konsoli na Windowsie (w wersji release)
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod devices;
mod dsp;
mod engine;
mod presets;
mod soundboard;

/// `glosmod --headless <źródło-pulse> <półtony> <sekundy> [plik]`: bez okna, do testów (Linux).
fn headless(args: &[String]) -> anyhow::Result<()> {
    use devices::{Backend, Device, LinuxVirtualMic, VSINK};
    let src = args.first().ok_or_else(|| anyhow::anyhow!("podaj źródło"))?;
    let pitch: f32 = args.get(1).map(|s| s.parse()).transpose()?.unwrap_or(0.0);
    let secs: u64 = args.get(2).map(|s| s.parse()).transpose()?.unwrap_or(5);
    let mut vmic = LinuxVirtualMic::default();
    vmic.ensure()?;
    let mut eng = engine::Engine::new();
    *eng.shared.settings.lock().unwrap() = dsp::VoiceSettings { pitch, ..Default::default() };
    let inp = Device { backend: Backend::Pulse, id: src.clone(), label: String::new(), is_virtual: false };
    let out = Device { backend: Backend::Pulse, id: VSINK.into(), label: String::new(), is_virtual: true };
    eng.start(&inp, &out, None)?;
    println!("start: {} Hz -> {} Hz", eng.in_rate, eng.out_rate);
    if let Some(f) = args.get(3) {
        let data = std::sync::Arc::new(soundboard::decode(std::path::Path::new(f), eng.in_rate)?);
        println!("gram {f}: {:.1} s", data.len() as f32 / eng.in_rate as f32);
        eng.toggle_sound("test", data);
    }
    for _ in 0..secs * 2 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        println!("opóźnienie {:.1} ms, peak in {:.2}", eng.latency_ms(), eng.shared.in_peak());
    }
    eng.stop();
    Ok(())
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--headless") {
        if let Err(e) = headless(&args[1..]) {
            eprintln!("błąd: {e:#}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let icon = eframe::egui::IconData {
        rgba: include_bytes!("../assets/icon-64.rgba").to_vec(),
        width: 64,
        height: 64,
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Glosmod – zmieniacz głosu")
            .with_app_id("glosmod") // = glosmod.desktop na Linuksie
            .with_icon(std::sync::Arc::new(icon))
            .with_inner_size([840.0, 860.0])
            .with_min_inner_size([700.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native("Glosmod", options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}
