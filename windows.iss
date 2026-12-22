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
OutputBaseFilename=CIPHER-1-0.1.0-Windows-x64-Desktop-International-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\cipher1.exe
ChangesAssociations=yes
ShowLanguageDialog=yes
UsePreviousLanguage=no
DisableProgramGroupPage=yes
[Languages]
Name: "mn"; MessagesFile: "compiler:Default.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "zh"; MessagesFile: "compiler:Default.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
[LangOptions]
mn.LanguageName=Монгол
mn.LanguageID=$0450
zh.LanguageName=简体中文
zh.LanguageID=$0804
[Messages]
mn.SetupWindowTitle=%1 суулгах
zh.SetupWindowTitle=安装 %1
mn.SelectLanguageTitle=Хэл сонгох
zh.SelectLanguageTitle=选择语言
mn.SelectLanguageLabel=Суулгагч болон програмын хэлийг сонгоно уу.
zh.SelectLanguageLabel=请选择安装和应用语言。
mn.ButtonOK=Сонгох
zh.ButtonOK=确定
mn.ButtonCancel=Цуцлах
zh.ButtonCancel=取消
mn.ButtonBack=Буцах
zh.ButtonBack=上一步
mn.ButtonNext=Үргэлжлэх
zh.ButtonNext=下一步
mn.ButtonInstall=Суулгах
zh.ButtonInstall=安装
mn.ButtonFinish=Дуусгах
zh.ButtonFinish=完成
mn.ButtonWizardBrowse=Сонгох…
zh.ButtonWizardBrowse=浏览…
mn.WizardSelectDir=Суулгах хавтас
zh.WizardSelectDir=选择安装位置
mn.SelectDirDesc=[name] програмыг хаана суулгах вэ?
zh.SelectDirDesc=将 [name] 安装在哪里？
mn.SelectDirLabel3=[name] програмыг дараах хавтсанд суулгана.
zh.SelectDirLabel3=将把 [name] 安装到以下文件夹。
mn.SelectDirBrowseLabel=Өөр хавтас сонгох бол Сонгох товчийг дарна уу.
zh.SelectDirBrowseLabel=如需更改路径，请点击浏览。
mn.DiskSpaceMBLabel=Дор хаяж [mb] МБ сул зай шаардлагатай.
zh.DiskSpaceMBLabel=至少需要 [mb] MB 可用空间。
mn.WizardReady=Суулгахад бэлэн
zh.WizardReady=准备安装
mn.ReadyLabel1=[name] програмыг суулгахад бэлэн боллоо.
zh.ReadyLabel1=已准备好安装 [name]。
mn.ReadyLabel2a=Суулгах товчийг дарна уу. Тохиргоогоо өөрчлөх бол буцна уу.
zh.ReadyLabel2a=点击安装继续，或返回更改设置。
mn.ReadyLabel2b=Үргэлжлүүлэхийн тулд Суулгах товчийг дарна уу.
zh.ReadyLabel2b=点击安装继续。
mn.ReadyMemoDir=Суулгах хавтас
zh.ReadyMemoDir=安装路径
mn.ReadyMemoGroup=Эхлэх цэс
zh.ReadyMemoGroup=开始菜单
mn.WizardPreparing=Суулгахад бэлдэж байна
zh.WizardPreparing=准备中
mn.WizardInstalling=Суулгаж байна
zh.WizardInstalling=正在安装
mn.InstallingLabel=[name] програмыг суулгаж дуустал хүлээнэ үү.
zh.InstallingLabel=请等待 [name] 安装完成。
mn.FinishedHeadingLabel=[name] суулгаж дууслаа
zh.FinishedHeadingLabel=[name] 安装完成
mn.FinishedLabel=[name] програмыг дэлгэц дээрх дүрсээр нээнэ үү.
zh.FinishedLabel=可通过桌面快捷方式打开 [name]。
mn.ClickFinish=Дуусгах товчийг дарж цонхыг хаана уу.
zh.ClickFinish=点击完成退出安装程序。
mn.StatusExtractFiles=Файлуудыг задалж байна…
zh.StatusExtractFiles=正在解压文件…
mn.StatusCreateIcons=Дүрс үүсгэж байна…
zh.StatusCreateIcons=正在创建快捷方式…
[CustomMessages]
mn.Pack=Шахах
mn.Unpack=Задлах
mn.LangIndex=0
en.Pack=Compress
en.Unpack=Extract
en.LangIndex=1
ru.Pack=Сжать
ru.Unpack=Распаковать
ru.LangIndex=2
zh.Pack=压缩
zh.Unpack=解压
zh.LangIndex=3
ja.Pack=圧縮
ja.Unpack=展開
ja.LangIndex=4
ko.Pack=압축
ko.Unpack=압축 해제
ko.LangIndex=5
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
Root: HKCU; Subkey: "Software\Cipher1Desktop"; ValueType: string; ValueName: "Language"; ValueData: "{cm:LangIndex}"; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKCU; Subkey: "Software\Classes\*\shell\Cipher1Compress"; ValueType: string; ValueData: "CIPHER-1 - {cm:Pack}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\*\shell\Cipher1Compress\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --compress ""%1"""
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.zst\shell\Cipher1Extract"; ValueType: string; ValueData: "CIPHER-1 - {cm:Unpack}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.zst\shell\Cipher1Extract\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --extract ""%1"""
Root: HKCU; Subkey: "Software\Classes\Cipher1.Zstd"; ValueType: string; ValueData: "CIPHER-1 Zstandard"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Cipher1.Zstd\shell\open\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --extract ""%1"""
Root: HKCU; Subkey: "Software\Classes\.zst\OpenWithProgids"; ValueType: string; ValueName: "Cipher1.Zstd"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\Directory\shell\Cipher1Folder"; ValueType: string; ValueData: "CIPHER-1 - ZIP {cm:Pack}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Directory\shell\Cipher1Folder\command"; ValueType: string; ValueData: """{app}\CipherDesktop.exe"" --compress ""%1"""
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.zip\shell\Cipher1Unzip"; ValueType: string; ValueData: "CIPHER-1 - ZIP {cm:Unpack}"; Flags: uninsdeletekey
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
