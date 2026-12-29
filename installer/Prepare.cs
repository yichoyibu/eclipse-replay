using System;
using System.IO;
using System.Text;
using System.Diagnostics;
using System.Management;
using System.Runtime.InteropServices;
using System.Collections.Generic;
using System.Web.Script.Serialization;
class Prepare {
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
 struct Device {
  public int cb;
  [MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)] public string name;
  [MarshalAs(UnmanagedType.ByValTStr,SizeConst=128)] public string desc;
  public int flags;
  [MarshalAs(UnmanagedType.ByValTStr,SizeConst=128)] public string id;
  [MarshalAs(UnmanagedType.ByValTStr,SizeConst=128)] public string key;
 }
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern bool EnumDisplayDevices(string name,int i,ref Device dev,int flags);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string cls,string text);
 [DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll")]static extern bool PostThreadMessage(uint tid,uint msg,IntPtr w,IntPtr l);
 [DllImport("kernel32.dll")]static extern bool GetPhysicallyInstalledSystemMemory(out ulong kb);
 static string Monitor(){
  Device d=new Device();d.cb=Marshal.SizeOf(d);
  for(int i=0;EnumDisplayDevices(null,i,ref d,0);i++){
   if((d.flags&5)!=5)continue;
   Device m=new Device();m.cb=d.cb;
   for(int k=0;EnumDisplayDevices(d.name,k,ref m,1);k++)if((m.flags&1)!=0)return m.id;
  }
  throw new Exception("Windows не определила основной монитор. Проверьте драйвер дисплея.");
 }
 static Process Owned(string path){
  foreach(var p in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(path))){
   try{if(String.Equals(path,p.MainModule.FileName,StringComparison.OrdinalIgnoreCase))return p;}catch{}
  }
  return null;
 }
 static void Stop(string root){
  string bin=Path.Combine(root,@"bin\64bit");
  var p=Owned(Path.Combine(bin,"Eclipse.exe"));
  var gallery=Owned(Path.Combine(root,@"Gallery\EclipseGallery.exe"));
  if(Owned(Path.Combine(bin,"obs-ffmpeg-mux.exe"))!=null || Owned(Path.Combine(root,@"Gallery\Blur\blur-cli.exe"))!=null || (p!=null && File.Exists(Path.Combine(root,"active-recording.txt"))))
    throw new Exception("Сначала завершите запись или обработку клипа и повторите попытку.");
  if(gallery!=null && Directory.Exists(Path.Combine(root,@"Gallery\_internal\imageio_ffmpeg\binaries"))){
   foreach(var f in Directory.GetFiles(Path.Combine(root,@"Gallery\_internal\imageio_ffmpeg\binaries"),"*.exe"))
    if(Owned(f)!=null)throw new Exception("Дождитесь окончания обработки видео и повторите попытку.");
  }
  if(p!=null){
   IntPtr h=IntPtr.Zero;
   while((h=FindWindowEx(IntPtr.Zero,h,"EclipseNativePanel","Eclipse 2"))!=IntPtr.Zero){
    uint pid;uint t=GetWindowThreadProcessId(h,out pid);
    if(pid==p.Id){PostThreadMessage(t,18,IntPtr.Zero,IntPtr.Zero);break;}
   }
   if(!p.WaitForExit(7000))throw new Exception("Закройте Eclipse через меню в трее и повторите попытку.");
  }
  if(gallery!=null && !gallery.WaitForExit(6000))throw new Exception("Закройте галерею после завершения экспорта и повторите попытку.");
 }
 static void ValidateTree(string root){
   for(var parent=new DirectoryInfo(root);parent!=null;parent=parent.Parent)
     if(parent.Exists && (parent.Attributes & FileAttributes.ReparsePoint)!=0)
       throw new IOException("Выберите прямой путь установки без ссылок.");
   if(!Directory.Exists(root))return;
   var pending=new Stack<string>();pending.Push(root);
   while(pending.Count>0){
     foreach(string entry in Directory.EnumerateFileSystemEntries(pending.Pop())){
       var attr=File.GetAttributes(entry);
       if((attr&FileAttributes.ReparsePoint)!=0)throw new IOException("В папке Eclipse обнаружена ссылка. Выберите другую папку.");
       if((attr&FileAttributes.Directory)!=0)pending.Push(entry);
     }
   }
 }
 static int Main(string[] a){
  if(a.Length<3)return 1;
  try{
   string root=Path.GetFullPath(a[1]);
   if(a[0]=="stop"){Stop(root);return 0;}
   if(a[0]!="prepare"||a.Length!=5)return 1;
   string local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
   if(!string.Equals(root,Path.Combine(local,"EclipseCore"),StringComparison.OrdinalIgnoreCase) &&
      !string.Equals(root,Path.Combine(local,"EclipseInstallerQA2"),StringComparison.OrdinalIgnoreCase)){
     string leaf="EclipseCore-"+System.Security.Principal.WindowsIdentity.GetCurrent().User.Value;
     if(!string.Equals(Path.GetFileName(root),leaf,StringComparison.OrdinalIgnoreCase) || root.Length>155 || root.StartsWith(@"\\"))
       throw new IOException("Недопустимый путь установки.");
     if(Directory.Exists(root) && (File.GetAttributes(root)&FileAttributes.ReparsePoint)!=0)
       throw new IOException("Выберите отдельную папку программы.");
     if(Directory.Exists(root) && !File.Exists(Path.Combine(root,@"bin\64bit\Eclipse.exe")) &&
         !File.Exists(Path.Combine(root,"settings.json")) && Directory.GetFileSystemEntries(root).Length>0)
       throw new IOException("Выберите пустую папку для установки.");
   }
   ValidateTree(root);
   var js=new JavaScriptSerializer();string cfg=Path.Combine(root,"settings.json");
   if(File.Exists(cfg)){
    var c=js.Deserialize<Dictionary<string,object>>(File.ReadAllText(cfg));
    if(c==null || !c.ContainsKey("dir"))throw new Exception("Не удалось прочитать settings.json. Сохраните копию настроек и проверьте файл.");
   }else{
    ulong kb;bool low=GetPhysicallyInstalledSystemMemory(out kb)&&kb<10485760;
    var c=new {monitor_id=Monitor(),startup=a[3],dir=a[4],mic_device="default",mic_gain_db=0,mic=false,volume=0.707946,adaptive=true,seconds=low?30:60,fps=60,cq=low?20:16,capture=true,replay_mb=2048,external_audio=true,accent="#ff7589",ducking=false};
    File.WriteAllText(Path.Combine(a[2],"settings.new"),js.Serialize(c),new UTF8Encoding(false));
   }
   bool nv=false;
   try{using(var q=new ManagementObjectSearcher("SELECT Name FROM Win32_VideoController"))
    foreach(ManagementObject m in q.Get())if(Convert.ToString(m["Name"]).IndexOf("NVIDIA",StringComparison.OrdinalIgnoreCase)>=0)nv=true;}catch{}
   if(!nv)File.WriteAllText(Path.Combine(a[2],"cpu.flag"),"1");
   Stop(root);
   return 0;
  }catch(Exception e){File.WriteAllText(Path.Combine(a[2],"prepare-error.txt"),e.Message,new UTF8Encoding(false));return 1;}
 }
}


