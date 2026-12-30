param([switch]$Test,[string]$Payload,[string]$Output)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot\..").Path
$csc="C:\Program Files\Microsoft Visual Studio\18\Community\MSBuild\Current\Bin\Roslyn\csc.exe"
if(!(Test-Path $csc)){throw 'Roslyn missing'}
if(!$Payload){$Payload="$root\..\package\Eclipse-Setup-2.2.7-x64.exe"}
if(!$Output){$Output="$root\..\package\Eclipse-Setup-x64.exe"}
Push-Location $PSScriptRoot
try{
 $extra=@()
 if($Test){
  $extra=@('/define:QA')
  & $csc /nologo /target:exe /out:Fake.exe Fake.cs
  if($LASTEXITCODE){throw 'fake failed'}
  $Payload="$PSScriptRoot\Fake.exe";$Output="$PSScriptRoot\Test.exe"
  $env:ECLIPSE_FAKE_TARGET="$PSScriptRoot\Sandbox"
 }
 $sum=(Get-FileHash $Payload -Algorithm SHA256).Hash
 "internal static class Payload {internal const string Hash=`"$sum`";}"|Set-Content Payload.cs -Encoding ascii
 & $csc /nologo /target:winexe /platform:x64 /optimize+ /debug- /langversion:latest /deterministic "/out:$Output" "/win32icon:$root\assets\Eclipse.ico" "/resource:$root\assets\title-ff7589.png,Wordmark" "/resource:$root\assets\replay-red.png,Badge" "/resource:$root\assets\folder-red.png,FolderArt" "/resource:$root\assets\gallery-red.png,MediaArt" /resource:fonts\Inter-Regular.ttf,Regular /resource:fonts\Inter-Bold.ttf,Bold /resource:fonts\Inter-LICENSE.txt,InterLicense "/resource:$Payload,BaseSetup" /r:System.Web.Extensions.dll /r:System.Windows.Forms.dll /r:System.Drawing.dll /r:System.Core.dll @extra Loader.cs SetupWindow.cs Payload.cs
 if($LASTEXITCODE){throw 'compile failed'}
 if($Test){
  $p=Start-Process $Output -WindowStyle Hidden -ArgumentList '--test' -PassThru
  if(!$p.WaitForExit(15000)){throw 'test timeout'}
  if($p.ExitCode){throw "test failed $($p.ExitCode)"}
  'QA PASS'
 }
 Get-Item $Output | Select-Object FullName,Length
}finally{Pop-Location}





