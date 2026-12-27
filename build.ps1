# Builds the app and puts everything it needs into one folder (default: Aplikace). Needs Rust and the MSVC Build Tools.
param($Out = "$PSScriptRoot\Aplikace")
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Set-Location $PSScriptRoot
$engine = '1.11.2'
$sha = '80bfe8d5f5d11cc3ef76b834add3ed4e82dee6523ffeb435c283f88b1a21f09d'

$cargo = if (Test-Path "$HOME\.cargo\bin\cargo.exe") { "$HOME\.cargo\bin\cargo.exe" } else { 'cargo' }
& $cargo build --release --locked
if ($LASTEXITCODE) { throw 'Build failed' }
New-Item -ItemType Directory -Force "$Out\Data" | Out-Null # portable: its own settings and log, separate from the released app
# programs and models for photos, prepared by hand for now (tools\photo-model.py makes the models)
if ((Test-Path target\photo) -and -not (Test-Path "$Out\Data\photo")) { Copy-Item target\photo "$Out\Data\photo" -Recurse }
Copy-Item target\release\handbrake-modern.exe "$Out\HandBrake Modern Experiment.exe" -Force
Copy-Item app.html, en.js, photo.js, lenses.json, font.woff2, font-ext.woff2, COPYING, LICENSE $Out -Force

# the engine is downloaded once from the official release and its checksum is verified
$zip = "$PSScriptRoot\target\engine-$engine.zip"
if (-not (Test-Path $zip)) { Invoke-WebRequest "https://github.com/HandBrake/HandBrake/releases/download/$engine/HandBrakeCLI-$engine-win-x86_64.zip" -OutFile $zip -UseBasicParsing }
if ((Get-FileHash $zip).Hash -ne $sha) { Remove-Item $zip; throw 'The engine download does not match its checksum' }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::OpenRead($zip)
try { [IO.Compression.ZipFileExtensions]::ExtractToFile($archive.GetEntry('HandBrakeCLI.exe'), "$Out\HandBrakeCLI.exe", $true) }
finally { $archive.Dispose() }
