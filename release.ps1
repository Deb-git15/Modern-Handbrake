# Builds the installer (Inno Setup 6) and the portable ZIP into bin\dist; needs the .NET 10 Desktop Runtime (without a signature, Smart App Control blocks a version with .NET bundled)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$dotnet = if (Test-Path "$HOME\.dotnet\dotnet.exe") { "$HOME\.dotnet\dotnet.exe" } else { 'dotnet' }
$v = ([xml](Get-Content HandBrakeModern.csproj -Encoding UTF8)).Project.PropertyGroup.Version -replace '\.0$'
$out = "$PSScriptRoot\bin\dist"; $dir = "$out\HandBrake Modern"
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
& $dotnet publish -c Release "-p:PublishDir=$dir\"
if ($LASTEXITCODE) { throw 'Build failed' }
$iscc = Get-Item "$env:LOCALAPPDATA\Programs\Inno Setup *\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup *\ISCC.exe", "$env:ProgramFiles\Inno Setup *\ISCC.exe" -ErrorAction Ignore | Select-Object -First 1
if ($iscc) { & $iscc /Q "/DVersion=$v" installer.iss; if ($LASTEXITCODE) { throw 'Installer build failed' } } else { 'Inno Setup not found, installer skipped' }
New-Item -ItemType Directory "$dir\Data" | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($dir, "$out\HandBrake-Modern-$v-portable.zip", 'Optimal', $true)
