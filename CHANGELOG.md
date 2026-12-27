# Changelog – HandBrake Modern

Every successful change has three parts: **what changed**, **how** and the **result**.
Newest changes come first.

---

## 2026-12-27 – Enlarging videos with AI
Commit: `a6596e1`, branch `experimental`.

**What changed**
- Size > Resize > Enlarge has a new choice: ordinary, or with AI, with a strength of 0 to 100 % (default 70 %). It works in the 15 s sample, the queue and presets.
- Needs an NVIDIA RTX graphics card. HDR, discs and deinterlaced videos are enlarged the ordinary way and the app says why.
- Esc and "No" in the download question now cancel a download started there.

**How**
- NVIDIA RTX Video Super Resolution runs in NVEncC 9.45, a separate program downloaded after a click (290 MB, checksum verified, unpacked by the tar of Windows 11). No NVIDIA code is part of the app.
- Like stabilization, it writes a temporary copy that the engine then reads. Both share one list of steps (`beforeJob` in `app.html`, `prepare` in `engine.rs`).
- NVEncC gets the colours the engine found, otherwise untagged SD video would shift. It cannot jump to an exact time, so the engine cuts the sample out first. It refuses uncompressed surround sound without a channel layout, so that is turned into FLAC first.
- Program output is also split at a lone carriage return, which NVEncC uses for its progress.

**Result**
- `cargo test`: 14 passed. Clips of 2 to 20 s converted: crop, non-square pixels, rotation, stabilization, 10-bit, AVI, several audio and subtitle tracks, uncompressed 5.1, MP4 and MKV, the steps of the sample, pause, stop and cancelled download.
- 640 × 480 to 1440 × 1080 runs at about 180 fps on an RTX 4060 Laptop. Not tested: whole films, other graphics cards, Windows 10.

---

## 2026-12-27 – Photo presets, filters for one photo, author and copyright, a file size limit, straightening
Commit: `a6596e1`, branch `experimental`.

**What changed**
- Presets for photos, saved and applied whole or by part (Size, Filters, Format). The author and copyright stay out of them.
- Filters > "This one only": a photo can have filters of its own, copied to the checked photos with one click. Previous and next photo in Filters.
- The author and copyright are read from the photo and shown. For a whole folder they can be left, filled in where missing or overwritten.
- "File size" next to "Quality" for photos and videos: the user sets the most MB, the app finds the quality.
- Size > Rotate: straightening by up to 15° in steps of 0.1°, with a slider or a line drawn along the horizon. No automatic detection.
- Fixed older bugs: Opus or Vorbis copied into WebM gave a video without sound; portrait HEIC, AVIF and JPEG XL could have width and height swapped; the last button of the queue was half under the pinned bar; a broken photo said "Loading" for ever; photo job names stayed Czech in English.

**How**
- Own filters are kept on the photo (`x.own`) and copied into the queue. Straightening keeps the largest rectangle of the same shape and renders straight into it.
- ExifTool gets its arguments in a UTF-8 file, so any text in the author arrives as typed.
- Photos: the picture is developed once, only saving is repeated until the best quality that fits is found, camera data included. Videos: the bitrate comes from the length and the audio, in two passes where the encoder can. Graphics cards get a 5 % margin, NVENC also a maximum bitrate. When the file is still over, one more attempt with a lower bitrate follows.

**Result**
- `cargo test`: 13 passed. A joint test of all the features, 4 photos in all 8 formats: 32 files with the right size, limit, author, copyright and no location.
- Photo limit: 99 limits in 5 formats compared with every quality level, none over, always the best level. Straightening: 60 random jobs with the right size, 24 drawn lines exact to 0.1°.
- Video limit: usually 85–99 % of it. SVT-AV1 at small targets uses only 61–74 %. An encoder cannot go below its own minimum (SVT-AV1 1080p60, 0.2 MB for 10 s: 1.28×); the queue then says that the file did not fit.
- With none of the new options used, the arguments are the same as before except: the character set of IPTC and removed comments (photos), Opus and Vorbis into WebM (videos).
- Not checked: Lightroom, a real iPhone HEIC, AMD encoders, films of real length, copied PGS and VOBSUB subtitles with a limit.

## 2026-12-27 – Photos can be saved as DNG
Commit: `a6596e1`, branch `experimental`.

**What changed**
- DNG next to 16-bit TIFF, for Lightroom. ARW cannot be written, it holds data straight from Sony's sensor.

**How**
- ImageMagick writes a 16-bit TIFF with linear light in sRGB colours, ExifTool adds the tags that make it a linear DNG. The list of tags is in `photo.js`.

**Result**
- Pixels equal to the TIFF (difference about 0.00001) for RAW, JPEG, portrait, grey, CMYK and transparent photos. Camera data carried over, location removed when asked. A 24 Mpx photo has 145 MB.
- Windows opens the files, but shows them with a slightly different brightness than the TIFF, because its RAW decoder adjusts it by itself. So does this app when it opens such a DNG again.
- Not checked: Lightroom and Photoshop.

## 2026-12-27 – Photo list in line with the camera data, bottom bar easier to notice
Commit: `a6596e1`, branch `experimental`.

**What changed**
- In Photos > Basic the list and the camera data end at the same height, right above the bottom bar. The photo takes the space that is left.
- The hidden bottom bar shows 22 px instead of 5 px, with a light handle. The same in video mode.

**How**
- The two columns fill the height of the page instead of each computing its own. The camera data keep their height while the next photo loads, so the photo does not jump.

**Result**
- Both edges within 0.01 px at 1280x800, 1800x1000 and 1100x560, with 3 and 24 photos and with the bar pinned. Below 900 px the parts stay under each other. Light and dark mode checked.

## 2026-12-27 – Photo mode (experimental version)
Commit: `a6596e1`, branch `experimental` in a separate copy of the project. The released app is unchanged.

**What changed**
- A Video / Photos switch. Photos have the same layout as videos: Basic (list and camera data), Size, Filters, Format, and one shared queue.
- Opens JPEG, PNG, WebP, AVIF, HEIC, JPEG XL, TIFF, BMP and RAW, also whole folders with subfolders. Saves JPEG, HEIC, AVIF, WebP, JPEG XL, PNG and 16-bit TIFF.
- Size: shrink or enlarge by resolution, percent or aspect ratio, a crop frame moved with the mouse, rotation. Enlarging by Lanczos, bicubic, without smoothing, or AI.
- Filters with a real before and after: AI denoise, sharpening, light, saturation, and lens correction (curves, dark corners, coloured edges).
- Lens correction uses the data a Sony camera stores in its RAW, otherwise the Lensfun database with 1,580 lenses, automatically or chosen by hand. JPEGs are left alone in the automatic mode, because cameras correct them.
- "Keep subfolders" saves into `Edited (name of the folder)` with the same subfolders. Videos have it too.
- Camera data are carried over, the location can be removed.

**How**
- ImageMagick reads, edits and writes, ExifTool carries the camera data, ONNX Runtime runs SCUNet and Real-ESRGAN on the graphics card in small pieces. The app starts itself again for the AI part, so it can be stopped, paused, and cannot take the window down.
- HEIC: ImageMagick cannot write it, so FFmpeg encodes the picture and `src/heif.rs` puts it into the container.
- `src/lens.rs` moves the pixels, all numbers for a lens are prepared in `photo.js`. `tools/lenses.py` makes `lenses.json`, `tools/photo-model.py` prepares the models.
- The location is deleted after copying the camera data. Leaving it out of the copy did not work.

**Result**
- Three 24 Mpx photos (one RAW, two JPEG) with AI denoise into JPEG: 77 s on an RTX 4060 Laptop.
- A RAW from an a6400 with the 16-50 at 16 mm against the camera's own JPEG: details 24 px away without the correction, 9 px with the camera data and 9 px with the database (medians, photo 6,000 px wide).
- Checked on copies of the photos: all seven formats with camera data, without the location and without any data; transparency, grey, CMYK, rotated, tiny and broken files; RAW + JPEG of the same name; pause and stop; English; video encoding.
- Not checked: other graphics cards, RAW from cameras other than Sony, large batches. The models have no public download yet, the build copies them from `target/photo`.

---

## 2026-12-26 – Speech to text
Commit: `a6596e1`, branch `experimental`

**What changed**
- Speech to text works. On the computer: Parakeet v3 (fastest, 25 languages), CzechSpeech (most accurate in Czech), Whisper turbo and Whisper large-v3 (99 languages). Online: OpenAI gpt-transcribe and Whisper with the user's own key. Each has a description with accuracy, speed and memory.
- The result is a track in the video, an SRT file next to it, or text burned into the picture.
- Models are downloaded by a button, can be cancelled, continue after an interruption, and can be deleted.
- The time estimate learns the real speed of each speech model and of stabilization, as it already did for codecs, and the remaining time of a transcription follows its real progress.
- Speaker recognition and the other online services are hidden.

**How**
- whisper.cpp does the recognition. Its official build has no small version for graphics cards, so the Vulkan part comes from the llama.cpp release with the same source. It works with NVIDIA, AMD and Intel; when it fails, the processor takes over.
- FFmpeg extracts the first enabled audio track and Silero finds the speech. For Parakeet, CzechSpeech and gpt-transcribe the sound is cut in the pauses.
- Whisper runs without the text of the previous part (`-mc 0`), because large-v3 otherwise left out whole sentences.
- One general download replaced the one for FFmpeg only: fixed releases, SHA-256 checked before use.
- The key stays in memory and goes to curl through its input, so it is in no log and no list of processes.

**Result**
- 5 minutes of Czech read by different people (FLEURS, 470 words), RTX 4060 Laptop, whole path in the app: Parakeet 5 s and 14.0% wrong words, CzechSpeech 12 s and 10.4%, Whisper turbo 14 s and 12.8%, large-v3 30 s and 11.9%. About 0.9 GB of graphics memory, large-v3 2.1 GB. The accuracy shown in the app is the published one (CzechSpeech model card).
- Checked: all outputs in MP4, MKV and WebM, silence, a sample from the middle, pause, stop, cancelled and resumed download, a failing graphics card, a wrong key, no internet.
- OpenAI was checked only against a local stand-in, not the real service. Processor speed was measured on 30 s only, for turbo with another program running. Not checked: AMD, long films, real recordings with noise.

---

## 2026-12-26 – Stabilization
Commit: `a6596e1`, branch `experimental`

**What changed**
- New filter Stabilization (gentle, medium, strong) for shaky handheld footage. It only shifts, rotates and zooms the picture and never warps it. Uncovered edges are cropped away.
- It needs FFmpeg, which is not part of the app. The first time the filter is turned on, the app asks whether to download it (120 MB).

**How**
- FFmpeg with vid.stab measures the shake and writes a steady copy of the video into the temporary folder with all tracks in the same order. The engine then encodes that copy as usual.
- The download comes from a fixed release, is checked against its SHA-256 and unpacked with the curl, certutil and tar that Windows has. It is stored in the data folder of the app.
- Cropping is done before stabilizing, so black bars do not move into the picture. The time estimate includes stabilization, and these videos encode one at a time.
- Left out for 10-bit video, discs, and together with deinterlacing or detelecine; the filter says so.

**Result**
- Synthetic shake on a still picture: the change between frames fell from 14.9 to 5.2 (gentle) and 0.4 (medium, strong). No empty edges, also with sudden jolts.
- Checked in the app: download, all strengths, stop in each pass, pause, a 3 s sample, 8-bit HLG, recording date, a file with 2 audio and 8 subtitle tracks, custom crop, a preset saved before this change. The older tests t1 and q8 give the same results.
- Not checked: real camera footage, long videos.

---

## 2026-12-20 – Version 0.4
Commit: 00a9fb9

**What changed**
- Version 0.4, the first release without .NET.
- Fixed in the Rust shell: a close request from outside (Task Manager, taskkill, an installer) could leave the window open and ignoring everything.

**How**
- The hidden window that delivers the events now ignores the close message.

**Result**
- The hang was reproduced by sending that message, and no longer happens; taskkill closes the app.
- In one run of the whole test set the app quit early in two tests. Both passed when repeated alone (closing three times); the cause is not known.

---

## 2026-12-20 – The Windows shell rewritten in Rust
Commit: 9b3e486

**What changed**
- The window, file dialogs, tray icon and engine runner are written in Rust (`src/`) instead of C#. The interface (`app.html`) and the engine are the same.
- The .NET Desktop Runtime is no longer needed. The program itself has about 1.5 MB.

**How**
- tao and wry show the page in WebView2, with the same data folder and address as before, so settings and learned estimates stay.
- `build.ps1` replaces the .NET project file; `release.ps1` and the release workflow use it.

**Result**
- The same x264, x265 and SVT-AV1 jobs in the old and new build: identical engine arguments, files of the same size differing only in 12 to 49 bytes of metadata.
- The existing tests give the same results. Also checked: drag and drop, tray icon, second launch, closing while encoding, cleanup after a kill, 40 immediate stops, 8 encodes at once, the portable ZIP.
- Ctrl+wheel zoom works as before, a Windows shutdown during an encode leaves nothing behind, and the installer installs, starts and uninstalls. Choosing a file in the open dialog was checked by hand.
- Not checked: Smart App Control with the unsigned program, notification balloons, real discs.
- Windows only. Linux needs its own system layer.

---

## 2026-12-20 – Estimates that learn, 43 fixes from a full audit
Commit: 4a772cd

**What changed**
- The estimated time and size learn from every finished video on this computer, separately for each codec.
- Fixed in the resulting video: anamorphic video with side bars cropped was squeezed, an HDR video queued together with an SDR one lost its HDR, Decomb filtered every frame, BT.709 and BT.2020 damaged HDR colours, FLAC cut 24-bit sound to 16 bits, burned subtitles of other queued videos could be in the wrong language, a hand-made crop was carried to the next video.
- Fixed in the app: the queue stood still while a file dialog was open, the first click after editing a field was lost, the percentage was invisible for the first 20 %, shortcuts did not work with Caps Lock, keyboard focus was lost after each choice, a disc opened from the drive root got an invalid name, folders left after a crash were never deleted.
- Channel layouts the encoder cannot produce are disabled, and MP4 warns that it will convert MP2 and Vorbis sound.
- Several missing or wrong English texts. Unused styles, help texts and duplicate code are gone.

**How**
- 59 encodes of clips of 10 to 15 s, 6 codecs, various presets, qualities and resolutions. Eleven ways of learning were compared on them, always in many random orders.
- The base formula has measured speeds of presets and sizes per codec, and the size never exceeds the source. A running average per codec corrects it. Weighting by similar settings and a regression were no better, so the simplest one stayed.
- Videos encoded at the same time or paused do not teach the speed. When the engine reports no average (short videos), the clock is used.

**Result**
- Average error of the time 92 % → 35 % (median 24 %), of the size 175 % → 37 % (median 23 %), on the measured clips. The constants come from the same clips, so other videos may be less accurate at first.
- Checked in the running app: crop and pixel shape in 6 combinations with rotation, HDR and SDR in one queue, sound, shortcuts, queue with 1 to 4 videos, pause and stop, queue with an open file dialog, cleaning after a crash, both languages.

---

## 2026-12-20 – Website in English only
Commit: 8ea937d

**What changed**
- The Czech version of the website is gone. The app itself stays in English and Czech, and the page now says so next to the download button.

**How**
- The last Czech version is kept in the `archive-czech-website` branch. Its links were removed from the page, sitemap and README.

**Result**
- No link leads to the removed page.

---

## 2026-12-20 – Everything on GitHub in English, website about modern and fast
Commit: 9d02d74

**What changed**
- The website and README lead with modern formats and speed. Ease of use comes after that.
- The page has a dark opening, a chart of the measured queue speed, and a new row in the comparison.
- The changelog, release descriptions, code comments and project notes are in English.

**How**
- Speed numbers come from the measurements below (Two queued videos at once); the page states the conditions next to them.
- Renamed: `ZMENY.md` → `CHANGELOG.md`, `vydat.ps1` → `release.ps1`, `instalator.iss` → `installer.iss`, and the installer is now `…-setup.exe`.
- Release descriptions are in `.github/release-notes`. Editing a file there updates the release on GitHub.

**Result**
- The page fits desktop and phone widths in both languages. In the app only comments changed, and the queue test passed.

---


## 2026-12-20 – New website, mainly in English
Commit: cec54b3

**What changed**
- The website has a new look: what it is, why it exists, what is better and what is not. The main page is in English, the Czech one is at `/cs/`.
- A switch on the page shows the same setting in plain words and in technical terms. New screenshots in both languages, the main one in night mode too.
- The README is in English.

**How**
- Both pages share `docs/style.css`. Texts are edited in both `docs/index.html` and `docs/cs/index.html`.

**Result**
- Fits desktop and phone widths without sideways scrolling, works in light and dark and without JavaScript.

---

## 2026-12-20 – English and version 0.2
Commit: a649a8a

**What changed**
- The app is also in English. It asks for the language on the very first launch; later it can be switched in settings, even while encoding. Existing users keep Czech without being asked.
- The website and README lead with modern, fast and simple conversion.
- The installer follows the Windows language (Czech or English).

**How**
- English texts are in `en.js`, keyed by the exact Czech wording. `app.html` swaps them into the finished page, so saved presets work in both languages. A new Czech text also needs a line in `en.js`.
- The tray icon and system dialogs get the language from the page through the `lang` command.

**Result**
- Going through all tabs, filters, codecs and messages in English found no Czech text. Switching there and back does not change the engine settings.

---

## 2026-12-20 – Website
Commit: f42d938

**What changed**
- A page about the app: what it is, why it was made, why to use it and how to start.

**How**
- It lives in `docs` and GitHub Pages publishes it from the main branch.

**Result**
- Fits desktop and phone widths without sideways scrolling.

---

## 2026-12-20 – Portable version and installer
Commit: 37e1839

**What changed**
- When there is a `Data` folder next to the program, the app keeps settings, presets and the log in it. The folder can be carried on a USB stick with everything in it.
- The installer adds the app to the Start menu and it can be uninstalled normally. No administrator password needed.

**How**
- `App.cs` looks for the `Data` folder at startup. Both versions are built by the release script with Inno Setup 6. They need the .NET 10 Desktop Runtime.

**Result**
- After moving the folder the settings stayed, and nothing was saved outside it.
- Installing, starting, encoding, reinstalling and uninstalling all passed. Smart App Control, when on, blocks the installer because it is not signed.

---

## 2026-12-20 – Crop with rotation and mirroring
Commit: 184cb33

**What changed**
- Rotating by 90° or 270° together with mirroring now crops the right sides. Before, it cropped the opposite ones, even with automatic crop of uneven bars.

**How**
- The engine mirrors first and rotates after. `jobArgs()` in `app.html` now moves the crop sides in the same order.

**Result**
- All 8 combinations of rotation and mirroring with crop match the original.

---

## 2026-12-20 – Version 0.1: log and bug fixes
Commit: fe303dc

**What changed**
- The app keeps a log of what it did, errors and basic details of opened videos. Settings can open, find and delete it. It stays on the computer.
- Pause and Stop react to every click. Before, most clicks during encoding were lost (6 and 8 of 25 got through).
- When the first picked video had no audio, the others in the queue lost theirs. Now they keep it.
- A preset saved from a video without audio no longer breaks the preset menu.
- A WebM preset converts audio to Opus. Before, the video ended up silent.
- A click right after editing the name is not lost, and Ctrl+Enter uses the half-typed name.
- When something such as an antivirus holds the finished file, the app waits and at worst keeps it under a temporary name. Before, it would have deleted it.
- The remaining time is correct after a pause.

**How**
- The log is `%LOCALAPPDATA%\HandBrakeModern\log.txt`, written by `Log()` in `App.cs` and `log()` in `app.html`. The user folder path is replaced with `~`. Above 1 MB only the last 2000 lines stay.
- `renderStatus()` no longer recreates the button. `render()` waits while the mouse button is down. Default audio comes from `audioFor()`, audio for WebM from `webmAudio()`.

**Result**
- Pause and Stop: 25 of 25 clicks. All 21 tested combinations of codec, format, audio and filters encoded. No engine keeps running after the app crashes.

---

## 2026-12-20 – Closing, running in the background and notifications
Commit: fe303dc

**What changed**
- Closing the window while encoding, or with a waiting queue, asks first: red Close, grey Stay. The warning can be turned off.
- New option Keep running in the background (off by default): the window disappears, encoding continues and the app becomes an icon next to the clock.
- When the queue finishes and the window is not in front, a notification appears. It can be turned off.
- Starting the app again opens the window already running, even a hidden one.

**How**
- `closeAsked()` in `app.html` decides about closing and returns `hide`, `ask` or `quit`. `App.cs` only carries it out. If the page does not answer within 3 s, the window can be closed anyway. Decisions and texts are in the page because of a future Linux version.

**Result**
- Tested: closing with nothing to do, the warning and both buttons, the warning turned off, finishing two videos in the background, both notifications, a second launch. No engine or unfinished file was left after closing.

---

## 2026-12-20 – Two queued videos at once
Commit: fe303dc

**What changed**
- Two videos from the queue encode at the same time. It is on by default and can be turned off in settings (Encoding → Two videos at once). Professional mode also offers 3 or 4.
- Applies only to x265 with constant quality, output up to Full HD, a file as the source and a processor with at least 8 threads. Others run one at a time.
- Pause and Stop apply to both videos, Remove in the queue only to that one.

**How**
- In `App.cs` each encode has its own record in `encodes` and progress carries its number. In `app.html` running videos are in `S.runs` and the bar shows the first. `nextJob()` adds another when possible (`pairable`), up to `UI.many`. Speed is not learned from pairs, as that would distort the time estimate.

**Result** (laptop, four 15 s Full HD videos, x265 medium RF 24, 30 s breaks)
- Engine alone: 88.2 → 75.7 s and 76.3 → 68.8 s. In the app: 114.6 → 91.6 and 88.8 s (one at a time measured only once). Expect 10–20%.
- Size differs by at most 0.6%, SSIM is practically the same. Memory is about 2.4 GB instead of 1.2 GB. Three and four videos at once added nothing more.

---

## 2026-12-20 – Speed
Commit: fe303dc

**What changed**
- **x265** processes more frames at once and uses the processor better. Codec, quality and speed preset are unchanged.
- A video opens with 10 preview frames, the rest load in the background. Several files load four at a time.
- The Before/After filter comparison runs the engine only once.

**How**
- `frame-threads=8` in `jobArgs()`, only for x265 with constant quality and a processor with at least 8 threads. `morePics()` loads the remaining previews, `sample` returns a short video the window shows directly.

**Result** (laptop, short videos)
- Encoding x265 medium RF 24, three runs each: 15.4 → 14.8 s (Full HD), 17.9 → 16.6 s (1024 × 576), no change for an HDR video. A later test with a 15 s Full HD video showed no difference (18.3 and 18.2 s). File sizes are the same, and so are PSNR and SSIM for the first two.
- Opening a video: 3.3 → 1.9 s. Opening four videos: 9.8 → 2.3 s. Filter preview: 5.0 → 3.7 s.

---

## 2026-12-20 – The bottom bar stays visible with the queue open
Commit: d317b39

**What changed**
- While encoding (or when pinned), the bottom bar stays on top when the queue opens. Before, the queue covered it.

**How**
- The queue ends above the bar; a `ResizeObserver` keeps the bar's height in `--bar-h`.

**Result**
- Tested in the app during a real encode; Pause can be clicked with the queue open.

---

## 2026-12-20 – A working app
Commit: d01b874 (finished design), 775a83c (cleanup), 2788113 (app)

**What changed**
- The design became a real Windows app: `Aplikace\HandBrake Modern.exe`. It opens a file, a folder or a dropped video, shows real details and frames, encodes a queue, can pause and stop, and makes a 15 s sample.
- The Before/After comparison shows the real result of the filter.
- The codec menu follows what the computer really supports. The speed estimate improves after every finished video.
- An existing file is never overwritten, the new one gets a number. An unfinished file is deleted.
- Removed what the engine cannot do: scaling methods, denoising on the graphics card, BT.2390 mapping. Speech to text is marked as unfinished. Denoise is off at first.
- **Deleted** (2,403 files, still in git history): the HandBrake source code and old interfaces (`.github`, `contrib`, `graphics`, `gtk`, `libhb`, `macosx`, `make`, `pkg`, `preset`, `scripts`, `test`, `win`, `configure`, `.gitmodules`), its documents (AUTHORS, CODE_OF_CONDUCT, CONTRIBUTING, NEWS, README.markdown, SECURITY, THANKS, TRANSLATION) and the first designs `01-paper`, `02-drop`, `03-studio`, `index`.

**How**
- `App.cs` (.NET 10, WebView2) shows `app.html` and runs the official HandBrakeCLI 1.11.2. The switches are put together by `jobArgs()` and `filterArgs()` in `app.html`. The build downloads and verifies the engine.
- The font is bundled, the app needs no internet.

**Result**
- Tested on a laptop with real videos: all 9 codecs (8 and 10-bit), audio, subtitles, rotation, HDR, WebM, broken files and closing in the middle of an encode.
- Not tested: DVD and Blu-ray, AMD graphics, HDR10+ and Dolby Vision, long videos.

---

## 2026-12-20 – Professional mode, codec in the file name and fixes
Commit: d01b874

**What changed**
- **Professional mode** in settings (on by default). Turned off, it hides technical options and says Good and Medium instead of RF 24 or medium. A technical option stays visible when it has been changed.
- **Codec in file name** (Basic, Output): adds the codec and quality to the end of the name, such as `video_AV1-35.mp4`. Windows does not allow a slash in file names.
- **Save as** has a folder icon that opens the folder dialog. The path and the name can be edited and stay.
- **Filters:** the Before/After comparison has a slider and is not shown for a filter that is off. A rotated picture is now cropped correctly.
- **Dimensions:** size choices are stacked, and the scaling method has no sketch.
- **Subtitles:** a Choose model button where the model is missing.
- Removed Recently opened and needless "i" icons (panel titles, Save as, Model, Mode, bottom bar). Choose which is in the middle of the menu.
- **Fixes:** Stop asks "Are you sure?", speech to text cannot start without a model, key or address, no scrollbar on the tabs, the bottom bar is low in a small window and messages do not cover it, "Off" is readable.

**How**
- `pro()` and `simple()` hide rows with `pro:true`, `qualityName()` and `speedName()` turn numbers into words. `missing()` and `ready()` guard speech to text. `outName()` and `setPath()` build and read the path.

**Result**
- Tested in a browser in both modes and three window sizes, no console errors. The system folder dialog was only tested with a stand-in.

---

## 2026-12-20 – Sun and moon
Commit: d01b874

**What changed**
- Night mode in settings is switched with a sun and a moon instead of a checkbox. It has no "i", it is clear without one.

**How**
- It is still a checkbox (`.sw input`) that only looks like a switch, so it works from the keyboard too.

**Result**
- Tested in a browser in both modes, no console errors.

---

## 2026-12-20 – Night mode and changing the model
Commit: d01b874

**What changed**
- Settings (the gear) have a **Night mode** switch. The choice is remembered.
- After choosing a model, one line stays with the file path and a **Change** button, in case the wrong file was picked.

**How**
- Dark colours are in `:root.dark`, switched by `UI.dark` in `hbm-ui`. New variables: `--inv` (tooltip, toast), `--bar` (bottom bar), `--on-ink` (text on `--ink`). A short script in the head sets the mode early so the page does not flash white on start.

**Result**
- Tested in a browser in both modes, also after a reload. No console errors.

---

## 2026-12-20 – Deleting from the queue, cleaner tabs
Commit: d01b874

**What changed**
- Every video in the queue has a **Remove** button and there is **Clear queue** at the bottom. Clearing the queue or removing the video being encoded needs a second click.
- After removing the video being encoded, the next one starts.
- The numbers on the tabs are gone (Audio 1/3, Filters 1).
- The download instructions for a model disappear once a file is chosen.

**How**
- `removeJob()` and `nextJob()`. During encoding only the progress bar is redrawn, not the whole list, otherwise clicks on Remove would be lost.

**Result**
- Tested in a browser: removing a waiting and a running video, clearing the queue, finishing and moving on to the next. No console errors.

---

## 2026-12-20 – Plain explanations and model downloads
Commit: d01b874

**What changed**
- Individual choices also have an "i" (such as Track in the video, SRT file, MP4, 10-bit), and so do all labels in Subtitles. The texts avoid jargon and say what to pick if you are unsure.
- Models are not part of the app. Choosing a local model shows instructions: a download link, the size and a file picker. While it is missing, the left list says so.
- Online services have a link to where to get an API key.

**How**
- Texts for choices are in `OPT` keyed by "setting:value" and `seg()` adds them by itself. Model links are in `DL`, key links in `KEYURL`.

**Result**
- All tabs checked automatically: no label or switch without an "i". The links respond, no console errors.

---

## 2026-12-20 – Subtitles tab with speech to text
Commit: d01b874

**What changed**
- New **Subtitles** tab: subtitles from the source (do not keep, keep, burn in), speech to text, who is speaking, language and output (track in the video, SRT, burn in).
- Transcription on the computer (Parakeet TDT 0.6B v3, Whisper large-v3-turbo, Whisper large-v3), through a service with your own API key (ElevenLabs, Soniox, AssemblyAI, Deepgram) or through your own server.
- Speakers are told apart and marked by name or colour; names are filled in by hand.
- Only local models have load bars, online services and your own server do not.
- Subtitles are also part of a preset. The green progress line is twice as thick (8 px).

**How**
- Settings are in `S.t`, the list of models in `ASR`. API keys are only in memory (`KEYS`), never saved to `localStorage` or presets.
- Models checked on the web on 2026-12-20. Left out: OpenAI `gpt-4o-transcribe-diarize` (ends on 2027-02-26) and Voxtral (Czech is not among its languages).

**Result**
- Tested in a browser: all choices, separate keys for services, names in the sample, a source without subtitles. No console errors.
- It is only a mock-up, nothing is transcribed or sent.

---

## 2026-12-20 – Green progress line with a percentage
Commit: d01b874

**What changed**
- While encoding, a green line grows under the film strip in the bottom bar. The percentage sits at its end and moves with it.

**How**
- `#head` has a width set by progress instead of a position. Up to 20% the number is to the right of the line's end, then to the left so it fits.

**Result**
- Tested in a browser at 4, 63 and 99%, no console errors.

---

## 2026-12-20 – Presets in parts
Commit: d01b874

**What changed**
- The top bar has a **Presets** button. Save current settings asks for a name and parts: Dimensions, Filters, Video, Audio, Output.
- Clicking a name uses the whole preset, clicking a part only that part. Audio can come from one and video from another, and the result saved as a new preset.
- Dark parts match the current settings. The same name overwrites a preset (the button changes to Overwrite), deleting needs a second click.

**How**
- The `PARTS` object says how to read, fit and apply each part. Presets are in `localStorage` (`hbm-presets`).
- `fit` adapts a preset to the source and computer: automatic crop and number of tracks by the video, channels by the track. A codec the computer does not support is replaced by x265.

**Result**
- Tested in a browser: saving chosen parts, combining two presets, overwriting, deleting and using audio on all three sources. No console errors. AV1 NVENC from a laptop is correctly replaced by x265 on the main PC.

---

## 2026-12-20 – The same motion for all controls
Commit: d01b874

**What changed**
- Switches (such as Sample rate, Channels, format), chips and tiles share one motion: the highlight slides from the previous choice to the new one.
- Sliders glide to the chosen value, also after clicking the track.
- Checkboxes have their own look and a smooth tick. Warnings and newly shown sliders fade in.

**How**
- The highlight is a `::before` layer on the selected choice. `motion()` moves it from the place remembered by `snap()`.
- A slider has `--v` (real value) and `--p` (animated). The thumb moves by the difference through `cqw`.

**Result**
- 26 switches of choices in all tabs clicked automatically, the highlight moved in all of them. Slider and checkbox checked separately, no console errors.

---

## 2026-12-20 – Smooth animations
Commit: d01b874

**What changed**
- Switching tabs slides the underline and eases the content in. Choosing in the left list slides the green bar and fades the detail.
- Menus, the queue and the backdrop open and close smoothly. Buttons and tiles react to hover and press.
- Resetting sizes is smooth, dragging a handle stays immediate. The Queue count jumps briefly after adding.

**How**
- `render()` rebuilds the content, so `snap()` remembers the position of the selection and `motion()` moves it afterwards. Only what really changed is animated.
- Menus use `@starting-style` and `allow-discrete`, sizes use variables registered through `@property`.
- Animations take 0.2 to 0.4 s. With animations turned off in Windows there are none.

**Result**
- Tested in a browser: tabs, list, tiles, menu, queue and size reset. No console errors.

---

## 2026-12-20 – Settings: resizable areas and turning off help
Commit: d01b874

**What changed**
- A gear at the far right of the top bar opens Settings.
- **Show:** the "i" help and the CPU, GPU and RAM load bars can be turned off.
- **Resizable areas:** the top bar, bottom bar, left list and queue can each get a handle for dragging. Off by default.
- A double-click on a handle resets one area, Reset sizes resets all of them.

**How**
- Sizes are the CSS variables `--top`, `--strip`, `--side` and `--queue`. Limits are in `PANES`, visibility switches in `SHOW`.
- Everything is saved to `localStorage` (`hbm-ui`). Handles also work with arrow keys. In a narrow window (up to 900 px) they are hidden.
- Default mouse behaviour is off on the handle, otherwise the browser started dragging selected content and the resize ended early.

**Result**
- Tested in a browser: dragging all four areas, limits, arrow key, double-click, reset, turning a handle off, hiding "i" and load bars, and saving across a reload. No console errors.

---

## 2026-12-20 – Add to queue: first video, all, or chosen ones
Commit: d01b874

**What changed**
- With several videos picked, Add to queue opens a menu: **First video** / **All selected** / **Choose which** (a list to tick). With one video it adds it straight away.
- The source name shows how many videos are selected.

**How**
- The picked videos are in `S.picked`. `jobFor()` creates a job for each video with the same settings. Automatic crop and the number of audio tracks follow the particular video.

**Result**
- Tested in a browser: the first video, all three, ticked ones, one video without the menu, closing with Esc. Adding does not change the settings.

---

## 2026-12-19 – 10-bit mode and HDR
Commit `173d3d6`

**What changed**
- The Video tab has a new **Colour depth** item: an 8-bit / 10-bit switch.
- With an HDR source you can **Keep HDR** (HDR10 / HDR10+) or **Convert to SDR** with tone mapping (Hable, Reinhard, Mobius, BT.2390).
- When keeping HDR, dynamic HDR10+ metadata can be carried over (Dolby Vision is prepared, the test source has none).
- The separate "H.265 10-bit" tile is gone. 10-bit is now an option for every codec that supports it.

**How**
- Functions `can10()` (everything but hardware H.264), `canHDR()` (H.265, AV1, VP9), `canDyn()` (dynamic metadata only x265 and SVT-AV1), `effDepth()` and `hdrKeep()`.
- The user's choice is remembered. When a codec does not support 10-bit, 8-bit is used with a warning; 10-bit returns with a capable codec.
- An HDR source turns 10-bit on by itself. The estimate counts 10-bit software encoding as 12% slower.
- Fixed a style bug: checkboxes directly in a block had the box and the text below each other.

**Result**
- Tested: x265 keeping HDR10+, conversion to SDR, NVENC H.264 (10-bit disabled with a warning), NVENC AV1 (HDR yes, dynamic metadata no), an SDR source (only the bit switch). No console errors.

---

## 2026-12-19 – Load legend removed
Commit `80d659a`

**What changed**
- The line "Load: 1 low, 2 medium, 3 high…" is gone from the Video and Filters tabs. The bars in the tiles stayed.

**How**
- Removed the `LEGEND` constant, its use and the `.legend` styles.

**Result**
- Tested in a browser on both hardware profiles, no console errors.

---

## 2026-12-19 – Codecs by hardware, obvious texts removed
Commit `d084473`

**What changed**
- The Video tab shows only codecs the computer really supports. Each group carries the name of the processor or graphics card.
- Texts explaining obvious things are gone (intros under headings, captions under checkboxes, hints under choices).
- Load bars no longer overflow the tiles.

**How**
- An `HW` object with two profiles: the main PC (Ryzen 5 7600X + RTX 3080) and a laptop (Core i5-12450H + RTX 4060 Laptop + Intel UHD). `codecGroups()` filters groups and codecs by the profile.
- Only texts with concrete numbers stayed: the recommended RF with a size estimate and the speed estimate.

**Result**
- Main PC: processor + NVENC with H.265 and H.264 only (a 3080 cannot encode AV1). AMF and QSV disappeared.
- Laptop: processor + NVENC with AV1, H.265, H.264 + Quick Sync with H.265, H.264.
- Tested in a browser on both profiles and all tabs, no console errors.

---

## 2026-12-19 – Scaling and denoising on the graphics card, no legend in Dimensions
Commit `c9aa046`

**What changed**
- The scaling method got a Graphics card group: Lanczos (Vulkan), CUDA Lanczos, and EWA Lanczos for enlarging.
- Denoise got NLMeans on the graphics card.
- The Dimensions tab no longer has a legend for the load bars.

**How**
- `SCALE_DOWN` and `SCALE_UP` got items with a `gpu` flag, split into Processor and Graphics card when drawn. Each new item has an explanation and load in `HOW`.

**Result**
- Works in the mock-up. The HandBrake engine has no such filters, they would have to be added through FFmpeg `libplacebo`, `scale_cuda` and `nlmeans_vulkan` / `nlmeans_opencl`. (Later removed from the app.)

---

## 2026-12-19 – Models explained, CPU/GPU/RAM load, no superfast
Commit `74a8b17`

**What changed**
- Every model and codec has an "i" explaining how it works (scaling, filters, codecs, audio formats).
- Each model shows CPU, GPU and RAM load bars: 1 green, 2 orange, 3 red, grey means not used.
- The superfast preset is gone from x264/x265 encoding speed.
- The About the video panel has no "i" icons.

**How**
- A new `HOW` object (explanation + load) and the functions `load()` and `tileX()` that add the "i" and the bars to tiles.
- A click on an "i" inside a tile is caught, so it does not select the tile.

**Result**
- Tested in a browser, no errors. Load values are estimates based on the algorithms, not measurements.

---

## 2026-12-19 – Hiding status bar and "i" help
Commit `fd7f3f1`

**What changed**
- When nothing is encoding, the status bar is only a thin line. It slides out on hover. The Pin button keeps it open.
- Every setting got an "i" with help on hover.

**How**
- The bar sits in `.barwrap` with an invisible 12 px zone above the line. Pinning is saved to `localStorage`.
- Help texts are in `TIPS`. One floating `#tip` element shows next to the "i" on hover or keyboard focus.

**Result**
- Tested: the bar hides and slides out, pinning survives a reload, clicking an "i" does not toggle the checkbox.

---

## 2026-12-19 – Dimensions: resolution sketch centred at the bottom
Commit `06853af`

**What changed**
- The "3840 × 2160 → 1920 × 1080" sketch is centred at the very bottom of the panel.

**How**
- The detail panel is a flex column with the window's minimum height and the sketch has `margin-top: auto`.

**Result**
- Checked on a screenshot.

---

## 2026-12-19 – Mock-up of the whole app from sketches
Commit `c8380b4`

**What changed**
- New file `design/app.html`: the toolbar (Open, Add to queue, Start, Queue), the tabs Basic, Dimensions, Filters, Video, Audio and the status bar.

**How**
- One HTML file without libraries. The Instrument Sans typeface, with green from the sketch as the only accent.
- Every tab: a list of settings on the left, details of the chosen item on the right.
- Progress is shown on a film strip made of frames from the video. Encoding is simulated.

**Result**
- Clicked through in a browser, no errors.

---

## 2026-12-19 – First three HTML designs
Commit `0cf5161`

**What changed**
- The `design/` folder got the designs Paper, Drop and Studio and an `index.html` to choose from.

**How**
- Checking screenshots led to two fixes: invisible cards in Drop and an empty space in the preview in Paper.

**Result**
- Working clickable mock-ups.

---

## 2026-12-19 – HandBrake source code imported
Commit `fe480c5`

**What changed**
- The HandBrake source code was added to the repository.

**How**
- A shallow clone of `HandBrake/HandBrake` (commit `6f8286e`), copied without history in a single commit.

**Result**
- The code is in the repository. It is not a fork, so changes in the original do not arrive by themselves.
