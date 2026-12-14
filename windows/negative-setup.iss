[Setup]
AppId={{8F4E2D1A-9B73-4C5E-A210-7E3F19C8B401}
AppName=NEGATIVE
AppVersion=1.0.0-beta
AppVerName=NEGATIVE 1.0.0 Beta
AppPublisher=NEGATIVE
DefaultDirName={localappdata}\Programs\NEGATIVE
DefaultGroupName=NEGATIVE
PrivilegesRequired=lowest
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=C:\Users\Ali\Downloads
OutputBaseFilename=NEGATIVE-1.0.0-beta-Setup
SetupIconFile=negative.ico
UninstallDisplayIcon={app}\NEGATIVE.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "target\x86_64-pc-windows-msvc\release\negative.exe"; DestDir: "{app}"; DestName: "NEGATIVE.exe"; Flags: ignoreversion

[Icons]
Name: "{group}\NEGATIVE"; Filename: "{app}\NEGATIVE.exe"
Name: "{autodesktop}\NEGATIVE"; Filename: "{app}\NEGATIVE.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\NEGATIVE.exe"; Description: "{cm:LaunchProgram,NEGATIVE}"; Flags: nowait postinstall skipifsilent
