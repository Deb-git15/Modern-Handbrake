# HandBrake Modern

Jednoduchá aplikace pro Windows na převod videa. Vzhled je vlastní, video převádí oficiální motor [HandBrake](https://handbrake.fr) 1.11.2.

## Spuštění

`Aplikace\HandBrake Modern.exe`

Potřebuje Windows 10 nebo 11 a .NET 10 Desktop Runtime. Když chybí, Windows při spuštění nabídne stažení. Složku `Aplikace` jde zkopírovat kamkoli.

## Sestavení

Potřebuje .NET SDK 10. Motor se stáhne sám a ověří se jeho kontrolní součet.

    dotnet publish -c Release

## Soubory

- `app.html` – vzhled a nastavení, skládá přepínače pro motor
- `App.cs` – okno, výběr souborů a spouštění motoru
- `HandBrakeModern.csproj` – sestavení a verze motoru

Novější motor: změň v `HandBrakeModern.csproj` řádky `EngineVersion` a `EngineSha256`.
