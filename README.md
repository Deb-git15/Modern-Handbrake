# HandBrake Modern

> **Experimental branch.** Photos, stabilization, speech to text and AI enlarging are being tried out here and may break. There is no release of it, build it yourself. The photo mode also needs programs and AI models that are not available for download yet. For everyday use take the [released version](https://github.com/Deb-git15/Modern-Handbrake/releases/latest).

Modern video conversion for Windows, built for speed. AV1, H.265, VP9 and HDR, encoding on your graphics card, and a queue that works on several videos at once. Free, in English and Czech.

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
- stabilization of shaky video (downloads FFmpeg on first use)
- enlarging videos with AI on NVIDIA RTX cards, with adjustable strength (downloads NVEncC on first use, Windows 11, experimental)
- subtitles from speech, on your computer or through OpenAI (models are downloaded on first use)
- photos: RAW and all common formats, AI denoise and enlarging, lens correction, straightening, author and copyright, whole folders at once (experimental)
- a file size limit for photos and videos, the quality is worked out
- CPU, GPU and memory load shown for each codec
- presets you can use whole or in parts, night mode, encoding in the background

**And easy**

- settings in plain words, or technical values in professional mode

Mac, Linux, DVD and Blu-ray are better served by the original for now.

## Install

Get the installer or `portable.zip` from [Releases](https://github.com/Deb-git15/Modern-Handbrake/releases/latest). Unpack the ZIP and run `HandBrake Modern.exe`.

It needs Windows 10 or 11 with the Microsoft Edge WebView2 Runtime, which Windows 11 and up-to-date Windows 10 already have.

If something goes wrong, the log helps: gear icon → Log. It stays on your computer.

## Build

Needs Rust and the Visual Studio C++ Build Tools. The engine is downloaded automatically and its checksum verified.

    ./build.ps1

The result is in the `Aplikace` folder.

- `app.html` – interface and settings, builds the engine arguments
- `en.js` – English texts, keyed by the Czech wording in `app.html`
- `src/` – window, file dialogs, tray icon and running the engine
- `Cargo.toml`, `build.ps1` – build and engine version (`$engine`, `$sha`)

## Licence

GPL 2. Unofficial project, not affiliated with the HandBrake team. Icon: HandBrake Team, CC BY-SA 4.0. The screenshot shows Big Buck Bunny, © Blender Foundation, CC BY 3.0.

Lens data: [Lensfun](https://github.com/lensfun/lensfun) database, CC BY-SA 3.0, converted to `lenses.json` by `tools/lenses.py`. Photos also use ImageMagick, ExifTool, ONNX Runtime, SCUNet and Real-ESRGAN under their own licences.
