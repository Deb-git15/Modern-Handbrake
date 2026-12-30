# HandBrake Modern

Modern video conversion for Windows and Linux, built for speed. AV1, H.265, VP9 and HDR, encoding on your graphics card, and a queue that works on several videos at once. Free, in English and Czech.

**[Website](https://deb-git15.github.io/Modern-Handbrake/) · [Download](https://github.com/Deb-git15/Modern-Handbrake/releases/latest)**

![HandBrake Modern converting a video](docs/dark-en.webp)

## Why

[HandBrake](https://handbrake.fr) has an excellent engine. This app keeps it (the official HandBrakeCLI 1.11.2) and puts a modern interface around it.

**Fast**

- Two H.265 videos encode side by side straight after installing; the original does one at a time until you change its preferences. Four short Full HD videos took about 90 s instead of 115 s on an 8-core laptop. Expect 10 to 20%, for H.265 on the processor up to Full HD.
- NVIDIA, Intel and AMD encoding (AMD not tested yet).

**Modern**

- AV1, H.265 and VP9 with 10-bit colour and HDR, limited to what your computer supports
- filters compared before and after with a slider
- CPU, GPU and memory load shown for each codec
- presets you can use whole or in parts, night mode, encoding in the background

**And easy**

- settings in plain words, or technical values in professional mode

Mac, DVD and Blu-ray are better served by the original for now.

## Install

Get the installer or `portable.zip` from [Releases](https://github.com/Deb-git15/Modern-Handbrake/releases/latest). Unpack the ZIP and run `HandBrake Modern.exe`.

It needs Windows 10 or 11 with the Microsoft Edge WebView2 Runtime, which Windows 11 and up-to-date Windows 10 already have.

If something goes wrong, the log helps: gear icon → Log. It stays on your computer.

### Linux

Get the package from [Releases](https://github.com/Deb-git15/Modern-Handbrake/releases/latest) and run the command in its folder:

- **Arch Linux:** `sudo pacman -U ./handbrake-modern-*.pkg.tar.zst`. The engine comes from the `handbrake-cli` package.
- **Debian 12 and 13:** `sudo apt install ./handbrake-modern_*_amd64.deb`. It contains the engine.

The app is then in the menu and can be pinned to the dock. When it runs in the background, click its icon to open it; right-click → Quit completely ends it.

### CasaOS and other servers

The app opens in a browser on port 5800 and works with the videos in `/DATA/Media`.

- **CasaOS:** App Store → Custom Install → Import, and paste [docker-compose.yml](linux/casaos/docker-compose.yml).
- **Other servers with Docker** (64-bit Intel or AMD): download that file, change the folders in it and run `docker compose up -d`.

Set `VNC_PASSWORD` in the file unless you trust everyone in the network, and do not open the port to the internet. A converted folder appears inside the opened one when you open all of `/videos`. Encoding uses the processor only. The container is tried automatically before each release, on CasaOS itself it has not been tried yet.

## Build

On Windows it needs Rust and the Visual Studio C++ Build Tools. The engine is downloaded automatically and its checksum verified.

    ./build.ps1

The result is in the `Aplikace` folder.

On Linux: `cd linux && makepkg -si` on Arch, `linux/build-deb.sh` on Debian 12 (it lists what it needs, the package is in `bin/dist`).

- `app.html` – interface and settings, builds the engine arguments
- `en.js` – English texts, keyed by the Czech wording in `app.html`
- `src/` – window, file dialogs, tray icon and running the engine; `system.rs` and `view.rs` are for Windows, `linux.rs` and `view_linux.rs` for Linux
- `linux/` – packages for Arch and Debian
- `Cargo.toml`, `build.ps1` – build and engine version (`$engine`, `$sha`)

## Licence

GPL 2. Unofficial project, not affiliated with the HandBrake team. Icon: HandBrake Team, CC BY-SA 4.0. The screenshot shows Big Buck Bunny, © Blender Foundation, CC BY 3.0.
