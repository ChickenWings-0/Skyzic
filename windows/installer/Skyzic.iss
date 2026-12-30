; Makes SkyzicSetup.exe. Run it through windows/build.ps1, which passes Version and Source.
[Setup]
AppId={{6E0B7C1C-6E0F-4B57-9D3C-5A8F2C1B7D42}
AppName=Skyzic
AppVersion={#Version}
AppPublisher=ChickenWings-0
AppPublisherURL=https://github.com/ChickenWings-0/Skyzic
DefaultDirName={localappdata}\Programs\Skyzic
DisableProgramGroupPage=yes
DisableDirPage=yes
; Only for the person installing it, so Windows never asks for an administrator.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
LicenseFile={#Source}\LICENSE
SetupIconFile=..\Skyzic\app.ico
UninstallDisplayIcon={app}\Skyzic.exe
UninstallDisplayName=Skyzic
; Setup and uninstall wait for Skyzic and its terminal show to be closed.
AppMutex=Skyzic.Running,Skyzic.Terminal
OutputBaseFilename=SkyzicSetup-{#Version}-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

; When Skyzic updates itself, it starts this and then closes. It's opened again at the end, even if something went wrong.
[Code]
var
  Aside, Done: Boolean;

function Updating: Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

function InitializeSetup: Boolean;
var
  I: Integer;
begin
  if Updating then
    for I := 1 to 100 do
      if CheckForMutexes('{#SetupSetting("AppMutex")}') then
        Sleep(200);
  Result := True;
end;

function Before: String;
begin
  Result := ExpandConstant('{app}') + '.old';
end;

// The version that's there now is set aside whole, and comes back if this one can't be installed.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  I: Integer;
begin
  Result := '';
  if not FileExists(ExpandConstant('{app}\Skyzic.exe')) then
    exit;
  DelTree(Before, True, True, True);
  for I := 1 to 40 do begin
    Aside := RenameFile(ExpandConstant('{app}'), Before);
    if Aside then
      exit;
    Sleep(250);
  end;
  Result := 'Skyzic is still in use. Close it, then try again.';
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    Done := True;
end;

procedure DeinitializeSetup;
var
  App, Words: String;
  Code: Integer;
begin
  App := ExpandConstant('{param:DIR|{localappdata}\Programs\Skyzic}') + '\Skyzic.exe';
  if Done then
    Words := '--updated';
  if Aside then
    if Done then
      DelTree(Before, True, True, True)
    else begin
      DelTree(ExpandConstant('{app}'), True, True, True);
      RenameFile(Before, ExpandConstant('{app}'));
    end;
  if Updating and FileExists(App) then
    Exec(App, Words, '', SW_SHOWNORMAL, ewNoWait, Code);
end;

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\Skyzic"; Filename: "{app}\Skyzic.exe"

[Run]
Filename: "{app}\Skyzic.exe"; Description: "Start Skyzic"; Flags: nowait postinstall skipifsilent

; Settings, lyrics and timing are kept in case Skyzic is installed again. The browser's files are only a cache.
[UninstallDelete]
Type: filesandordirs; Name: "{localappdata}\Skyzic\WebView2"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Skyzic"; Flags: uninsdeletevalue dontcreatekey
