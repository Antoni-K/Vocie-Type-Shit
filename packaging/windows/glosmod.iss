; Instalator Glosmoda dla Windowsa (Inno Setup 6).
; Budowanie: iscc /DAppVersion=0.1.0 packaging\windows\glosmod.iss
; Wynik:     dist\Glosmod-<wersja>-setup.exe

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#define AppName "Glosmod"
#define AppExe "glosmod.exe"
#define AppUrl "https://github.com/Antoni-K/Vocie-Type-Shit"
#define Root "..\.."

[Setup]
; AppId nie może się zmieniać między wersjami – po nim Windows rozpoznaje aktualizację.
AppId={{C8A579E4-0F4D-4128-B5D3-8B8F6B5B720B}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Antoni-K
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; Instalacja bez uprawnień administratora (można wybrać „dla wszystkich” w kreatorze).
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#Root}\dist
OutputBaseFilename=Glosmod-{#AppVersion}-setup
SetupIconFile={#Root}\assets\glosmod.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes

[Languages]
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
polish.OpenVBCable=Otwórz stronę VB-Audio Virtual Cable (wymagany wirtualny mikrofon)
english.OpenVBCable=Open the VB-Audio Virtual Cable page (required virtual microphone)

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Root}\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "https://vb-audio.com/Cable/"; Description: "{cm:OpenVBCable}"; Flags: postinstall shellexec skipifsilent unchecked; Check: not VBCableInstalled
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[Code]
// Czy sterownik VB-Cable jest już zainstalowany (po plikach sterownika).
function VBCableInstalled: Boolean;
begin
  Result := FileExists(ExpandConstant('{sys}\drivers\vbaudio_cable64_win10.sys'))
         or FileExists(ExpandConstant('{sys}\drivers\vbaudio_cable64_win7.sys'));
end;
