; Builds target\installer\SunPlayerSetup.exe. Run scripts\build-installer.ps1.
; Installs for the current user, so Windows asks for no administrator password.

#define MpvDll GetEnv("LOCALAPPDATA") + "\player-dev\mpv\libmpv-2.dll"

[Setup]
AppId={{7E1B7C52-3B0A-4C1E-9D55-5C0B7B0F5A11}
AppName=Sun Player
AppVersion=1.0.0
AppPublisher=Sun Player
VersionInfoVersion=1.0.0.0
VersionInfoDescription=Sun Player Setup
VersionInfoProductName=Sun Player
DefaultDirName={autopf}\Sun Player
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\target\installer
OutputBaseFilename=SunPlayerSetup
SetupIconFile=..\crates\app\res\icon.ico
UninstallDisplayIcon={app}\Sun Player.exe
Compression=lzma2/ultra64
LZMANumFastBytes=273
SolidCompression=yes
WizardStyle=modern
DisableWelcomePage=no
WizardImageFile=setup-side.png
WizardSmallImageFile=..\design\logo\sun-player.png
ChangesAssociations=yes

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\target\release\video-player.exe"; DestDir: "{app}"; DestName: "Sun Player.exe"; Flags: ignoreversion
Source: "{#MpvDll}"; DestDir: "{app}"; Flags: ignoreversion
Source: "THIRD-PARTY.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Sun Player"; Filename: "{app}\Sun Player.exe"
Name: "{autodesktop}\Sun Player"; Filename: "{app}\Sun Player.exe"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\SunPlayer.Media"; ValueType: string; ValueData: "Sun Player media"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SunPlayer.Media\DefaultIcon"; ValueType: string; ValueData: "{app}\Sun Player.exe,0"
Root: HKA; Subkey: "Software\Classes\SunPlayer.Media\shell\open\command"; ValueType: string; ValueData: """{app}\Sun Player.exe"" ""%1"""
Root: HKA; Subkey: "Software\Sun Player"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Sun Player\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Sun Player"
Root: HKA; Subkey: "Software\Sun Player\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Small, fast video and music player"
Root: HKA; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "Sun Player"; ValueData: "Software\Sun Player\Capabilities"; Flags: uninsdeletevalue
; .ts is only offered in "Open with", never as a default: it is also the TypeScript extension.
Root: HKA; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp4"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mkv"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".avi"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mov"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.wmv\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wmv"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.flv\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".flv"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webm"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.m4v\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4v"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.mpg\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mpg"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.mpeg\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mpeg"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.ts\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.m2ts\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m2ts"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.3gp\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".3gp"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.ogv\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ogv"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.mp3\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp3"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.flac\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".flac"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.wav\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wav"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.m4a\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4a"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.aac\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aac"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.ogg\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ogg"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.opus\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".opus"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.wma\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wma"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.alac\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".alac"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.aiff\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".aiff"; ValueData: "SunPlayer.Media"
Root: HKA; Subkey: "Software\Classes\.ape\OpenWithProgids"; ValueType: string; ValueName: "SunPlayer.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Sun Player\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ape"; ValueData: "SunPlayer.Media"

[Run]
Filename: "ms-settings:defaultapps?registeredAppUser=Sun%20Player"; Description: "Make Sun Player my default video player (opens Windows Settings)"; Flags: postinstall shellexec nowait skipifsilent
Filename: "{app}\Sun Player.exe"; Description: "{cm:LaunchProgram,Sun Player}"; Flags: postinstall nowait skipifsilent unchecked
