<p align="center">
  <img src="assets/logo.svg" width="128" height="128" alt="Logo Glosmod: biały mikrofon z falami dźwięku na fioletowym tle">
</p>

<h1 align="center">Glosmod</h1>

<p align="center">
  <b>Zmieniacz głosu i soundboard w czasie rzeczywistym dla Linuksa i Windowsa.</b><br>
  Mów jak demon, robot albo wiewiórka, puszczaj dźwięki na Discordzie i w grach.<br>
  Natywny, szybki, w czystym Ruście.
</p>

<p align="center">
  <a href="https://github.com/Antoni-K/Vocie-Type-Shit/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/Antoni-K/Vocie-Type-Shit/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <img alt="100% Rust" src="https://img.shields.io/badge/100%25-Rust-b7410e?style=flat-square&logo=rust">
  <img alt="Platformy: Linux, Windows" src="https://img.shields.io/badge/Linux%20%C2%B7%20Windows-native-2f7bf5?style=flat-square">
  <img alt="Status: wczesna alfa" src="https://img.shields.io/badge/status-wczesna%20alfa-d69e2e?style=flat-square">
  <a href="https://github.com/Antoni-K/Vocie-Type-Shit/releases/latest"><img alt="Najnowsze wydanie" src="https://img.shields.io/github/v/release/Antoni-K/Vocie-Type-Shit?style=flat-square&label=wydanie&color=7c5cff"></a>
</p>

<p align="center">
  <a href="#pobierz">Pobierz</a> ·
  <a href="#funkcje">Funkcje</a> ·
  <a href="#szybki-start">Szybki start</a> ·
  <a href="#budowanie-ze-źródeł">Budowanie</a> ·
  <a href="#jak-używać">Jak używać</a> ·
  <a href="#soundboard">Soundboard</a> ·
  <a href="#pod-maską">Pod maską</a> ·
  <a href="#rozwiązywanie-problemów">Problemy</a>
</p>

<br>

<p align="center">
  <img src="docs/images/screenshot.png" width="100%" alt="Okno Glosmoda: wybór mikrofonu i wyjścia, aktywny głos Demon, suwaki efektów i soundboard z grającym dźwiękiem">
  <br>
  <sub>Glosmod w akcji: głos <b>Demon</b>, suwaki efektów i soundboard z grającym dźwiękiem.</sub>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top">
      <h3>🎭 15 głosów</h3>
      Demon, robot, kosmita, radio, jaskinia, 8-bit i więcej. Przełączasz je jednym klawiszem, w trakcie rozmowy.
    </td>
    <td width="25%" valign="top">
      <h3>🔊 Soundboard</h3>
      mp3, wav, ogg i flac grane prosto do mikrofonu, zmiksowane z głosem. Pliki przeciągasz na okno, a puszczasz z F1–F12.
    </td>
    <td width="25%" valign="top">
      <h3>🎤 Wirtualny mikrofon</h3>
      Na Linuksie tworzy się sam w PipeWire, bez instalowania sterowników. Na Windowsie działa z VB-Cable.
    </td>
    <td width="25%" valign="top">
      <h3>⚡ Natywny i szybki</h3>
      Jeden plik wykonywalny w Ruście. Opóźnienie ok. 40–50 ms, efekty liczone próbka po próbce.
    </td>
  </tr>
</table>

> [!NOTE]
> Glosmod to oryginalny projekt open source. Nie jest powiązany z żadnym komercyjnym zmieniaczem głosu.

## Pobierz

Gotowe paczki są w zakładce **[Releases](https://github.com/Antoni-K/Vocie-Type-Shit/releases/latest)**.

| System | Paczka | Instalacja |
|---|---|---|
| **Windows 10 / 11** | `Glosmod-<wersja>-setup.exe` | uruchom instalator (bez uprawnień administratora) |
| | `Glosmod-<wersja>-windows-x86_64-portable.zip` | rozpakuj i uruchom `glosmod.exe` |
| **Dowolny Linux** | `Glosmod-<wersja>-x86_64.AppImage` | `chmod +x Glosmod-*.AppImage && ./Glosmod-*.AppImage` |
| **Debian / Ubuntu / Mint** | `glosmod_<wersja>_amd64.deb` | `sudo apt install ./glosmod_*_amd64.deb` |
| **Arch / CachyOS / Manjaro** | `PKGBUILD` | `makepkg -si` w katalogu z plikiem |
| **Linux (archiwum)** | `glosmod-<wersja>-linux-x86_64.tar.gz` | rozpakuj i uruchom `./install.sh` (do `~/.local`, bez sudo) |

Na Windowsie potrzebny jest jeszcze darmowy [VB-Audio Virtual Cable](https://vb-audio.com/Cable/):
instalator na końcu zaproponuje otwarcie jego strony. Na Linuksie wirtualny mikrofon tworzy się sam.

## Funkcje

### Gotowe głosy

Normalny · Wiewiórka · Dziecko · Olbrzym · Demon · Robot · Kosmita · Radio · Telefon ·
Jaskinia · Echo · Pod wodą · 8-bit · Duch · Megafon

Pierwsze dziesięć ma skróty `1`–`0`. Zmiana głosu nie rusza głośności ani bramki szumów.

### Własne ustawienia

Każdy efekt ma osobny suwak, a głosy możesz dowolnie przerabiać.

| Efekt | Co robi |
|---|---|
| **Wysokość** | ±12 półtonów, bez zmiany tempa mowy |
| **Przester** | ciepłe nasycenie aż po ostry fuzz |
| **Robot** | metaliczny, brzęczący rezonans |
| **Metal / kosmita** | modulacja kołowa (ring modulator) |
| **8-bit** | redukcja bitów i próbkowania |
| **Chorus** | „kilka głosów naraz”, efekt podwodny |
| **Echo** | opóźnienie ze sprzężeniem |
| **Pogłos** + **wielkość sali** | od pokoju po katedrę (Freeverb) |
| **Filtr** | radio, telefon, stłumiony, jasny |
| **Bramka szumów** | ucisza tło, gdy nie mówisz |

### Wygoda

- **Odsłuch**: słyszysz siebie (i soundboard) w słuchawkach
- **Bez efektów**: chwilowy powrót do naturalnego głosu jednym kliknięciem
- **Pamięć ustawień**: urządzenia, głos i suwaki wracają przy następnym uruchomieniu
- **Automatyczny resampling**, gdy mikrofon i wyjście mają różne częstotliwości próbkowania

## Szybki start

```sh
git clone https://github.com/Antoni-K/Vocie-Type-Shit.git glosmod
cd glosmod
cargo run --release      # zbuduj i uruchom
cargo test --release     # testy
```

Potrzebujesz [Rusta](https://rustup.rs). Na Linuksie potrzebne są też nagłówki ALSA i `pactl`
(szczegóły poniżej).

## Budowanie ze źródeł

### Linux

| Dystrybucja | Zależności |
|---|---|
| Arch / CachyOS / Manjaro | `sudo pacman -S --needed rustup alsa-lib pipewire-pulse && rustup default stable` |
| Debian / Ubuntu / Mint | `sudo apt install build-essential pkg-config libasound2-dev pulseaudio-utils`, a Rust z [rustup.rs](https://rustup.rs) |
| Fedora | `sudo dnf install gcc pkgconf-pkg-config alsa-lib-devel pulseaudio-utils`, a Rust z [rustup.rs](https://rustup.rs) |

```sh
cargo build --release
./target/release/glosmod
```

Działa z PipeWire (przez `pipewire-pulse`) i z klasycznym PulseAudio.

### Windows

1. Zainstaluj [Rust](https://rustup.rs). Instalator poprosi o *Visual Studio Build Tools*: zgódź się.
2. Zainstaluj darmowy [VB-Audio Virtual Cable](https://vb-audio.com/Cable/) i zrestartuj komputer.
3. Zbuduj i uruchom:

   ```bat
   cargo build --release
   target\release\glosmod.exe
   ```

### Budowanie paczek

| Paczka | Polecenie |
|---|---|
| `.tar.gz` + AppImage | `packaging/linux/package.sh` (AppImage wymaga `appimagetool`) |
| `.deb` | `cargo install cargo-deb && cargo deb` |
| Arch | `cd packaging/arch && makepkg -si` |
| Windows: instalator | `iscc packaging\windows\glosmod.iss` ([Inno Setup 6](https://jrsoftware.org/isinfo.php)) |

Nowe wydanie robi się tagiem. GitHub Actions zbuduje wszystkie paczki i opublikuje je w Releases:

```sh
git tag v0.1.0 && git push origin v0.1.0
```

> [!IMPORTANT]
> Glosmod jest we **wczesnej alfie**. Na Linuksie (PipeWire) jest przetestowany od mikrofonu
> po wirtualne wyjście. Wersja na Windowsa się kompiluje, ale nie przeszła jeszcze testów na
> prawdziwym sprzęcie. Zgłoszenia błędów są mile widziane.

## Jak używać

| | Linux | Windows |
|---|---|---|
| **Mikrofon** w Glosmodzie | Twój mikrofon | Twój mikrofon |
| **Wyjście** w Glosmodzie | ★ Wirtualny mikrofon Glosmod | ★ CABLE Input |
| **Mikrofon w Discordzie / grze / OBS** | `Glosmod-Mikrofon` | `CABLE Output` |

1. Wybierz mikrofon i wyjście według tabeli, kliknij **Start**.
2. Wybierz głos albo ustaw własny suwakami.
3. Chcesz się słyszeć? Zaznacz **Odsłuch** i wybierz słuchawki.

Na Linuksie wirtualny mikrofon pojawia się po kliknięciu Start i znika po zamknięciu programu.

### Skróty klawiszowe

| Klawisz | Działanie |
|---|---|
| `1` – `9`, `0` | pierwsze 10 głosów |
| `F1` – `F12` | pierwsze 12 dźwięków z soundboardu |

Skróty działają, gdy okno Glosmoda jest aktywne.

## Soundboard

1. Wrzuć pliki **mp3, wav, ogg lub flac** do folderu `Glosmod` w swoim folderze muzyki
   (np. `~/Music/Glosmod` albo `C:\Users\<Ty>\Music\Glosmod`) albo **przeciągnij je na okno**.
2. Kliknij **Start**: dźwięki idą przez wirtualny mikrofon.
3. Kliknij dźwięk, żeby go zagrać, i kliknij jeszcze raz, żeby go zatrzymać.

Kilka dźwięków może grać naraz. Głośność soundboardu ma osobny suwak. Opcja
**„Efekty głosu na dźwiękach”** przepuszcza je przez wybrany głos, więc np. mp3 zagra jako Demon.
Folder możesz zmienić zmienną środowiskową `GLOSMOD_SOUNDS_DIR`.

## Pod maską

```mermaid
flowchart LR
    MIC[🎤 Mikrofon] --> GATE[Bramka szumów]
    GATE --> FX[Łańcuch efektów<br/>wysokość · filtr · przester · 8-bit<br/>robot · ring mod · chorus · echo · pogłos]
    SB[🔊 Soundboard<br/>mp3 / wav / ogg / flac] -. opcjonalnie przez efekty .-> FX
    FX --> MIX((+))
    SB --> MIX
    MIX --> RB[Bufor kołowy<br/>+ resampling]
    RB --> OUT[Wirtualny mikrofon<br/>PipeWire / VB-Cable]
    OUT --> APPS[Discord · gry · OBS]
```

- **Audio**: [cpal](https://github.com/RustAudio/cpal) (ALSA/PipeWire na Linuksie, WASAPI na Windowsie).
  Wejście i wyjście to osobne strumienie połączone buforem bez blokad
  ([ringbuf](https://github.com/agerasev/ringbuf)), z kontrolą zapełnienia, żeby opóźnienie nie rosło.
- **Efekty**: własny DSP. Zmiana wysokości działa na dwóch głowicach czytających z przenikaniem,
  filtry to kaskady biquadów RBJ, a pogłos to Freeverb.
- **Wirtualny mikrofon (Linux)**: `module-null-sink` + `module-remap-source` przez `pactl`,
  sprzątane przy zamknięciu programu.
- **Dekodowanie**: [symphonia](https://github.com/pdeljanov/Symphonia), czysty Rust, bez ffmpeg.
- **Interfejs**: [egui / eframe](https://github.com/emilk/egui).

### Struktura projektu

| Plik | Co robi |
|---|---|
| [`src/main.rs`](src/main.rs) | start programu, tryb `--headless` |
| [`src/app.rs`](src/app.rs) | okno i obsługa interfejsu |
| [`src/engine.rs`](src/engine.rs) | strumienie audio, bufor, resampling, odsłuch, miksowanie dźwięków |
| [`src/dsp.rs`](src/dsp.rs) | efekty i łańcuch `VoiceProcessor` (z testami) |
| [`src/presets.rs`](src/presets.rs) | gotowe głosy |
| [`src/devices.rs`](src/devices.rs) | lista urządzeń, wirtualny mikrofon w PipeWire |
| [`src/soundboard.rs`](src/soundboard.rs) | folder dźwięków i dekodowanie plików (z testami) |
| [`packaging/`](packaging) | paczki: Linux (AppImage, tar.gz, `.desktop`), Arch (PKGBUILD), Windows (Inno Setup) |
| [`.github/workflows/`](.github/workflows) | CI (build + testy) i Release (paczki po tagu `v*`) |

### Dla programistów

```sh
cargo test --release
```

Testy sprawdzają m.in., czy zmiana wysokości trafia w zadaną częstotliwość, czy żaden głos
nie generuje NaN ani przesterów i czy każdy mieści się w budżecie czasu bloku audio.

Tryb bez okna (Linux): przepuszcza dźwięk ze źródła PipeWire przez wirtualny mikrofon,
opcjonalnie grając plik:

```sh
./target/release/glosmod --headless <źródło> <półtony> <sekundy> [plik.mp3]
```

Kompilacja na Windowsa z Linuksa (wymaga `mingw-w64-gcc`):

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

## Rozwiązywanie problemów

| Problem | Rozwiązanie |
|---|---|
| Znajomi nie słyszą efektów albo głos się urywa | W Discordzie wyłącz Krisp / tłumienie szumów, wykrywanie echa i automatyczne wzmocnienie |
| Słychać szum tła | Przesuń **Bramkę szumów** w prawo (np. na -50 dB) |
| Piszczy albo wyje | Odsłuch leci na głośniki. Używaj słuchawek |
| Brak `Glosmod-Mikrofon` w Discordzie (Linux) | Najpierw kliknij **Start**, potem otwórz ponownie ustawienia głosu w Discordzie |
| Brak `CABLE Input` (Windows) | Zainstaluj VB-Cable, zrestartuj komputer, kliknij **Odśwież** |
| Komunikaty ALSA / JACK w terminalu | To tylko szum przy wykrywaniu urządzeń i nic nie psuje |

Ustawienia zapisują się w `~/.config/glosmod/settings.json`
(Windows: `%APPDATA%\glosmod\settings.json`).

<br>

<p align="center">
  <img src="assets/logo.svg" width="28" height="28" alt="">
  <br>
  <sub>Glosmod · zrobione z ❤️ w Ruście</sub>
</p>
