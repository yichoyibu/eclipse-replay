using System;
using System.Runtime.InteropServices;
public class EclipseDisplay {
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
 public static string Monitor(){
  Device d=new Device();d.cb=Marshal.SizeOf(d);
  for(int i=0;EnumDisplayDevices(null,i,ref d,0);i++){
   if((d.flags&5)!=5)continue;
   Device m=new Device();m.cb=d.cb;
   for(int k=0;EnumDisplayDevices(d.name,k,ref m,1);k++)if((m.flags&1)!=0)return m.id;
  }
  throw new Exception("Windows не определила основной монитор. Проверьте драйвер дисплея.");
 }
}
