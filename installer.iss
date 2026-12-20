; Run by release.ps1. Installs for the current user only, so it needs no administrator password.
[Setup]
AppId={{6E0B5E0C-7C0B-4B0E-9B62-3D1F6C0A51D7}
AppName=HandBrake Modern
AppVersion={#Version}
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
OutputDir=bin\dist
OutputBaseFilename=HandBrake-Modern-{#Version}-setup

[Languages]
Name: en; MessagesFile: compiler:Default.isl
Name: cs; MessagesFile: compiler:Languages\Czech.isl

[Tasks]
Name: desktop; Description: {cm:CreateDesktopIcon}; Flags: unchecked

[Files]
Source: "bin\dist\HandBrake Modern\*"; DestDir: {app}; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\HandBrake Modern"; Filename: "{app}\HandBrake Modern.exe"
Name: "{autodesktop}\HandBrake Modern"; Filename: "{app}\HandBrake Modern.exe"; Tasks: desktop

[Run]
Filename: "{app}\HandBrake Modern.exe"; Description: {cm:LaunchProgram,HandBrake Modern}; Flags: nowait postinstall skipifsilent
