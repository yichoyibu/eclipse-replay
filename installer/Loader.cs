using System;
using System.IO;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Diagnostics;
using System.Windows.Forms;
using System.Threading;
using System.Threading.Tasks;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography;

[assembly: AssemblyVersion("2.2.6.1")]
[assembly: AssemblyFileVersion("2.2.6.1")]
[assembly: AssemblyProduct("Eclipse+")]
[assembly: AssemblyDescription("Установка Eclipse+")]
[assembly: AssemblyTitle("Eclipse+ Setup")]

internal static class Plus {
#if QA
    internal static string home=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"Sandbox");
    internal static readonly string startup=Path.Combine(home,"Startup");
#else
    internal static string home=Locate();
    internal static string Locate(){
        var fallback=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"EclipseCore");
        string path=Microsoft.Win32.Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Uninstall\Eclipse.Capture.Desktop.2_is1","InstallLocation",null) as string;
        if(!string.IsNullOrEmpty(path)){
            path=path.TrimEnd('\\');
            if(Path.GetFileName(path)==Leaf && File.Exists(Path.Combine(path,@"bin\64bit\Eclipse.exe")))return path;
        }
        return fallback;
    }
    internal static readonly string startup=Environment.GetFolderPath(Environment.SpecialFolder.Startup);
#endif
    internal static string Core=>Path.Combine(home,@"bin\64bit\Eclipse.exe");
    internal static string dir=>Path.Combine(home,"Gallery");
    internal static string flag=>Path.Combine(dir,"economy.flag");
    internal static string gameOff=>Path.Combine(dir,"panel-off.flag");
    internal static string gallery=>Path.Combine(dir,"EclipseGallery.exe");
    internal static string Leaf=>"EclipseCore-"+System.Security.Principal.WindowsIdentity.GetCurrent().User.Value;
    internal static string config=>Path.Combine(home,"settings.json");
    internal static string DefaultClips(){
#if QA
        return Path.Combine(home,"TestClips");
#else
        if(File.Exists(config)){
            var obj=new System.Web.Script.Serialization.JavaScriptSerializer().Deserialize<System.Collections.Generic.Dictionary<string,object>>(File.ReadAllText(config));
            if(obj.TryGetValue("dir",out var path)&&path is string dirName)return dirName.Replace('/','\\');
        }
        var videos=Environment.GetFolderPath(Environment.SpecialFolder.MyVideos);
        if(string.IsNullOrEmpty(videos))videos=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),"Videos");
        return Path.Combine(videos,"Eclipse");
#endif
    }
    internal static string clips=DefaultClips();
    internal static bool changeClips;
    static void CheckFolders(){
#if !QA
        string app=Path.GetFullPath(home).TrimEnd('\\')+"\\";
        string media=Path.GetFullPath(clips).TrimEnd('\\')+"\\";
        if(media.StartsWith(app,StringComparison.OrdinalIgnoreCase)||app.StartsWith(media,StringComparison.OrdinalIgnoreCase))
            throw new IOException("Выберите отдельную папку для клипов.");
        foreach(var folder in new[]{home,clips}){
            if(folder==clips&&!changeClips&&!Missing())continue;
            var target=folder;
            while(!Directory.Exists(target))target=Path.GetDirectoryName(target)??throw new IOException("Диск недоступен.");
            var probe=Path.Combine(target,".eclipse-"+Guid.NewGuid().ToString("N"));
            using(var file=new FileStream(probe,FileMode.CreateNew,FileAccess.Write,FileShare.None,4096,FileOptions.DeleteOnClose)){}
        }
        if(new DriveInfo(Path.GetPathRoot(home)).AvailableFreeSpace<1400L*1024*1024)throw new IOException("Для установки требуется 1,4 ГБ свободного места.");
#endif
    }
    static void UpdateClips(){
        if(!changeClips)return;
        var json=new System.Web.Script.Serialization.JavaScriptSerializer();
        var obj=json.Deserialize<System.Collections.Generic.Dictionary<string,object>>(File.ReadAllText(config));
        if(!obj.ContainsKey("dir"))throw new IOException("Проверьте папку клипов в настройках.");
        obj["dir"]=clips;
        var temp=config+Guid.NewGuid().ToString("N");
        try{
            File.WriteAllText(temp,json.Serialize(obj),new System.Text.UTF8Encoding(false));
            File.Replace(temp,config,null);
        }finally{Cleanup(temp);}
    }
    internal static bool Missing()=>!File.Exists(Core);
    internal static bool Started()=>File.Exists(Path.Combine(startup,"Eclipse 2.lnk"));
    static readonly PrivateFontCollection fonts=new PrivateFontCollection();
    static readonly System.Collections.Generic.List<IntPtr> allocations=new System.Collections.Generic.List<IntPtr>();
    internal static Font Face(float size,bool bold) => new Font(fonts.Families[0],size,bold?FontStyle.Bold:FontStyle.Regular,GraphicsUnit.Pixel);
    static void LoadFaces(){
        foreach(var name in new[]{"Regular","Bold"}){
            using var input=typeof(Plus).Assembly.GetManifestResourceStream(name);
            using var data=new MemoryStream();
            input.CopyTo(data);
            var bytes=data.ToArray();
            IntPtr mem=Marshal.AllocCoTaskMem(bytes.Length);
            allocations.Add(mem);
            Marshal.Copy(bytes,0,mem,bytes.Length);
            fonts.AddMemoryFont(mem,bytes.Length);
        }
    }
    static string Hash(string path){
        using var sha=SHA256.Create();
        using var stream=File.OpenRead(path);
        return BitConverter.ToString(sha.ComputeHash(stream)).Replace("-","");
    }
    // Old standalone Companion monitored the previous core. It exits when
    // Inno closes Eclipse. Never stop unrelated processes or clear unknown files.
    static bool Retire(string path,string expected){
        if(!File.Exists(path))return true;
        for(int i=0;i<8;i++){
            try{
                if((File.GetAttributes(path)&FileAttributes.ReparsePoint)!=0 || Hash(path)!=expected)return true;
                File.Delete(path);
                return true;
            }catch(IOException){Thread.Sleep(250);}
             catch(UnauthorizedAccessException){return false;}
        }
        return false;
    }
    static void SetFlag(string path,bool value){
        if(File.Exists(path)==value)return;
        if(value){using(File.Open(path,FileMode.CreateNew,FileAccess.Write,FileShare.None)){}}
        else if(new FileInfo(path).Length==0)File.Delete(path);
        else throw new IOException("Файл настроек занят. Проверьте права на папку.");
    }
    static void Cleanup(string path){
        try{File.Delete(path);}catch(IOException){}catch(UnauthorizedAccessException){}
    }
    internal static string Install(bool eco,bool game,bool autostart,bool changed){
        CheckFolders();
        string temp=Directory.CreateDirectory(Path.Combine(Path.GetTempPath(),"Eclipse-"+Guid.NewGuid().ToString("N"))).FullName;
        string path=Path.Combine(temp,"Setup.exe");
        string log=Path.Combine(temp,"setup.log");
        try{
            using(var src=typeof(Plus).Assembly.GetManifestResourceStream("BaseSetup"))
            using(var target=File.Open(path,FileMode.CreateNew,FileAccess.Write,FileShare.None))src.CopyTo(target);
            if(Hash(path)!=Payload.Hash)throw new IOException("Файл повреждён. Получите установщик заново.");
            // Preserve Inno's existing Link ownership checks when the toggle was untouched.
            string tasks=changed?(autostart?" /MERGETASKS=autorun,keepautorun":" /MERGETASKS=!autorun,!keepautorun"):"";
            var args="/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /NOCLOSEAPPLICATIONS /LOG=\""+log+"\""+tasks;
            args+=" /DIR=\""+home+"\" /EclipseClips=\""+clips+"\"";
            var options=new ProcessStartInfo(path,args){UseShellExecute=false,WorkingDirectory=temp};
            using(var child=Process.Start(options)){
                child.WaitForExit();
                if(child.ExitCode!=0){
                    if(child.ExitCode==7||child.ExitCode==8)throw new IOException("Завершите запись и обработку клипов, закройте Eclipse и повторите.");
                    throw new IOException("Установка прервана. Код "+child.ExitCode+". Проверьте место на диске.");
                }
            }
            if(Missing()||!File.Exists(gallery))throw new IOException("Не удалось найти Eclipse после установки.");
            UpdateClips();
            SetFlag(flag,eco);
            SetFlag(gameOff,!game);
            bool clean=Retire(Path.Combine(dir,"EclipsePlus.exe"),"F53173621326E3807556155415938E853EBC74B22B73B07B0330E7FCCE667637") && Retire(Path.Combine(dir,"EclipsePlus.exe"),"EE63016A069710442C21C5EE5EAC2418A3FEE17D428FF1C9F82F696AFB78ECD5");
            Retire(Core+".original219","02BB9EC057C50A43C6C1C338D4C37F3A8495414EA604A3DDA59B169D8BBE3FC4");
            Retire(gallery+".original219","C5946D665FC6CB2329F5F4CB2D1F5D26CAEDE10754448C4840D4260842034991");
            return clean?"Eclipse+ готов к запуску.":"Готово. Предыдущий помощник занят. Закройте его перед запуском.";
        }finally{
            Cleanup(log);Cleanup(path);
            try{Directory.Delete(temp,false);}catch(IOException){}catch(UnauthorizedAccessException){}
        }
    }
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    [STAThread] static int Main(string[] args){
        SetProcessDPIAware();
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        try{
            LoadFaces();
#if QA
            if(args.Length>0&&args[0]=="--test"){
                using(var window=new SetupWindow()){window.Snapshot("clean.png");}
                Install(true,true,false,false);
                if(!File.Exists(flag)||File.Exists(gameOff))return 2;
                using(var window=new SetupWindow()){window.Snapshot("upgrade.png");}
                File.Copy(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"Companion.exe"),Path.Combine(dir,"EclipsePlus.exe"),true);
                File.WriteAllText(gallery+".original219","test only");
                Install(false,false,true,true);
                return (File.Exists(flag)||!File.Exists(gameOff)||File.Exists(Path.Combine(dir,"EclipsePlus.exe"))||!File.Exists(gallery+".original219"))?3:0;
            }
#endif
            using var gate=new Mutex(true,@"Local\EclipsePlus.Setup.221",out var first);
            if(!first){MessageBox.Show("Установщик уже открыт.","Eclipse+");return 1;}
            using var form=new SetupWindow();
            Application.Run(form);
            return 0;
        }catch(Exception e){MessageBox.Show(e.Message,"Eclipse+",MessageBoxButtons.OK,MessageBoxIcon.Error);return 1;}
        finally{fonts.Dispose();foreach(var ptr in allocations)Marshal.FreeCoTaskMem(ptr);}
    }
}







