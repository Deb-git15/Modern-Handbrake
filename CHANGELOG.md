# Changelog – HandBrake Modern

Every successful change has three parts: **what changed**, **how** and the **result**.
Newest changes come first.

---

## 2026-12-30 – 0.5: fixes before the release, .deb and a CasaOS image built on GitHub
Commit: bbdff79

**What changed**
- Fixed: when the first video had mono sound, every other video in the queue was converted to mono too. Each video now keeps stereo when it has it.
- Fixed: videos with very long names (about 240 bytes on Linux) could not be converted.
- Fixed: a whole drive or a container volume opened as a folder (`/videos` on CasaOS, a USB drive) has no place next to it for the converted copy. The copy is made inside it and is left out when the folder is opened again.
- Fixed: opening a drive on Windows also took deleted videos from its recycle bin. Hidden folders are left out there as well.
- Fixed: on Linux a second user of the same computer could not start the app, because the temporary folder belonged to the first one. The folder with previews is now readable only by its owner.
- Fixed: the comment of the source was not visible in MKV, players show only one. Both are in one comment now, as in MP4.
- Fixed: a pause clicked while the previous encode was still ending did nothing. A processor limit changed while encoding no longer spoils the estimate of speed.
- Only the first 20 open videos keep their preview pictures, the others get theirs while they encode. Hundreds of 4K videos could fill the temporary folder, which is often in memory.
- "All selected" clicked while a folder is loading also remembers the name and comment settings of that moment. Dropping a folder without videos says so. When no program can play the sample or open the log, the app says so.
- CasaOS: a ready image `ghcr.io/deb-git15/handbrake-modern`, installed by importing `docker-compose.yml`. The `.deb` is back in the release.

**How**
- `files::place` tries to create a folder next to the opened one (on Linux it also has to be the same disk) and sends the place to the page as `to`; `is_copy` knows the names made by `treeOut`.
- `release.yml` builds the engine and the `.deb` on Debian 12, installs it on Debian 12 and 13, builds the container and converts a folder with subfolders in each of them and on Arch (`.github/try-linux.sh`). The Windows trial also covers a subfolder, the comment and the processor limit.

**Result**
- `cargo test --release` passes on Windows (12 tests), Arch and Debian (14), two are new.
- GitHub, a folder with a subfolder converted to AV1 MP4 with the right channels and comment: the installer and the portable version on Windows, the packages on Arch, Debian 12 and 13, the container (its page opens, the copy is made inside `/videos` and belongs to the user). On Windows the engine kept to one core of two when limited while running.
- Linux (CachyOS): a file name of 248 bytes, a folder on its own mount, 30 videos added while loading, a pause during a stop, quitting while encoding, MKV and WebM, a camera video on NVENC; 318 clicks through all settings gave no broken switch.
- Not tried: CasaOS itself, folders in the recycle bin of a real Windows drive (only a hidden folder), a second user on one computer.

---

## 2026-12-29 – "All selected" adds the whole folder even while it is loading
Released in 0.5.

**What changed**
- Fixed: adding all videos to the queue took only those already loaded, 254 of 511 in a large folder. The rest now follows by itself as it loads, with the settings from the moment of the click. The menu and the message show the full number.

**How**
- `S.left` counts the videos still loading, `S.rest` keeps the settings and `addRest` adds each new video. Clearing the queue or opening something else cancels it; if the queue runs out first, encoding goes on with the next video.

**Result**
- Linux: "All selected" clicked with 4 of 80 clips loaded, settings changed afterwards: 80 jobs, all with the original settings. Clearing and stopping while loading also tried.

---

## 2026-12-29 – Bit depth chosen by each video
Released in 0.5.

**What changed**
- Video > Colour depth has a new default "Match video": 10-bit for HDR and for videos that already have 10 bits, 8-bit for the rest. In the queue it is decided for each video, before that the first video decided for most of them. H.264 stays 8-bit, few devices play it in 10.
- A depth chosen by hand now applies to every video. With 8-bit, HDR is converted to SDR.

**How**
- `S.v.bits` (`auto`, 8 or 10) replaces `S.v.depth`; presets saved earlier use `auto`.

**Result**
- Linux, six clips converted to AV1 in one queue: SDR H.265 and H.264 gave 8-bit, HLG (10-bit and 8-bit source), HDR10 and 10-bit SDR gave 10-bit, HDR stayed HDR. The queue is the same whether an SDR or an HDR video is first.

---

## 2026-12-29 – Choice of what goes to metadata, processor limit
Released in 0.5.

**What changed**
- "Note the conversion in metadata" has buttons for its parts (app, codec, quality, preset), a field for the user's own text and a preview, for example `HandBrake Modern, AV1 (SVT-AV1), RF 30, preset 6, my text`. The choice is remembered.
- Video > Encoding speed has "Processor limit", in cores or percent. It is remembered, applies to codecs that run on the processor and to the 15 s sample, and can be changed while encoding.

**How**
- The engine may run only on chosen processors: `sched_setaffinity` for each of its threads on Linux, `SetProcessAffinityMask` on Windows. Cores are taken whole with both their threads, percent is rounded to threads. The estimated time counts with the limit.

**Result**
- `cargo test --release` passes (12 tests, one new). Linux, Ryzen 5 7600X (6 cores, 12 threads), AV1 in Full HD, load of the engine: 2 cores about 390 %, 50 % about 570 %, 4 cores about 750 %, no limit about 900 to 1000 %; each change took effect on the running video.

---

## 2026-12-29 – Whole folders with subfolders, a note about the conversion in metadata
Released in 0.5.

**What changed**
- Opening or dropping a folder also finds the videos in its subfolders. Hidden files and folders and links to folders are left out.
- Basic > Output has a new choice "Keep folders", on by default for a folder: `Videos` is converted to `Videos AV1-30` next to it (codec and quality), with the same subfolders. The folder button chooses another place for it.
- Basic > Output has a new choice "Note the conversion in metadata", on by default: the comment of the video says how it was converted. The comment of the source stays above it.

**How**
- `files::videos` returns the opened folder with every video found in it, `treeOut` in `app.html` makes the output folder from it.
- HandBrakeCLI cannot write its own comment, so the new `src/tag.rs` adds it to the finished file in place, before it gets its final name: `©cmt` in MP4 (the video data moves when the header is first), a `Tags` element linked from the `SeekHead` in MKV and WebM. A file with an unexpected structure is left as it is.

**Result**
- `cargo test --release` passes (11 tests, three new). Linux, on a virtual display: a folder with subfolders and AV1, H.265 and H.264 MP4 clips was converted to AV1 MP4; all files decode without errors, can be seeked and have the comment. MKV and WebM were tried with one clip each.
- A folder with 512 videos opens at about 160 videos a minute. Not tried: Windows, discs inside a folder, files over 4 GB.

---

## 2026-12-22 – 0.4.1: smaller program, temporary previews cleaned up
Commit: ea62116

**What changed**
- The program is optimized for size (`opt-level = "s"`): 1.27 MB -> 1.06 MB in the Arch package.
- Filter comparisons keep only the newest previews; the engine files of older ones are deleted. The preview pictures of videos that are no longer open (and not in the queue) are deleted when other videos are opened. A failed or stopped scan removes its folder.
- Progress is not drawn while the page is hidden; it is drawn when the window comes back.

**How**
- New page command `forget`: the window deletes only files named by `unique()` in its temporary folder.
- A `v*` tag now builds the Windows files and the Arch package on GitHub and publishes them only after `.github/try-windows.mjs` passed. A `build-*` branch does the same without publishing.

**Result**
- `cargo test --release` passes (8 tests, one new). Linux, on a virtual display: opening two videos and ten previews deleted the folders of the first video and of the trimmed preview. The Arch package installs and starts.
- Windows, first run since the Linux version was added: the installed and the portable app opened a video with accents in its name, encoded it to H.264 and H.265, deleted its temporary files and closed. Encoding on a graphics card was not tried.
- There is no Debian package of 0.4.1, the website and README link to the one of 0.4.

---

## 2026-12-21 – Linux packages in release 0.4, website
Commit: f274cd8

**What changed**
- The Arch and Debian packages are attached to release 0.4. The website, README and release notes describe Linux.

**How**
- The published Arch package is built for every x86-64 processor (`-C target-cpu=x86-64`; the default of CachyOS is only for the processor of the building computer), without paths and the package list of that computer.

**Result**
- The published Arch package starts and opens a video. The Debian package is the one tested on clean Debian 12 and 13.

---

## 2026-12-21 – Linux: Arch, Debian and CasaOS
Commit: dd7d1c9

**What changed**
- The app runs on Linux as a normal desktop app: menu and dock icon, "Open with" for videos, file dialogs and notifications of the desktop. Windows stays as it was.
- Packages: `linux/PKGBUILD` for Arch, `linux/build-deb.sh` for Debian 12 and newer, `linux/casaos` shows the app in a browser on servers without a desktop.
- There is no tray icon on Linux. A window hidden in the background is opened by clicking the app icon, its menu has "Quit completely".

**How**
- `linux.rs` and `view_linux.rs` have the same functions as `system.rs` and `view.rs`; the WebView2 code moved from `main.rs` to `view.rs`. The page runs in WebKitGTK.
- Arch uses its own `handbrake-cli`. The Debian package has HandBrakeCLI 1.11.2 built from the official source, because Debian's is older and there is no official Linux build.
- The engine deletes its previews when it ends; on Linux, Landlock takes away its right to delete.
- The frames for comparing filters are pictures made by the engine on Linux, because WebKit showed paused videos unreliably.

**Result**
- On CachyOS: all six offered codecs including NVENC in two containers each, with the window hidden; three videos at once, pause, stop, existing names, choosing a file, killing the app while encoding. Also started under Wayland (GNOME's compositor).
- The package installs, starts, encodes and uninstalls on clean Debian 12 and 13. The CasaOS version was run from the unpacked image without Docker.
- The Windows code passes the compiler check, but was not run on Windows after the split.
- Not checked: Docker and CasaOS themselves, dragging files into the window, real discs, AMD and Intel encoding (not in the Linux engines used here).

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
