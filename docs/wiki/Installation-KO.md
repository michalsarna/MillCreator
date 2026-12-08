🌐 [English](Installation) · [Polski](Instalacja) · [简体中文](Installation-ZH) · **한국어**

> ⚠️ 이 페이지는 영어판을 기계 번역한 것으로, 부정확한 부분이 있을 수 있습니다. 의심스러우면 [영어판](Installation)을 기준으로 하십시오. 수정 제안을 환영합니다.

# 설치

[릴리스 페이지](https://github.com/michalsarna/MillCreator/releases)의 모든 릴리스에는 각 시스템용 패키지와 압축 파일, 그리고 다운로드를 검증하기 위한 `SHA256SUMS.txt`(`sha256sum -c SHA256SUMS.txt`)가 들어 있습니다. 릴리스는 변경할 수 없습니다. 한 번 게시되면 그 파일은 바뀌지 않습니다.

| 시스템 | 설치 프로그램 / 패키지 | 압축 파일 |
|---|---|---|
| Windows 10/11 (64비트) | `millcreator-vX.Y.Z-windows-x86_64-setup.exe` | `millcreator-vX.Y.Z-windows-x86_64.zip` |
| macOS, Apple silicon (M1 이상) | `millcreator-vX.Y.Z-macos-arm64.dmg` | – |
| macOS, Intel | `millcreator-vX.Y.Z-macos-x86_64.dmg` | – |
| Debian / Ubuntu 및 파생 배포판, x86_64 | `millcreator-vX.Y.Z-linux-amd64.deb` | `millcreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Debian / Ubuntu 및 파생 배포판, ARM64 | `millcreator-vX.Y.Z-linux-arm64.deb` | `millcreator-vX.Y.Z-linux-arm64.tar.gz` |
| Fedora, openSUSE, x86_64 | `millcreator-vX.Y.Z-linux-x86_64.rpm` | `millcreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Fedora, openSUSE, ARM64 | `millcreator-vX.Y.Z-linux-aarch64.rpm` | `millcreator-vX.Y.Z-linux-arm64.tar.gz` |
| 기타 Linux | – | 위의 `.tar.gz` |
| FreeBSD, x86_64 | – | `millcreator-vX.Y.Z-freebsd-x86_64.tar.gz` |

## 패키지 관리자

릴리스는 패키지 관리자로도 받을 수 있으며, 패키지 관리자는 최신 버전을 설치하고 업데이트합니다.

| 시스템 | 명령 |
|---|---|
| macOS (Homebrew) | `brew install --cask michalsarna/tap/millcreator` (이후 `brew upgrade`) |
| Windows (Scoop) | `scoop bucket add creator https://github.com/michalsarna/scoop-bucket` 다음에 `scoop install millcreator` (이후 `scoop update millcreator`) |
| Windows (winget) | Microsoft가 카탈로그에 패키지를 승인한 뒤 `winget install MichalSarna.MillCreator` (제출됨, 검토 대기 중) |

Homebrew cask와 Scoop 매니페스트는 릴리스마다 자동으로 갱신됩니다. macOS 앱은 공증(notarize)되지 않았으므로 처음 실행할 때는 아래 *macOS* 절의 안내를 참고하십시오. Arch Linux(AUR) 패키지는 준비되어 있지만 아직 게시되지 않았습니다.

## Windows
`-setup.exe` 설치 프로그램을 실행하거나(시작 메뉴 항목과 *설정 → 앱*의 제거 프로그램이 생깁니다) `.zip`을 원하는 곳에 풀고 `millcreator.exe`를 실행합니다. 설치 프로그램은 코드 서명이 되어 있지 않으므로 Windows SmartScreen이 경고할 수 있습니다. 이때는 *추가 정보 → 실행*(*More info → Run anyway*)을 누르십시오.

## macOS
내 Mac에 맞는 `.dmg`를 열고(*Apple 메뉴 → 이 Mac에 관하여*에서 Apple silicon인지 Intel인지 알 수 있습니다) *MillCreator*를 *응용 프로그램*으로 끌어 놓습니다. 앱은 애드혹 서명만 되어 있고 공증되지 않았으므로, 처음에는 **오른쪽 클릭 → 열기 → 열기**를 사용하십시오. macOS가 앱이 "손상되었다"고 하면 격리 플래그를 한 번 제거합니다.

```sh
xattr -dr com.apple.quarantine /Applications/MillCreator.app
```

## Linux
`.deb`를 설치하거나(`sudo apt install ./millcreator-vX.Y.Z-linux-amd64.deb`), Fedora 또는 openSUSE에서는 `.rpm`을 설치하거나(`sudo dnf install ./millcreator-vX.Y.Z-linux-x86_64.rpm`, openSUSE: `sudo zypper install ./...`; 최신 glibc가 필요하므로 RHEL / Alma / Rocky 9에서는 동작하지 않습니다), `.tar.gz`를 풀고 `millcreator`를 실행합니다. 프로그램에는 일반적인 X11 / Wayland 및 OpenGL 라이브러리(`libxkbcommon-x11-0`, `libgl1`)가 필요하며, `.deb`와 `.rpm`에는 이것들이 의존성으로 나열되어 있습니다.

## 프로젝트 파일 (.cre)

설치된 프로그램은 프로젝트 파일(`.cre`)을 더블 클릭으로 엽니다. 모든 프로그램(LightCreator, MillCreator, PenCreator, BaseCreator)이 이 파일 형식을 함께 쓰며, 마지막으로 설치하거나 업데이트한 프로그램이 이를 가집니다. Windows에서는 설치 프로그램이 자기 프로그램에 연결하고(제거할 때 다른 프로그램이 가지고 있으면 그대로 둡니다), macOS와 Linux에서는 새 버전이 처음 시작될 때 프로그램이 가져갑니다. 시스템에서 직접 고른 선택(*다음으로 열기 → 항상*)이 우선합니다.

다른 프로그램에서 만든 프로젝트는 창을 먼저 보여 줍니다. 그 프로그램이 설치되어 있으면 **…에서 열기**(Open in …), 없으면 **… 다운로드**(Download …, 프로그램 페이지의 해당 부분), 그리고 **여기서 열기**(Open here) 또는 **취소**(Cancel). **다시 표시하지 않음**(Don't show again)은 창을 끄고, **설정 → 프로그램 옵션 → 다른 프로그램의 프로젝트**(Settings → Program options → Projects of other programs)에서 다시 켭니다. 버튼은 나란히 놓입니다: **여기서 열기**(초록), **…에서 열기** 또는 **… 다운로드**(파랑), **취소**(주황). BaseCreator에서 만든 프로젝트는 창 없이 열립니다.

## FreeBSD
`millcreator-vX.Y.Z-freebsd-x86_64.tar.gz`를 풀고 `millcreator`를 실행합니다. 몇 가지 패키지와 X11 또는 Wayland 데스크톱이 필요합니다(root로 실행).

```sh
pkg install libudev-devd libxkbcommon mesa-libs ffmpeg
```

`ffmpeg`는 네트워크(IP) 카메라용입니다. USB 카메라는 FreeBSD에서 아직 동작하지 않습니다(카메라 화면에 그렇게 표시됩니다). USB로 연결한 기계는 `/dev/cuaU0`입니다. 자신을 `dialer` 그룹에 추가하십시오(`pw groupmod dialer -m $USER` 실행 후 다시 로그인). FreeBSD 15.0(x86_64 전용)에서 빌드하고 테스트를 실행했지만, FreeBSD 데스크톱에서는 아직 시험하지 않았습니다. 그곳에서 소스로 빌드하려면 먼저 `pkg install rust pkgconf libudev-devd evdev-proto`를 실행하십시오.

## 소스에서 빌드
```sh
git clone https://github.com/michalsarna/MillCreator
cd MillCreator
cargo run --release -p millcreator
```
컴퓨터의 카메라를 사용하려면 `--features camera`를 추가하십시오. baseCreator는 Cargo가 해당 태그에서 가져옵니다.
