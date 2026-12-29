; Üretmek için: packaging\windows.ps1
#define Run "Software\Microsoft\Windows\CurrentVersion\Run"

[Setup]
AppId={{6B0C2C0E-7C1D-4C57-9B0A-3D9E5B1F3114}
AppName=Kaisel
AppVersion={#Version}
AppPublisher=Kaisel
DefaultDirName={autopf}\Kaisel
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Kaisel-Setup-{#Version}
SetupIconFile=kaisel.ico
UninstallDisplayIcon={app}\kaisel.ico
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"

[CustomMessages]
en.AutoStart=Start Kaisel with the computer
tr.AutoStart=Bilgisayar açılınca Kaisel'i başlat
en.AutoStartGroup=Startup:
tr.AutoStartGroup=Açılış:

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"
Name: "autostart"; Description: "{cm:AutoStart}"; GroupDescription: "{cm:AutoStartGroup}"

[Registry]
; src/startup.rs aynı değeri okur ve yazar.
Root: HKCU; Subkey: "{#Run}"; ValueType: string; ValueName: "Kaisel"; ValueData: """{app}\kaisel.exe"" --minimized"; Tasks: autostart
Root: HKCU; Subkey: "{#Run}"; ValueType: none; ValueName: "Kaisel"; Flags: deletevalue; Tasks: not autostart
Root: HKCU; Subkey: "{#Run}"; ValueType: none; ValueName: "Kaisel"; Flags: uninsdeletevalue
; Uygulama ilk açılışta sihirbazın diliyle gelir; uygulamada değiştirilmişse dokunulmaz.
Root: HKCU; Subkey: "Software\Kaisel"; ValueType: string; ValueName: "Language"; ValueData: "{language}"; Flags: createvalueifdoesntexist uninsdeletekey

[Files]
Source: "..\target\release\kaisel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "kaisel.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Kaisel"; Filename: "{app}\kaisel.exe"; IconFilename: "{app}\kaisel.ico"
Name: "{autodesktop}\Kaisel"; Filename: "{app}\kaisel.exe"; IconFilename: "{app}\kaisel.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\kaisel.exe"; Description: "{cm:LaunchProgram,Kaisel}"; Flags: nowait postinstall skipifsilent

[Code]
{ Yeniden kurarken uygulamada kapatılmış seçenek işaretli gelmesin. }
procedure CurPageChanged(CurPageID: Integer);
begin
  if (CurPageID = wpSelectTasks) and not WizardSilent and FileExists(ExpandConstant('{app}\kaisel.exe'))
    and not RegValueExists(HKCU, '{#Run}', 'Kaisel') then
    WizardSelectTasks('!autostart');
end;
