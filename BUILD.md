# Build Eclipse on Windows

Use a native x64 Developer PowerShell for Visual Studio with PowerShell 7, MSVC C++ tools, a Windows SDK, Rust stable MSVC and Python 3.12 with Tk. Install x64 OBS Studio and VLC locally. The development runtime uses libobs 33.0.3. Other plugin layouts may require adjustments.

From the repository root, create a Python environment outside the source tree and activate it. Then run the following commands.

```powershell
python -m pip install Pillow imageio-ffmpeg python-vlc pyinstaller
cargo test --locked --release
./build.ps1
```

The script compiles the core, packages the gallery and copies local runtime components into a new portable folder. For custom locations pass the OBS and VLC installation roots with the -Obs and -Vlc parameters. The script creates a local shortcut and a settings file containing machine-specific paths. Keep this folder private.

Launch **portable/Eclipse 2.lnk**. Close other Eclipse instances first. Test with a short replay on a neutral desktop and check the recorded audio. Some exclusive fullscreen games need borderless mode.

The standalone gallery check uses synthetic media. With VLC available, run `python gallery/library.py --check` and inspect `gallery/check.txt`. Optional external motion blur requires a compatible blur-cli installation.

## Scope of verification

The Rust release build, unit tests and gallery checks were run independently on Windows. The portable assembly script still needs validation on a fresh machine. There is no signed public installer.

## Components

The source includes Signalsmith [Stretch](vendor/stretch/LICENSE.txt) and [Linear](vendor/linear/LICENSE.txt) headers. Runtime projects include [OBS Studio](https://github.com/obsproject/obs-studio), [VLC](https://www.videolan.org/vlc/), [FFmpeg](https://ffmpeg.org/) and [PyInstaller](https://pyinstaller.org/). Check their distribution terms before shipping a binary bundle.

## Windows installer

The release installer uses a staging directory named package next to the repository. Place the portable runtime in package/app without user state, settings, shortcuts, recordings or caches. Include LICENSE, THIRD_PARTY.txt, Python and Inter notices, and the Signalsmith licenses. The public gallery is built from installer/EclipseGallery.spec with PyInstaller. Copy the contents of its EclipseGallery output into app/Gallery along with eclipse_icons, eclipse-blur.cfg and the VLC runtime. Keep the matching OBS runtime files and plugins in bin/64bit, data/libobs and core. Use the x64 MSVC runtime DLLs.

From a Windows developer shell with .NET Framework 4.8, Inno Setup 6 and Roslyn, run the following. Update the compiler path in installer/Build.ps1 for your Visual Studio installation if needed.

```powershell
csc /target:winexe /codepage:65001 /out:..\package\EclipseMaintenance.exe /reference:System.Management.dll /reference:System.Web.Extensions.dll installer\Prepare.cs
iscc installer\Eclipse.iss
./installer/Build.ps1
```

The result is ../package/Eclipse-Setup-x64.exe. The optional loader QA switch also needs the legacy Companion.exe fixture, which is not distributed.
