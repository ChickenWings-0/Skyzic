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
; Setup and uninstall wait for Skyzic to be closed.
AppMutex=Skyzic.Running
OutputBaseFilename=SkyzicSetup-{#Version}-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

; Files a new version no longer has shouldn't stay behind.
[InstallDelete]
Type: filesandordirs; Name: "{app}\web"

[Icons]
Name: "{autoprograms}\Skyzic"; Filename: "{app}\Skyzic.exe"

[Run]
Filename: "{app}\Skyzic.exe"; Description: "Start Skyzic"; Flags: nowait postinstall skipifsilent

; Settings, lyrics and timing are kept in case Skyzic is installed again. The browser's files are only a cache.
[UninstallDelete]
Type: filesandordirs; Name: "{localappdata}\Skyzic\WebView2"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Skyzic"; Flags: uninsdeletevalue dontcreatekey
