# HandBrake Modern

Modern video conversion for Windows, built for speed. AV1, H.265, VP9 and HDR, encoding on your graphics card, and a queue that works on several videos at once. Free, in English and Czech.

**[Website](https://deb-git15.github.io/Modern-Handbrake/) · [Download](https://github.com/Deb-git15/Modern-Handbrake/releases/latest) · [Česky](https://deb-git15.github.io/Modern-Handbrake/cs/)**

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

Mac, Linux, DVD and Blu-ray are better served by the original for now.

## Install

Get the installer or `portable.zip` from [Releases](https://github.com/Deb-git15/Modern-Handbrake/releases/latest). Unpack the ZIP and run `HandBrake Modern.exe`.

It needs Windows 10 or 11 and the .NET 10 Desktop Runtime. If the runtime is missing, Windows offers to download it.

If something goes wrong, the log helps: gear icon → Log. It stays on your computer.

## Build

Needs .NET SDK 10. The engine is downloaded automatically and its checksum verified.

    dotnet publish -c Release

The result is in the `Aplikace` folder.

- `app.html` – interface and settings, builds the engine arguments
- `en.js` – English texts, keyed by the Czech wording in `app.html`
- `App.cs` – window, file dialogs and running the engine
- `HandBrakeModern.csproj` – build and engine version (`EngineVersion`, `EngineSha256`)

## Licence

GPL 2. Unofficial project, not affiliated with the HandBrake team. Icon: HandBrake Team, CC BY-SA 4.0. The screenshot shows Big Buck Bunny, © Blender Foundation, CC BY 3.0.
