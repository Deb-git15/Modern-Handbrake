# Notes for Claude

- After every successful change add an entry at the top of `CHANGELOG.md` (in English): **What changed**, **How**, **Result**, with the date and commit hash. Do not record failed attempts.
- Everything public on GitHub (code comments, commits, releases, README) is in English. Talk to the user in Czech, briefly.
- The interface is in `app.html` (Czech texts) and `en.js` (English texts), the window and engine in `App.cs`. Build: `~/.dotnet/dotnet publish -c Release`, the result is in the `Aplikace` folder.
- Before pushing a `v*` tag, write `.github/release-notes/v*.md`.
