[Setup]
AppId=CIPHER1.CLI.Preview.x64
AppName=CIPHER-1 CLI
AppVersion=0.1.0
AppPublisher=ssboroo
AppSupportURL=https://github.com/ssboroo/cipher1
DefaultDirName={localappdata}\Programs\CIPHER-1
DefaultGroupName=CIPHER-1
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=dist
OutputBaseFilename=CIPHER-1-0.1.0-Windows-x64-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\cipher1.exe
[Files]
Source: "target\release\cipher1.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE*"; DestDir: "{app}"
Source: "docs\CLI.md"; DestDir: "{app}"; DestName: "CLI.txt"
Source: "THIRD-PARTY.txt"; DestDir: "{app}"
Source: "Cargo.lock"; DestDir: "{app}"
[Icons]
Name: "{group}\CIPHER-1 Terminal"; Filename: "{cmd}"; Parameters: "/D /K set ""PATH={app};%PATH%"" && cipher1 --version"; WorkingDir: "{userdocs}"
Name: "{group}\CIPHER-1 Guide"; Filename: "{app}\CLI.txt"
