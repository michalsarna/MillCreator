🌐 [English](Installation) · **Polski** · [简体中文](Installation-ZH) · [한국어](Installation-KO)

# Instalacja

Każde wydanie na [stronie Releases](https://github.com/michalsarna/MillCreator/releases) zawiera gotowe pakiety i archiwa dla każdego systemu oraz `SHA256SUMS.txt` do sprawdzenia pobranych plików (`sha256sum -c SHA256SUMS.txt`). Wydania są niezmienne: po opublikowaniu ich plików nie da się zmienić.

| System | Instalator / pakiet | Archiwum |
|---|---|---|
| Windows 10/11 (64-bit) | `millcreator-vX.Y.Z-windows-x86_64-setup.exe` | `millcreator-vX.Y.Z-windows-x86_64.zip` |
| macOS, Apple silicon (M1 i nowsze) | `millcreator-vX.Y.Z-macos-arm64.dmg` | – |
| macOS, Intel | `millcreator-vX.Y.Z-macos-x86_64.dmg` | – |
| Debian / Ubuntu i pochodne, x86_64 | `millcreator-vX.Y.Z-linux-amd64.deb` | `millcreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Debian / Ubuntu i pochodne, ARM64 | `millcreator-vX.Y.Z-linux-arm64.deb` | `millcreator-vX.Y.Z-linux-arm64.tar.gz` |
| Fedora, openSUSE, x86_64 | `millcreator-vX.Y.Z-linux-x86_64.rpm` | `millcreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Fedora, openSUSE, ARM64 | `millcreator-vX.Y.Z-linux-aarch64.rpm` | `millcreator-vX.Y.Z-linux-arm64.tar.gz` |
| Inny Linux | – | `.tar.gz` powyżej |
| FreeBSD, x86_64 | – | `millcreator-vX.Y.Z-freebsd-x86_64.tar.gz` |

## Menedżery pakietów

Wydanie jest też dostępne przez menedżery pakietów, które instalują najnowszą wersję i ją aktualizują:

| System | Polecenie |
|---|---|
| macOS (Homebrew) | `brew install --cask michalsarna/tap/millcreator` (potem `brew upgrade`) |
| Windows (Scoop) | `scoop bucket add creator https://github.com/michalsarna/scoop-bucket`, potem `scoop install millcreator` (potem `scoop update millcreator`) |
| Windows (winget) | `winget install MichalSarna.MillCreator`, gdy Microsoft przyjmie pakiet do swojego katalogu (zgłoszony, czeka na przegląd) |

Cask Homebrew i manifest Scoop same podążają za każdym wydaniem. Aplikacja na macOS nie jest notaryzowana, więc przy pierwszym uruchomieniu zobacz uwagę w części *macOS* poniżej. Pakiet dla Arch Linuxa (AUR) jest przygotowany, ale jeszcze nieopublikowany.

## Windows
Uruchom instalator `-setup.exe` (wpis w menu Start i dezinstalator w *Ustawienia → Aplikacje*) albo rozpakuj `.zip` gdziekolwiek i uruchom `millcreator.exe`. Instalator nie jest podpisany, więc Windows SmartScreen może ostrzec: *Więcej informacji → Uruchom mimo to*.

**Komputer bez OpenGL 2** (maszyna wirtualna, zdalny pulpit, tylko podstawowy sterownik ekranu): okno jest rysowane przez DirectX 12, który jest częścią Windowsa; nic nie trzeba ustawiać. Gdy nie działa ani jedno, ani drugie, program mówi o tym w komunikacie; zwykle pomaga nowszy sterownik karty graficznej. Jeśli okno się otwiera, ale jest źle narysowane, ustaw w środowisku `CREATOR_WINDOW=directx`, żeby od razu używać DirectX 12.

## macOS
Otwórz `.dmg` dla swojego Maca (*Menu Apple → Ten Mac* mówi, czy to Apple silicon, czy Intel) i przeciągnij *MillCreator* do *Programów*. Aplikacja jest podpisana tylko ad hoc, bez notaryzacji: za pierwszym razem użyj **prawy przycisk → Otwórz → Otwórz**. Jeśli macOS pisze, że aplikacja jest „uszkodzona”, jednorazowo usuń flagę kwarantanny:

```sh
xattr -dr com.apple.quarantine /Applications/MillCreator.app
```

## Linux
Zainstaluj `.deb` (`sudo apt install ./millcreator-vX.Y.Z-linux-amd64.deb`), na Fedorze lub openSUSE `.rpm` (`sudo dnf install ./millcreator-vX.Y.Z-linux-x86_64.rpm`, openSUSE: `sudo zypper install ./...`; wymaga nowego glibc, więc nie RHEL / Alma / Rocky 9), albo rozpakuj `.tar.gz` i uruchom `millcreator`. Program potrzebuje zwykłych bibliotek X11 / Wayland i OpenGL (`libxkbcommon-x11-0`, `libgl1`); pakiety `.deb` i `.rpm` je wymieniają.

## Pliki projektów (.cre)

Zainstalowany program otwiera pliki projektów (`.cre`) dwuklikiem. Wszystkie programy (LightCreator, MillCreator, PenCreator, BaseCreator) mają ten sam typ pliku i należy on do programu zainstalowanego lub zaktualizowanego jako ostatni: w Windows instalator przypisuje go swojemu programowi (odinstalowanie zostawia pliki innemu programowi, który je ma); w macOS i Linuksie program przejmuje je przy pierwszym uruchomieniu nowej wersji. Wybór zrobiony w systemie (*Otwórz za pomocą → Zawsze*) ma pierwszeństwo.

Projekt utworzony w innym z programów otwiera się po oknie: **Otwórz w …**, gdy ten program jest zainstalowany, **Pobierz …** (jego część strony programów), gdy go nie ma, **Otwórz tutaj** albo **Anuluj**. **Nie pokazuj więcej** wyłącza okno; **Ustawienia → Opcje programu → Projekty innych programów** włącza je z powrotem. Przyciski stoją obok siebie: **Otwórz tutaj** (zielony), **Otwórz w …** albo **Pobierz …** (niebieski) i **Anuluj** (pomarańczowy). Projekt utworzony w BaseCreator otwiera się bez okna.

## FreeBSD
Rozpakuj `millcreator-vX.Y.Z-freebsd-x86_64.tar.gz` i uruchom `millcreator`. Program potrzebuje kilku pakietów i pulpitu X11 albo Wayland (jako root):

```sh
pkg install libudev-devd libxkbcommon mesa-libs ffmpeg
```

`ffmpeg` jest dla kamer sieciowych (IP); kamery USB nie działają jeszcze na FreeBSD (kamera o tym mówi). Port USB maszyny to `/dev/cuaU0`: dodaj się do grupy `dialer` (`pw groupmod dialer -m $USER`, potem zaloguj się ponownie). Budowany i testowany automatycznie na FreeBSD 15.0 (tylko x86_64); jeszcze niewypróbowany na pulpicie FreeBSD. Aby zbudować go tam ze źródeł, najpierw `pkg install rust pkgconf libudev-devd evdev-proto`.

## Ze źródeł
```sh
git clone https://github.com/michalsarna/MillCreator
cd MillCreator
cargo run --release -p millcreator
```
Dodaj `--features camera` dla kamer komputera. baseCreator Cargo pobiera ze znacznika (tagu).
