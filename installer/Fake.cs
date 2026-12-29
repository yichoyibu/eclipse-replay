using System;
using System.IO;
internal class Fake {
 static int Main(string[] args){
  string root=Environment.GetEnvironmentVariable("ECLIPSE_FAKE_TARGET");
  if(string.IsNullOrEmpty(root)||new DirectoryInfo(root).Name!="Sandbox")return 9;
  Directory.CreateDirectory(Path.Combine(root,@"bin\64bit"));
  Directory.CreateDirectory(Path.Combine(root,"Gallery"));
  File.WriteAllText(Path.Combine(root,@"bin\64bit\Eclipse.exe"),"stub");
  File.WriteAllText(Path.Combine(root,@"Gallery\EclipseGallery.exe"),"stub");
  File.AppendAllText(Path.Combine(root,"args.txt"),string.Join(" ",args)+"\n");
  return 0;
 }
}
