# Glosmod

**Zmieniacz głosu i soundboard w czasie rzeczywistym dla Linuksa i Windowsa.**

Glosmod bierze dźwięk z Twojego mikrofonu, nakłada efekty i wysyła go na **wirtualny
mikrofon**, który wybierasz w Discordzie, grze, OBS albo dowolnym innym programie.
Przez ten sam mikrofon może też puszczać pliki mp3 i inne dźwięki z soundboardu.

Napisany w Ruście: jeden plik wykonywalny, bez dodatkowych środowisk, opóźnienie ok. 40–50 ms.

## Funkcje

- **15 gotowych głosów**, przełączanych jednym klawiszem
- **Własne ustawienia**: wysokość głosu (±12 półtonów), przester, robot, metal, 8-bit,
  chorus, echo, pogłos, wielkość sali, filtry (radio, telefon, stłumiony, jasny)
- **Soundboard**: pliki mp3, wav, ogg i flac grane prosto do wirtualnego mikrofonu,
  zmiksowane z głosem
- **Wirtualny mikrofon na Linuksie tworzony automatycznie** (PipeWire / PulseAudio), nic nie trzeba instalować
- Odsłuch w słuchawkach, bramka szumów, przycisk „Bez efektów”
- Zapamiętywanie urządzeń, głosu i ustawień między uruchomieniami

## Instalacja

### Linux

1. Zainstaluj zależności:

   ```sh
   # Arch / CachyOS / Manjaro
   sudo pacman -S --needed rustup alsa-lib pipewire-pulse
   rustup default stable

   # Debian / Ubuntu
   sudo apt install build-essential pkg-config libasound2-dev pulseaudio-utils
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Pobierz i zbuduj:

   ```sh
   git clone https://github.com/Antoni-K/Vocie-Type-Shit.git glosmod
   cd glosmod
   cargo build --release
   ```

3. Uruchom:

   ```sh
   ./target/release/glosmod
   ```

### Windows

> Wsparcie Windowsa jest na razie eksperymentalne: kod się kompiluje, ale nie był jeszcze
> testowany na prawdziwym komputerze z Windowsem.

1. Zainstaluj [Rust](https://rustup.rs). Instalator poprosi o „Visual Studio Build Tools”: zgódź się.
2. Zainstaluj darmowy [VB-Audio Virtual Cable](https://vb-audio.com/Cable/) i zrestartuj komputer.
3. Pobierz i zbuduj:

   ```bat
   git clone https://github.com/Antoni-K/Vocie-Type-Shit.git glosmod
   cd glosmod
   cargo build --release
   ```

4. Uruchom `target\release\glosmod.exe`.

## Jak używać

| | Linux | Windows |
|---|---|---|
| **Mikrofon** w Glosmodzie | Twój prawdziwy mikrofon | Twój prawdziwy mikrofon |
| **Wyjście** w Glosmodzie | ★ Wirtualny mikrofon Glosmod | ★ CABLE Input |
| **Mikrofon w Discordzie / grze** | Glosmod-Mikrofon | CABLE Output |

1. Wybierz mikrofon i wyjście według tabeli i kliknij **Start**.
2. Kliknij jeden z głosów albo ustaw własny suwakami.
3. Chcesz słyszeć siebie? Zaznacz **Odsłuch** i wybierz słuchawki.

Na Linuksie wirtualny mikrofon pojawia się po kliknięciu Start i znika po zamknięciu programu.

## Głosy

| Klawisz | Głos | Klawisz | Głos |
|---|---|---|---|
| 1 | Normalny | 9 | Telefon |
| 2 | Wiewiórka | 0 | Jaskinia |
| 3 | Dziecko | | Echo |
| 4 | Olbrzym | | Pod wodą |
| 5 | Demon | | 8-bit |
| 6 | Robot | | Duch |
| 7 | Kosmita | | Megafon |
| 8 | Radio | | |

Wybranie głosu nie zmienia ustawień głośności ani bramki szumów.

## Soundboard

1. Wrzuć pliki (mp3, wav, ogg, flac) do folderu **`Glosmod`** w swoim folderze muzyki
   (np. `~/Music/Glosmod` albo `C:\Users\<Ty>\Music\Glosmod`). Możesz też po prostu
   **przeciągnąć je na okno** programu.
2. Kliknij **Start**: dźwięki lecą przez wirtualny mikrofon, więc bez tego nie zagrają.
3. Kliknij dźwięk, żeby go puścić, i kliknij go jeszcze raz, żeby zatrzymać. Pierwsze 12 dźwięków ma skróty **F1–F12**.

Kilka dźwięków może grać naraz. Ich głośność ustawiasz osobnym suwakiem. Opcja
**„Efekty głosu na dźwiękach”** przepuszcza je też przez wybrany głos (np. mp3 jako Demon).
Swoje dźwięki słyszysz u siebie tylko wtedy, gdy włączony jest odsłuch.

## Skróty klawiszowe

| Klawisz | Działanie |
|---|---|
| `1`–`9`, `0` | pierwsze 10 głosów |
| `F1`–`F12` | pierwsze 12 dźwięków z soundboardu |

Skróty działają, gdy okno Glosmoda jest aktywne.

## Rozwiązywanie problemów

- **Znajomi nie słyszą efektów albo dźwięk się urywa**: w Discordzie wyłącz Krisp /
  tłumienie szumów, wykrywanie echa i automatyczną regulację wzmocnienia.
- **Słychać szum tła**: przesuń suwak **Bramka szumów** w prawo (np. na -50 dB).
- **Piszczy albo wyje**: odsłuch włączony na głośnikach. Używaj słuchawek.
- **Brak „Glosmod-Mikrofon” w Discordzie** (Linux): najpierw kliknij Start w Glosmodzie,
  potem w Discordzie wejdź jeszcze raz w ustawienia głosu.
- **Brak „CABLE Input”** (Windows): zainstaluj VB-Cable, zrestartuj komputer i kliknij „Odśwież”.
- **Komunikaty ALSA / JACK w terminalu**: to tylko szum przy wykrywaniu urządzeń i nic nie psuje.

Ustawienia zapisują się w `~/.config/glosmod/settings.json` (Windows: `%APPDATA%\glosmod\settings.json`).

## Dla programistów

```sh
cargo test --release           # testy efektów i dekodowania
cargo run --release            # uruchomienie z kompilacją
```

Tryb bez okna do testów na Linuksie: gra przez wirtualny mikrofon z podanego źródła PipeWire,
opcjonalnie z plikiem dźwiękowym:

```sh
./target/release/glosmod --headless <źródło> <półtony> <sekundy> [plik.mp3]
```

Kompilacja na Windowsa z Linuksa (wymaga `mingw-w64-gcc`):

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

### Budowa projektu

| Plik | Co robi |
|---|---|
| `src/main.rs` | start programu, tryb `--headless` |
| `src/app.rs` | okno (egui) |
| `src/engine.rs` | strumienie audio (cpal), bufor, resampling, odsłuch, miksowanie dźwięków |
| `src/dsp.rs` | efekty i łańcuch `VoiceProcessor` (z testami) |
| `src/presets.rs` | gotowe głosy |
| `src/devices.rs` | lista urządzeń, wirtualny mikrofon w PipeWire |
| `src/soundboard.rs` | folder dźwięków, dekodowanie plików (symphonia) |

Biblioteki: [cpal](https://github.com/RustAudio/cpal) (audio),
[egui / eframe](https://github.com/emilk/egui) (okno),
[symphonia](https://github.com/pdeljanov/Symphonia) (dekodowanie),
[ringbuf](https://github.com/agerasev/ringbuf) (bufor między wejściem a wyjściem).
