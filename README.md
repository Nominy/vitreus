<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/header-dark.svg">
    <img src="assets/brand/header-light.svg" alt="Vitreus" width="420">
  </picture>
</p>

<p align="center">
  A fast, no-nonsense photo viewer for Windows, macOS and Linux.
</p>

<p align="center">
  <a href="https://github.com/Nominy/vitreus/releases/latest"><img src="https://img.shields.io/github/v/release/Nominy/vitreus?style=flat-square&color=8fd3fb&labelColor=0f2740" alt="Latest release"></a>
  <a href="https://github.com/Nominy/vitreus/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Nominy/vitreus/ci.yml?branch=main&style=flat-square&labelColor=0f2740" alt="CI"></a>
  <img src="https://img.shields.io/badge/platforms-windows%20%7C%20macos%20%7C%20linux-3a9fe0?style=flat-square&labelColor=0f2740" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3a9fe0?style=flat-square&labelColor=0f2740" alt="MIT license"></a>
</p>

<p align="center">
  <a href="https://nominy.github.io/vitreus">Website</a> ·
  <a href="#install">Install</a> ·
  <a href="#usage">Usage</a> ·
  <a href="https://github.com/Nominy/vitreus/releases">Releases</a>
</p>

<p align="center">
  <img src="site/screenshot.jpg" alt="Vitreus showing a photo with the folder's film strip underneath" width="860">
</p>

Double-click a photo and Vitreus opens it over your dimmed desktop, with the rest
of the folder in a film strip underneath. Hold <kbd>→</kbd> to fly through
hundreds of photos. Click the background or press <kbd>Esc</kbd> and it's gone.
No library, no import, no account: just a viewer, in the spirit of Picasa Photo Viewer.

## Features

- **Instant.** Opens in a blink and shows each JPEG's embedded preview within
  milliseconds while the full decode runs in the background.
- **Fly-through.** Neighbouring photos are decoded ahead of you, so holding an
  arrow key glides through a folder.
- **Sharp at every zoom.** Screen-sized decode for viewing, full resolution the
  moment you zoom past it; zoom pauses at *fit* and *100%*.
- **Every format you shoot.** JPEG, HEIC, AVIF, JPEG XL, camera RAW, PSD, PNG,
  animated GIF/WebP/APNG, TIFF, SVG and [more](#formats).
- **Hands off your files.** Rotation is view-only, delete goes to the trash, and
  nothing is uploaded or tracked.
- **Native everywhere.** One GPU-accelerated Rust binary per platform, built on
  [GPUI](https://gpui.rs).

## Install

**Download**

| | |
|--|--|
| Windows 10 / 11 | [Vitreus Setup](https://github.com/Nominy/vitreus/releases/latest/download/vitreus-setup-x64.exe) |
| macOS | [Apple silicon](https://github.com/Nominy/vitreus/releases/latest/download/vitreus-macos-arm64.dmg) · [Intel](https://github.com/Nominy/vitreus/releases/latest/download/vitreus-macos-x64.dmg) (disk image: drag Vitreus to Applications) |
| Ubuntu, Debian, Mint | [.deb x64](https://github.com/Nominy/vitreus/releases/latest/download/vitreus-linux-x64.deb) · [arm64](https://github.com/Nominy/vitreus/releases/latest/download/vitreus-linux-arm64.deb) |
| Fedora, openSUSE | [.rpm x64](https://github.com/Nominy/vitreus/releases/latest/download/vitreus-linux-x64.rpm) · [arm64](https://github.com/Nominy/vitreus/releases/latest/download/vitreus-linux-arm64.rpm) |

Vitreus isn't code-signed yet, so the first launch needs one extra click:
Windows SmartScreen says *Windows protected your PC*: click **More info → Run
anyway**. macOS says it can't verify Vitreus: open **System Settings → Privacy
& Security** and click **Open Anyway**. Setup asks whether to make Vitreus your
default photo viewer and opens Windows' Default apps page for it.

**Or from a terminal** (no warnings, no admin)

```sh
curl -fsSL https://nominy.github.io/vitreus/install | sh         # macOS and Linux
```

```powershell
irm https://nominy.github.io/vitreus/install.ps1 | iex           # Windows (PowerShell)
```

The script downloads the latest release, verifies its checksum, installs it
for your user (no admin or sudo) and registers Vitreus as a photo viewer. On
macOS and Linux it becomes the default viewer straight away; Windows doesn't
let apps do that silently, so the installer opens **Settings → Default apps**
on Vitreus for you to click *Set default*.

**Package managers**

```powershell
scoop bucket add nominy https://github.com/Nominy/scoop-bucket
scoop install nominy/vitreus          # Windows
```

```sh
brew install --cask nominy/tap/vitreus   # macOS
```

Both register Vitreus as a photo viewer, and each release updates them.

<details>
<summary>Options, uninstall and manual download</summary>

macOS / Linux, options go after `sh -s --`:

| Option | |
|--|--|
| `--version <tag>` | install a specific release |
| `--no-default` | don't make Vitreus the default viewer |
| `--system` | Linux: install for all users under `/usr/local` (sudo) |
| `--source` | build from source with cargo instead of downloading |
| `--archive <file>` | install a release archive you already downloaded |
| `--uninstall` | remove Vitreus |

Windows, set environment variables before the one-liner (or pass the matching
parameters when running the script as a file):

```powershell
$env:VITREUS_VERSION = 'v0.1.0'   # -Version
$env:VITREUS_SCOPE = 'Machine'    # -Scope Machine: all users, from an elevated PowerShell
$env:VITREUS_NO_DEFAULT = '1'     # -NoDefault
```

Uninstall with **Settings → Apps → Vitreus → Uninstall** on Windows, by
dragging Vitreus to the Bin on macOS, with your package manager for the
.deb/.rpm (`sudo apt remove vitreus`, `sudo dnf remove vitreus`), or with
`curl -fsSL https://nominy.github.io/vitreus/install | sh -s -- --uninstall`
for a script install.

Every [release](https://github.com/Nominy/vitreus/releases) also has plain
archives, `SHA256SUMS` and both install scripts. On Windows, run
`vitreus --register` once to add an unzipped copy to "Open with" and Default Apps.

Linux needs xkbcommon, Wayland or X11, Vulkan and fontconfig, which desktop
installs already have; the installer names any missing package.
</details>

**Updates.** When it opens, Vitreus checks in the background (at most every six
hours) for a newer release. If there is one, a small notice in the title bar
offers **Update**, which updates the same way you installed (Setup, install
script, Scoop, winget, Homebrew, or apt/dnf/zypper after asking for your
password) and reopens your
photo, or **Skip**, which stays quiet until the next version. The check fetches
one tiny file from GitHub and sends nothing about you; turn it off in Settings.

## Usage

```sh
vitreus photo.jpg     # or a folder; or just double-click a photo
```

| | Keys | Mouse |
|--|--|--|
| Next / previous | <kbd>→</kbd> <kbd>Space</kbd> / <kbd>←</kbd> <kbd>Backspace</kbd> | film strip, back/forward buttons, two-finger swipe |
| First / last | <kbd>Home</kbd> / <kbd>End</kbd> | |
| Zoom in / out | <kbd>↑</kbd> <kbd>=</kbd> / <kbd>↓</kbd> <kbd>-</kbd> | wheel (around the cursor) |
| Fit / actual pixels | <kbd>F</kbd> / <kbd>A</kbd> | double-click the photo |
| Pan | | drag the photo, anywhere, at any zoom |
| Rotate left / right | <kbd>L</kbd> / <kbd>R</kbd> | |
| Copy image | <kbd>Ctrl</kbd>+<kbd>C</kbd> | right-click menu |
| Show in folder | <kbd>W</kbd> | right-click menu |
| Move to trash | <kbd>Del</kbd> | right-click menu |
| Photo info (EXIF) | <kbd>I</kbd> | |
| Settings | <kbd>Ctrl</kbd>+<kbd>,</kbd> | sliders button |
| Full screen / hide bars | <kbd>F11</kbd> / <kbd>Tab</kbd> | |
| Open | <kbd>Ctrl</kbd>+<kbd>O</kbd> | drop a file on the window |
| Close | <kbd>Esc</kbd> | click the dimmed background |

On macOS <kbd>Ctrl</kbd> is <kbd>Cmd</kbd>, and the menu bar and Dock slide away
while Vitreus is in front so the photo has the whole screen (they're back as soon
as you switch apps, or point at the top edge for the menu).

### Settings

| | |
|--|--|
| **Scaling** | *Smooth* (bicubic, default), *Sharp* (Lanczos) or *Pixel perfect* (nearest neighbour: hard-edged pixels at any zoom, for pixel art and screenshots) |
| **Enlarge small photos to fit** | On by default; off shows small photos at their real size |
| **Check for updates** | The background release check above |

## Formats

- **Photos:** JPEG (EXIF orientation honoured), HEIC/HEIF, AVIF, JPEG XL, PNG and
  APNG, GIF and WebP (animated too), TIFF, BMP.
- **Camera RAW:** CR2, CR3, NEF, NRW, ARW, SRF, SR2, DNG, RAF, ORF, RW2, PEF, SRW,
  RAW, RWL, 3FR, IIQ, X3F. Vitreus shows the full-size JPEG the camera embeds in
  the file; it doesn't develop the raw sensor data.
- **Others:** Photoshop PSD/PSB (the flattened image), SVG, ICO, TGA, QOI, PNM,
  HDR, OpenEXR, DDS, farbfeld.

HEIC and AVIF use the system's decoder: on Windows the *HEIF Image
Extensions*, *HEVC Video Extensions* and *AV1 Video Extension* from the Microsoft
Store (Vitreus tells you if one is missing), ImageIO on macOS and `libheif` on Linux.

## Building

You need [Rust](https://rustup.rs). On Linux also a C toolchain, `pkg-config`
and the development packages for xkbcommon, Wayland, Vulkan, xcb and fontconfig
(e.g. `libxkbcommon-x11-dev libwayland-dev libvulkan-dev libx11-xcb-dev libfontconfig1-dev`).

```sh
git clone https://github.com/Nominy/vitreus
cd vitreus
cargo run --release -- path/to/photo.jpg
```

On Windows, `cargo btest-fast` runs the viewer's tests with Blaze. All seven
passed uncached on a journal-backed NTFS checkout with compiler `a5c525786358`.
Pass a name to run just one, e.g. `cargo btest-fast natural_order_matches_file_managers`.
This opt-in profile disables debug assertions only in `gpui` to omit its debug
inspector; Vitreus assertions stay on and dependency optimization stays at level 3.
Ordinary Cargo, `cargo btest`, and release profiles are unchanged. This test result
does not establish desktop startup or faster edits than Cargo.

`./install.sh --source` (macOS/Linux) or `.\install.ps1 -FromSource` (Windows)
builds and installs your checkout.

## Contributing

Issues and pull requests are welcome. Please run `cargo nextest run` before
sending a PR.

<details>
<summary>Project layout and releasing</summary>

| | |
|--|--|
| `src/viewer.rs` | the window: zoom/pan, film strip, bars, menus, settings panel |
| `src/loader.rs` | prioritized decode worker pool |
| `src/decode.rs`, `src/codecs/` | decoding, orientation, resizing; RAW, JPEG XL, PSD, HEIC/AVIF |
| `src/register.rs` | `vitreus --register`: Windows file-type registration |
| `src/update.rs` | update check and one-click update |
| `install.sh`, `install.ps1` | the install scripts |
| `assets/windows/vitreus.iss` | Windows Setup (Inno Setup) |
| `assets/linux/` | .deb/.rpm definition (nfpm), desktop entry, AppStream metadata |
| `scripts/` | release packaging (archives, Setup, DMG, .deb, .rpm) and package-manager manifests |
| `site/` | the website at nominy.github.io/vitreus |

To release: bump `version` in `Cargo.toml`, commit, then
`git tag vX.Y.Z && git push --tags`. The *Release* workflow builds Windows x64,
macOS arm64/x64 and Linux x64/arm64 and publishes the release with checksums,
the installers and `latest.json` (read by the in-app update check). The *Pages*
workflow publishes `site/` and the installers.

The landing page measures direct installer clicks with the ChatGPT Ads custom
event `download_click`, not completed downloads or installs. Measurement starts
on for new visitors unless their browser signals Global Privacy Control. The
checkbox by the download links remembers opt-outs. To verify after a Pages
deploy, click an installer with measurement enabled and check Ads Manager → Event Stream.

Each release also updates the Scoop bucket (`Nominy/scoop-bucket`) and the
Homebrew tap (`Nominy/homebrew-tap`) through the `PACKAGES_TOKEN` secret, and
opens a winget pull request once a `WINGET_TOKEN` secret exists.
</details>

## Acknowledgements

Inspired by Google's Picasa Photo Viewer and [FlyPhotos](https://github.com/riyasy/FlyPhotos).
Built on [GPUI](https://gpui.rs), the UI framework behind [Zed](https://zed.dev).
Wordmark set in [Sora](https://fonts.google.com/specimen/Sora) (OFL). Screenshot
photo from [Unsplash](https://unsplash.com) via [Lorem Picsum](https://picsum.photos).

## License

[MIT](LICENSE)
