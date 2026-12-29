param([string]$Obs="$env:ProgramFiles\obs-studio",[string]$Vlc="$env:ProgramFiles\VideoLAN\VLC")
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$dst=Join-Path $PSScriptRoot 'portable'
if(Test-Path $dst){throw 'Move the existing portable folder first. Your clips may be inside.'}
foreach($file in "$Obs\bin\64bit\obs.dll","$Vlc\libvlc.dll"){if(!(Test-Path -LiteralPath $file)){throw "Missing $file"}}
Add-Type -Path "$PSScriptRoot\Display.cs"
$monitor=[EclipseDisplay]::Monitor()
cargo build --locked --release
if($LASTEXITCODE){throw 'Cargo build failed'}
python -m PyInstaller --clean --noconfirm --onedir --windowed --name EclipseGallery --hidden-import PIL._tkinter_finder --hidden-import vlc --collect-all imageio_ffmpeg --paths gallery gallery/library.py
if($LASTEXITCODE){throw 'Gallery build failed'}
$bin="$dst\bin\64bit"
New-Item $bin -ItemType Directory -Force|Out-Null
Copy-Item "$Obs\bin\64bit\*.dll" $bin
Copy-Item "$Obs\bin\64bit\obs-*.exe" $bin
New-Item "$dst\data" -ItemType Directory|Out-Null
Copy-Item "$Obs\data\libobs" "$dst\data\libobs" -Recurse -Force
foreach($id in 'obs-ffmpeg','obs-filters','obs-nvenc','obs-qsv11','obs-x264','win-capture','win-wasapi'){
 $module="$dst\core\$id"
 New-Item $module -ItemType Directory -Force|Out-Null
 Copy-Item "$Obs\obs-plugins\64bit\$id.dll" $module
 Copy-Item "$Obs\data\obs-plugins\$id" "$module\data" -Recurse
}
Copy-Item assets/Eclipse.ico $bin
Copy-Item target/release/eclipse_core.exe "$bin\Eclipse.exe"
Copy-Item dist/EclipseGallery "$dst\Gallery" -Recurse
Copy-Item -LiteralPath $Vlc -Destination "$dst\Gallery\VLC" -Recurse
Copy-Item gallery/eclipse_icons "$dst\Gallery" -Recurse
Copy-Item gallery/eclipse-blur.cfg "$dst\Gallery"
$startup=[Environment]::GetFolderPath('Startup')
$link=(New-Object -ComObject WScript.Shell).CreateShortcut("$dst\Eclipse 2.lnk")
$link.TargetPath="$bin\Eclipse.exe"
$link.WorkingDirectory=$bin
$link.Save()
@{monitor_id=$monitor;startup=$startup;dir="$dst\Clips";mic_device='default';mic=$false;volume=0.707946;adaptive=$true;seconds=60;fps=60;cq=16;capture=$true;replay_mb=2048;external_audio=$true;accent='#ff7589'}|ConvertTo-Json|Set-Content "$dst\settings.json" -Encoding utf8NoBOM
Write-Output "Ready: $dst\Eclipse 2.lnk"

