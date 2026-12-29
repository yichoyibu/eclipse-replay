#define SourceRoot "..\..\package"
#ifdef QA
#define Target "{localappdata}\EclipseInstallerQA2"
#define Desktop "{localappdata}\EclipseInstallerQA2\TestDesktop"
#define Startup "{localappdata}\EclipseInstallerQA2\TestStartup"
#define Programs "{localappdata}\EclipseInstallerQA2\TestPrograms"
#else
#define Target "{localappdata}\EclipseCore"
#define Desktop "{userdesktop}"
#define Startup "{userstartup}"
#define Programs "{userprograms}"
#endif
[Setup]
#ifdef QA
AppId=Eclipse.Capture.IsolatedQA2
OutputDir=..\..\package
OutputBaseFilename=Eclipse-Test
Compression=zip/1
#else
AppId=Eclipse.Capture.Desktop.2
OutputDir=..\..\package
OutputBaseFilename=Eclipse-Setup-2.2.6-x64
Compression=lzma2/fast
#endif
AppName=Eclipse
AppVersion=2.2.6
AppPublisher=Eclipse
VersionInfoVersion=2.2.6.1
VersionInfoProductName=Eclipse
DefaultDirName={#Target}
DisableDirPage=yes
UsePreviousAppDir=yes
UsePreviousTasks=no
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
WizardStyle=modern
SetupIconFile={#SourceRoot}\app\bin\64bit\Eclipse.ico
UninstallDisplayIcon={app}\bin\64bit\Eclipse.exe
UninstallDisplayName=Eclipse+ 2.2
UninstallFilesDir={app}\Uninstall
CloseApplications=no
RestartApplications=no
SetupMutex=EclipseCaptureSetup21
SolidCompression=yes
AllowCancelDuringInstall=no
DisableWelcomePage=no
DisableReadyPage=no
ShowLanguageDialog=no
LanguageDetectionMethod=none
[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
[Messages]
WelcomeLabel1=Eclipse 2.2.6
WelcomeLabel2=Установка или обновление для текущего пользователя Windows.%n%nЗапись, галерея, Blur и экспорт уже входят в комплект. После запуска Eclipse хранит в памяти последние секунды экрана и общего звука. При первой установке микрофон выключен.%n%nПри обновлении сохранятся клипы и личные настройки. Закройте запись и сохраните нужный повтор до начала установки.
FinishedLabel=Eclipse готов к работе.%n%nAlt + Z    Панель управления%nAlt + F10    Сохранить повтор%nAlt + F9    Начать или остановить запись
[Tasks]
Name: "desktopicon"; Description: "Создать ярлык на рабочем столе"
Name: "autorun"; Description: "Запускать Eclipse при входе в Windows"; Flags: unchecked; Check: not HasAutoRun
Name: "keepautorun"; Description: "Запускать Eclipse при входе в Windows"; Check: HasAutoRun
[Dirs]
Name: "{app}\config"
[Files]
Source: "{#SourceRoot}\EclipseMaintenance.exe"; Flags: dontcopy
Source: "{#SourceRoot}\EclipseMaintenance.exe"; DestDir: "{app}\Uninstall"; Flags: ignoreversion
Source: "{#SourceRoot}\app\*"; DestDir: "{app}"; Flags: recursesubdirs createallsubdirs ignoreversion
Source: "{tmp}\settings.new"; DestDir: "{app}"; DestName: "settings.json"; Flags: external onlyifdoesntexist uninsneveruninstall skipifsourcedoesntexist
[Icons]
Name: "{app}\Eclipse 2"; Filename: "{app}\bin\64bit\Eclipse.exe"; WorkingDir: "{app}\bin\64bit"; IconFilename: "{app}\bin\64bit\Eclipse.ico"; Flags: uninsneveruninstall
Name: "{#Programs}\Eclipse"; Filename: "{app}\bin\64bit\Eclipse.exe"; WorkingDir: "{app}\bin\64bit"; IconFilename: "{app}\bin\64bit\Eclipse.ico"; Flags: uninsneveruninstall
Name: "{#Desktop}\Eclipse 2"; Filename: "{app}\bin\64bit\Eclipse.exe"; WorkingDir: "{app}\bin\64bit"; IconFilename: "{app}\bin\64bit\Eclipse.ico"; Flags: uninsneveruninstall; Tasks: desktopicon
[InstallDelete]
Type: files; Name: "{app}\bin\64bit\EclipseCursor64.dll"
Type: files; Name: "{app}\bin\64bit\EclipseCursorNext64.dll"
Type: files; Name: "{app}\bin\64bit\EclipseOverlay64.dll"
Type: files; Name: "{app}\bin\64bit\EclipseOverlayNext64.dll"
Type: files; Name: "{app}\Gallery\lunar.flag"
[Run]
Filename: "{app}\bin\64bit\Eclipse.exe"; WorkingDir: "{app}\bin\64bit"; Description: "Запустить Eclipse"; Flags: nowait postinstall skipifsilent
[Code]
function IsOurs(Path: String): Boolean;
var W, L: Variant;
begin
 Result:=False;
 if not FileExists(Path) then exit;
 try
 W:=CreateOleObject('WScript.Shell');
 L:=W.CreateShortcut(Path);
 Result:=CompareText(L.TargetPath,ExpandConstant('{app}\bin\64bit\Eclipse.exe'))=0;
 except
 Result:=False;
 end;
end;
function HasAutoRun(): Boolean;
begin
 Result:=IsOurs(ExpandConstant('{#Startup}\Eclipse 2.lnk'));
end;
function CheckDest():Boolean;
var Dir, OldDir: String;
begin
 Dir:=RemoveBackslashUnlessRoot(ExpandConstant('{app}'));
 Result:=CompareText(Dir,ExpandConstant('{#Target}'))=0;
#ifndef QA
 if RegQueryStringValue(HKCU,'Software\Microsoft\Windows\CurrentVersion\Uninstall\Eclipse.Capture.Desktop.2_is1','InstallLocation',OldDir) then begin
   OldDir:=RemoveBackslashUnlessRoot(OldDir);
   if FileExists(AddBackslash(OldDir)+'bin\64bit\Eclipse.exe') and (CompareText(OldDir,Dir)<>0) then begin Result:=False;exit;end;
 end;
 if not Result then
  Result:=(Pos('EclipseCore-S-1-',ExtractFileName(Dir))=1) and not FileExists(ExpandConstant('{#Target}\bin\64bit\Eclipse.exe'));
#endif
end;
function ClipFolder():String;
var Base:String;
begin
#ifndef QA
 Base:=ExpandConstant('{param:EclipseClips|}');
 if Base<>'' then begin Result:=Base;exit;end;
#endif
 Base:='';
 if not RegQueryStringValue(HKCU,'Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders','My Video',Base) or (Base='') or (Pos('%',Base)>0) then
   Base:=ExpandConstant('{%USERPROFILE}\Videos');
 Result:=AddBackslash(Base)+'Eclipse';
end;
function Maintain(Command,ProgramPath: String):String;
var Code:Integer; P:String; Msg:AnsiString;
begin
 Result:='';
 P:='"'+ExpandConstant('{app}')+'" "'+RemoveBackslashUnlessRoot(ExpandConstant('{tmp}'))+'"';
 if Command='prepare' then P:=P+' "'+ExpandConstant('{#Startup}')+'" "'+ClipFolder()+'"';
 if (Command='prepare') and (ExpandConstant('{param:EclipseCheck|0}')='1') then begin
   Log('Eclipse path check OK '+P);
   Result:='Проверка путей завершена. Установка пропущена.';
   exit;
 end;
 if not Exec(ProgramPath,Command+' '+P,'',SW_HIDE,ewWaitUntilTerminated,Code) or (Code<>0) then begin
 Result:='Закройте Eclipse и повторите попытку.';
 if LoadStringFromFile(ExpandConstant('{tmp}\prepare-error.txt'),Msg) then Result:=UTF8Decode(Msg);
 end;
end;
function PrepareToInstall(var NeedsRestart:Boolean):String;
var P:String;
begin
 Result:='';
 if not CheckDest() then begin Result:='Недопустимый путь установки.';exit;end;
 P:=ExpandConstant('{#Startup}\Eclipse 2.lnk');
 if (WizardIsTaskSelected('autorun') or WizardIsTaskSelected('keepautorun')) and FileExists(P) and not IsOurs(P) then begin Result:='Ярлык автозапуска занят другой программой.';exit;end;
 P:=ExpandConstant('{#Desktop}\Eclipse 2.lnk');
 if WizardIsTaskSelected('desktopicon') and FileExists(P) and not IsOurs(P) then begin Result:='Ярлык рабочего стола занят другой программой.';exit;end;
 P:=ExpandConstant('{#Programs}\Eclipse.lnk');
 if FileExists(P) and not IsOurs(P) then begin Result:='Ярлык в меню «Пуск» занят другой программой.';exit;end;
 ExtractTemporaryFile('EclipseMaintenance.exe');
 Result:=Maintain('prepare',ExpandConstant('{tmp}\EclipseMaintenance.exe'));
end;
procedure CurStepChanged(Step:TSetupStep);
var P:String; Raw:AnsiString; S:String;
begin
 if Step<>ssPostInstall then exit;
 if FileExists(ExpandConstant('{tmp}\cpu.flag')) then begin
 P:=ExpandConstant('{app}\Gallery\eclipse-blur.cfg');
 if LoadStringFromFile(P,Raw) then begin
 S:=Raw;
 StringChangeEx(S,'gpu encoding: true','gpu encoding: false',True);
 StringChangeEx(S,'gpu interpolation: true','gpu interpolation: false',True);
 SaveStringToFile(P,AnsiString(S),False);
 end;
 end;
 P:=ExpandConstant('{#Startup}\Eclipse 2.lnk');
 if (WizardIsTaskSelected('autorun') or WizardIsTaskSelected('keepautorun')) then begin
 ForceDirectories(ExtractFileDir(P));
 if not FileCopy(ExpandConstant('{app}\Eclipse 2.lnk'),P,False) then MsgBox('Не удалось создать ярлык автозапуска.',mbError,MB_OK);
 end else if IsOurs(P) then DeleteFile(P);
 P:=ExpandConstant('{#Desktop}\Eclipse 2.lnk');
 if not WizardIsTaskSelected('desktopicon') and IsOurs(P) then DeleteFile(P);
end;
function InitializeUninstall():Boolean;
var Msg:String;
begin
 Msg:=Maintain('stop',ExpandConstant('{app}\Uninstall\EclipseMaintenance.exe'));
 Result:=Msg='';
 if not Result then MsgBox(Msg,mbError,MB_OK);
end;
procedure CurUninstallStepChanged(Step:TUninstallStep);
var P:String;
begin
 if Step=usUninstall then begin
 P:=ExpandConstant('{#Programs}\Eclipse.lnk');
 if IsOurs(P) then DeleteFile(P);
 P:=ExpandConstant('{#Desktop}\Eclipse 2.lnk');
 if IsOurs(P) then DeleteFile(P);
 P:=ExpandConstant('{app}\Eclipse 2.lnk');
 if IsOurs(P) then DeleteFile(P);
 P:=ExpandConstant('{#Startup}\Eclipse 2.lnk');
 if IsOurs(P) then DeleteFile(P);
 end;
end;
















