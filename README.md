# Glosmod (Rust) – zmieniacz głosu dla Linuksa i Windowsa

Zmienia głos z mikrofonu w czasie rzeczywistym i wysyła go na **wirtualny mikrofon**
(Discord, gry, OBS…). Jeden plik wykonywalny, bez Pythona.

- 15 głosów: Wiewiórka, Dziecko, Olbrzym, Demon, Robot, Kosmita, Radio, Telefon,
  Jaskinia, Echo, Pod wodą, 8-bit, Duch, Megafon, Normalny (skróty 1–9, 0)
- suwaki: wysokość ±12 półtonów, przester, robot, metal, 8-bit, chorus, echo, pogłos,
  wielkość sali, bramka szumów, głośność, filtry (radio, telefon, stłumiony, jasny)
- odsłuch w słuchawkach, przycisk „Bez efektów”, zapamiętywanie ustawień
- **soundboard**: pliki mp3 / wav / ogg / flac grane prosto do wirtualnego mikrofonu,
  zmiksowane z głosem (skróty F1–F12, ponowne kliknięcie zatrzymuje, osobna głośność,
  opcjonalnie z efektami głosu)

### Soundboard

Wrzuć pliki do folderu `Glosmod` w Twoim folderze muzyki (np. `~/Music/Glosmod`) albo przeciągnij je
na okno programu. Przycisk „Otwórz folder” otwiera ten folder. Dźwięki grają tylko po
kliknięciu Start, bo idą przez wirtualny mikrofon. Słyszysz je u siebie, gdy włączony jest odsłuch.

Stos: `cpal` (audio), `egui/eframe` (okno), `ringbuf` (bufor wejście → wyjście).

## Linux

Wymagane: Rust (`rustup`), `alsa-lib`, `pactl` (PipeWire z `pipewire-pulse` albo PulseAudio).

```sh
cargo run --release
```

Wyjście: **Wirtualny mikrofon Glosmod**. W Discordzie / grze mikrofon: **Glosmod-Mikrofon**.
Program sam tworzy ten mikrofon w PipeWire i usuwa go przy zamknięciu.

## Windows

1. Zainstaluj Rust: https://rustup.rs (razem z „Visual Studio Build Tools”, o które poprosi instalator).
2. Zainstaluj darmowy **VB-Audio Virtual Cable**: https://vb-audio.com/Cable/ i zrestartuj komputer.
3. `cargo build --release` → `target\release\glosmod.exe`
4. Wyjście: **CABLE Input**. W Discordzie / grze mikrofon: **CABLE Output**.

Kompilacja z Linuksa na Windowsa:
`rustup target add x86_64-pc-windows-gnu && cargo build --release --target x86_64-pc-windows-gnu`
(wymaga `mingw-w64-gcc`).

## Wskazówki

- W Discordzie wyłącz Krisp / tłumienie szumów i automatyczne wzmocnienie.
- Odsłuch tylko w słuchawkach, inaczej będzie sprzężenie.
- Szumi w tle? Podkręć bramkę szumów (np. -50 dB).

## Testy

```sh
cargo test --release
```

## Pliki

| plik | co robi |
|---|---|
| `src/dsp.rs` | efekty i łańcuch `VoiceProcessor` (+ testy) |
| `src/presets.rs` | gotowe głosy |
| `src/devices.rs` | lista urządzeń, wirtualny mikrofon na Linuksie |
| `src/engine.rs` | strumienie cpal, bufor, resampling, odsłuch, miksowanie dźwięków |
| `src/soundboard.rs` | folder dźwięków, dekodowanie (symphonia) |
| `src/app.rs` | okno (egui) |
