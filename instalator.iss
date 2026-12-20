; Spousti ho vydat.ps1. Instaluje jen pro aktualniho uzivatele, proto nechce heslo spravce.
[Setup]
AppId={{6E0B5E0C-7C0B-4B0E-9B62-3D1F6C0A51D7}
AppName=HandBrake Modern
AppVersion={#Verze}
AppPublisher=HandBrake Modern
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\HandBrake Modern
DisableProgramGroupPage=yes
LicenseFile=COPYING
SetupIconFile=app.ico
UninstallDisplayIcon={app}\HandBrake Modern.exe
ArchitecturesAllowed=x64compatible
MinVersion=10.0
WizardStyle=modern
ShowLanguageDialog=auto
OutputDir=bin\vydani
OutputBaseFilename=HandBrake-Modern-{#Verze}-instalace

[Languages]
Name: en; MessagesFile: compiler:Default.isl
Name: cs; MessagesFile: compiler:Languages\Czech.isl

[Tasks]
Name: plocha; Description: {cm:CreateDesktopIcon}; Flags: unchecked

[Files]
Source: "bin\vydani\HandBrake Modern\*"; DestDir: {app}; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\HandBrake Modern"; Filename: "{app}\HandBrake Modern.exe"
Name: "{autodesktop}\HandBrake Modern"; Filename: "{app}\HandBrake Modern.exe"; Tasks: plocha

[Run]
Filename: "{app}\HandBrake Modern.exe"; Description: {cm:LaunchProgram,HandBrake Modern}; Flags: nowait postinstall skipifsilent
