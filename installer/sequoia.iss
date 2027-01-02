#define MyAppName "Sequoia"
#define MyAppVersion "0.4.0"
#define MyAppPublisher "Anurag Sharma"
#define MyAppURL "https://github.com/AnuragSharma944/Sequoia"
#define MyAppExeName "Sequoia.exe"

[Setup]
AppId={{8D6E4A2F-5C71-4B39-9E20-5E901A4B7C20}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={localappdata}\Programs\Sequoia
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\releases
OutputBaseFilename=Sequoia-Setup-v{#MyAppVersion}
SetupIconFile=..\assets\sequoia.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\Sequoia\Sequoia.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\Sequoia\sequoia.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\Sequoia\SequoiaDark-Extension\*"; DestDir: "{app}\SequoiaDark-Extension"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\Sequoia\VolumeBooster-Extension\*"; DestDir: "{app}\VolumeBooster-Extension"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\sequoia.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\sequoia.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
