[Setup]
AppId={{8F4E2D1A-9B73-4C5E-A210-7E3F19C8B401}
AppName=NEGATIVE
AppVersion=1.1.0
AppVerName=NEGATIVE v1.1.0 (100% Pure Rust)
AppPublisher=NEGATIVE
DefaultDirName={localappdata}\Programs\NEGATIVE
DefaultGroupName=NEGATIVE
PrivilegesRequired=lowest
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=C:\Users\Ali\Downloads
OutputBaseFilename=NEGATIVE-v1.1.0-PureRust-Setup
SetupIconFile=negative.ico
UninstallDisplayIcon={app}\NEGATIVE.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=force
CloseApplicationsFilter=NEGATIVE.exe
RestartApplications=no
UsePreviousAppDir=yes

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

[Code]
const
  APP_UNINST_KEY = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{8F4E2D1A-9B73-4C5E-A210-7E3F19C8B401}_is1';

function GetUninstallString(): String;
var
  UninstStr: String;
begin
  Result := '';
  if RegQueryStringValue(HKCU, APP_UNINST_KEY, 'UninstallString', UninstStr) then
    Result := UninstStr
  else if RegQueryStringValue(HKLM, APP_UNINST_KEY, 'UninstallString', UninstStr) then
    Result := UninstStr;
end;

procedure CloseRunningNegative();
var
  ResultCode: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM NEGATIVE.exe /T', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Sleep(400);
end;

procedure MigrateLegacyProfileData();
var
  OldProfile, NewProfile: String;
  ResultCode: Integer;
begin
  OldProfile := ExpandConstant('{localappdata}\NEGATIVE\WebView2');
  NewProfile := ExpandConstant('{localappdata}\NEGATIVE Temiz\WebView2');
  if DirExists(OldProfile) and (not DirExists(NewProfile)) then
  begin
    ForceDirectories(ExpandConstant('{localappdata}\NEGATIVE Temiz'));
    Exec(
      ExpandConstant('{sys}\robocopy.exe'),
      '"' + OldProfile + '" "' + NewProfile + '" /E /COPY:DAT /R:2 /W:1 /NFL /NDL /NJH /NJS',
      '',
      SW_HIDE,
      ewWaitUntilTerminated,
      ResultCode
    );
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  UninstStr, LegacyExe: String;
  ResultCode: Integer;
begin
  Result := '';

  { 1. Calisan eski NEGATIVE pencerelerini guvenle kapat }
  CloseRunningNegative();

  { 2. Eski profil verileri varsa yeni profile eksiksiz aktar (hicbir kullanici verisi silinmez) }
  MigrateLegacyProfileData();

  { 3. Onceki kurulu surum varsa eski program dosyalarini otomatik ve sessizce kaldir }
  UninstStr := GetUninstallString();
  if UninstStr <> '' then
  begin
    UninstStr := RemoveQuotes(UninstStr);
    if FileExists(UninstStr) then
    begin
      Exec(UninstStr, '/VERYSILENT /NORESTART /SUPPRESSMSGBOXES', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      Sleep(500);
    end;
  end;

  { 4. Eski standart disi konumlardaki eski NEGATIVE.exe kopyalarini temizle (kullanici verisine dokunma) }
  LegacyExe := ExpandConstant('{localappdata}\NEGATIVE\NEGATIVE.exe');
  if FileExists(LegacyExe) then
    DeleteFile(LegacyExe);
end;
