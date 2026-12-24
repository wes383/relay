; Inno Setup 6 script for Relay Desktop.
; Invoked by .github/workflows/release.yml (or manually via ISCC.exe).
; Version comes from RELAY_APP_VERSION so shell quoting cannot corrupt it.

#define AppVersion GetEnv('RELAY_APP_VERSION')
#if AppVersion == ""
  #define AppVersion "0.1.0"
#endif

#define MyAppName "Relay"
#define MyAppExeName "relay-desktop.exe"
#define MyAppPublisher "wes383"
#define MyAppURL "https://github.com/wes383/relay"

[Setup]
; Keep AppId stable across releases so upgrades replace the previous install cleanly.
AppId={{E52B2E8D-B222-4D49-B0EF-6DFE3F42E41E}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppVerName={#MyAppName} {#AppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
; Per-user install into LocalAppData so standard users never get a UAC prompt.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=commandline
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
LicenseFile=..\..\LICENSE
; Paths here are relative to this script's directory (.github/installer).
OutputDir=..\..\target\installer
OutputBaseFilename=Relay-Setup-{#AppVersion}
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
VersionInfoVersion={#AppVersion}
VersionInfoProductName={#MyAppName}
VersionInfoDescription={#MyAppName} Setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
MinVersion=10.0
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
; User data in %APPDATA%\Relay\state.json is intentionally neither installed nor removed on uninstall.

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
