# Builds the installer (Inno Setup 6) and the portable ZIP into bin\dist
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$v = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([\d.]+)"').Groups[1].Value -replace '\.0$'
$out = "$PSScriptRoot\bin\dist"; $dir = "$out\HandBrake Modern"
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
& "$PSScriptRoot\build.ps1" -Out $dir
$iscc = Get-Item "$env:LOCALAPPDATA\Programs\Inno Setup *\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup *\ISCC.exe", "$env:ProgramFiles\Inno Setup *\ISCC.exe" -ErrorAction Ignore | Select-Object -First 1
if ($iscc) { & $iscc /Q "/DVersion=$v" installer.iss; if ($LASTEXITCODE) { throw 'Installer build failed' } } else { 'Inno Setup not found, installer skipped' }
New-Item -ItemType Directory "$dir\Data" | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($dir, "$out\HandBrake-Modern-$v-portable.zip", 'Optimal', $true)
