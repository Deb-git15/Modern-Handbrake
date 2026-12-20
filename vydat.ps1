# Sestavi instalator (Inno Setup 6) a portable ZIP do slozky bin\vydani; vyzaduje .NET 10 Desktop Runtime (verzi s pribalenym .NET blokuje bez podpisu Smart App Control)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$dotnet = if (Test-Path "$HOME\.dotnet\dotnet.exe") { "$HOME\.dotnet\dotnet.exe" } else { 'dotnet' }
$v = ([xml](Get-Content HandBrakeModern.csproj -Encoding UTF8)).Project.PropertyGroup.Version -replace '\.0$'
$out = "$PSScriptRoot\bin\vydani"; $dir = "$out\HandBrake Modern"
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
& $dotnet publish -c Release "-p:PublishDir=$dir\"
if ($LASTEXITCODE) { throw 'Sestaveni selhalo' }
$iscc = Get-Item "$env:LOCALAPPDATA\Programs\Inno Setup *\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup *\ISCC.exe", "$env:ProgramFiles\Inno Setup *\ISCC.exe" -ErrorAction Ignore | Select-Object -First 1
if ($iscc) { & $iscc /Q "/DVerze=$v" instalator.iss; if ($LASTEXITCODE) { throw 'Instalator se nesestavil' } } else { 'Inno Setup chybi, instalator se preskocil' }
New-Item -ItemType Directory "$dir\Data" | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($dir, "$out\HandBrake-Modern-$v-portable.zip", 'Optimal', $true)
