# HandBrake Modern

Moderní, rychlá a jednoduchá aplikace pro Windows na převod videa, v češtině i angličtině. Vzhled je vlastní, video převádí oficiální motor [HandBrake](https://handbrake.fr) 1.11.2.

## Spuštění

Stáhni `portable.zip` nebo instalátor z [Releases](https://github.com/Deb-git15/Modern-Handbrake/releases). ZIP rozbal a spusť `HandBrake Modern.exe`. Po vlastním sestavení je aplikace ve složce `Aplikace`.

Potřebuje Windows 10 nebo 11 a .NET 10 Desktop Runtime. Když chybí, Windows při spuštění nabídne stažení. Složku `Aplikace` jde zkopírovat kamkoli.

Když něco nefunguje, pomůže log: ozubené kolečko → Log. Zůstává jen v počítači.

## Sestavení

Potřebuje .NET SDK 10. Motor se stáhne sám a ověří se jeho kontrolní součet.

    dotnet publish -c Release

## Soubory

- `app.html` – vzhled a nastavení, skládá přepínače pro motor
- `en.js` – anglické texty, klíčem je české znění z `app.html`
- `App.cs` – okno, výběr souborů a spouštění motoru
- `HandBrakeModern.csproj` – sestavení a verze motoru

Novější motor: změň v `HandBrakeModern.csproj` řádky `EngineVersion` a `EngineSha256`.
