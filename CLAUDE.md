# Notes for Claude

- After every successful change add an entry at the top of `CHANGELOG.md` (in English): **What changed**, **How**, **Result**, with the date and commit hash. Do not record failed attempts.
- Everything public on GitHub (code comments, commits, releases, README) is in English. Talk to the user in Czech, briefly.
- The interface is in `app.html` (Czech texts) and `en.js` (English texts), the window and engine in `src/` (Rust). `system.rs` + `view.rs` are for Windows, `linux.rs` + `view_linux.rs` for Linux with the same functions; keep both working. Build: `./build.ps1`, the result is in the `Aplikace` folder. Tests: `cargo test --release`.
- Before pushing a `v*` tag, write `.github/release-notes/v*.md`.
- Linux packages: `linux/PKGBUILD` (Arch), `linux/build-deb.sh` (run on Debian 12).
