[Setup]
AppId=CIPHER1.CLI.Preview.x64
AppName=CIPHER-1 Desktop
AppVersion=0.1.0
AppPublisher=ssboroo
AppSupportURL=https://github.com/ssboroo/cipher1
DefaultDirName={localappdata}\Programs\CIPHER-1
DefaultGroupName=CIPHER-1
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=dist
OutputBaseFilename=CIPHER-1-0.1.0-Windows-x64-Desktop-Plus-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\cipher1.exe
ChangesAssociations=yes
[Files]
Source: "target\release\examples\best.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "CipherDesktop.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "target\release\cipher1.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE*"; DestDir: "{app}"
Source: "docs\CLI.md"; DestDir: "{app}"; DestName: "CLI.txt"
Source: "THIRD-PARTY.txt"; DestDir: "{app}"
Source: "Cargo.lock"; DestDir: "{app}"
[Icons]
Name: "{group}\CIPHER-1 Desktop"; Filename: "{app}\CipherDesktop.exe"
Name: "{userdesktop}\CIPHER-1"; Filename: "{app}\CipherDesktop.exe"
Name: "{group}\CIPHER-1 Terminal"; Filename: "{cmd}"; Parameters: "/D /K set ""PATH={app};%PATH%"" && cipher1 --version"; WorkingDir: "{userdocs}"
Name: "{group}\CIPHER-1 Guide"; Filename: "{app}\CLI.txt"

[Registry]
Root: HKCU; Subkey: "Software\Classes\*\shell\Cipher1Compress"; ValueType: string; ValueData: "CIPHER-1 - Шахах"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\*\shell\Cipher1Compress\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --compress ""%1"""
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.zst\shell\Cipher1Extract"; ValueType: string; ValueData: "CIPHER-1 - Задлах"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.zst\shell\Cipher1Extract\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --extract ""%1"""
Root: HKCU; Subkey: "Software\Classes\Cipher1.Zstd"; ValueType: string; ValueData: "CIPHER-1 Zstandard"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Cipher1.Zstd\shell\open\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --extract ""%1"""
Root: HKCU; Subkey: "Software\Classes\.zst\OpenWithProgids"; ValueType: string; ValueName: "Cipher1.Zstd"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\Directory\shell\Cipher1Folder"; ValueType: string; ValueData: "CIPHER-1 - ZIP шахах"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Directory\shell\Cipher1Folder\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --compress ""%1"""
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.zip\shell\Cipher1Unzip"; ValueType: string; ValueData: "CIPHER-1 - ZIP задлах"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.zip\shell\Cipher1Unzip\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --extract ""%1"""
[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var Current: String;
begin
  if CurStep = ssPostInstall then
    if not RegQueryStringValue(HKCR, '.zst', '', Current) then
      RegWriteStringValue(HKCU, 'Software\Classes\.zst', '', 'Cipher1.Zstd');
end;
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var Current: String;
begin
  if CurUninstallStep = usUninstall then
    if RegQueryStringValue(HKCU, 'Software\Classes\.zst', '', Current) then
      if Current = 'Cipher1.Zstd' then RegDeleteValue(HKCU, 'Software\Classes\.zst', '');
end;
