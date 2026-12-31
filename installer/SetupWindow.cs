using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using System.Windows.Forms;
internal static class FocusEffect
{
	private static void Resize(Bitmap from, Bitmap to)
	{
		using Graphics graphics = Graphics.FromImage(to);
		using ImageAttributes imageAttributes = new ImageAttributes();
		imageAttributes.SetWrapMode(WrapMode.TileFlipXY);
		graphics.CompositingMode = CompositingMode.SourceCopy;
		graphics.InterpolationMode = InterpolationMode.HighQualityBilinear;
		graphics.PixelOffsetMode = PixelOffsetMode.Half;
		graphics.DrawImage(from, new Rectangle(0, 0, to.Width, to.Height), 0, 0, from.Width, from.Height, GraphicsUnit.Pixel, imageAttributes);
	}

	public static Bitmap Frame(Bitmap from, double amount, double max)
	{
		double num = 1.0 + max * amount;
		if (num < 1.035)
		{
			return (Bitmap)from.Clone();
		}
		PixelFormat format = PixelFormat.Format32bppPArgb;
		using Bitmap bitmap = new Bitmap(Math.Max(1, (int)Math.Round((double)from.Width / num)), Math.Max(1, (int)Math.Round((double)from.Height / num)), format);
		Resize(from, bitmap);
		Bitmap bitmap2 = new Bitmap(from.Width, from.Height, format);
		Resize(bitmap, bitmap2);
		return bitmap2;
	}
}
internal class SetupWindow : Form
{
	private bool game = !File.Exists(Plus.gameOff);

	private bool eco = Plus.Missing() || File.Exists(Plus.flag);

	private readonly bool started=Plus.Started();
    private bool autorun=Plus.Started();
    private bool done;

	private int hover = -1;

	private string status = "";

	private Bitmap backdrop;
    static Bitmap Art(string key){
        using var stream=typeof(SetupWindow).Assembly.GetManifestResourceStream(key);
        using var source=new Bitmap(stream);
        return new Bitmap(source);
    }
    readonly Bitmap folderIcon=Art("FolderArt"), mediaIcon=Art("MediaArt");

	private Color accent = Color.FromArgb(255, 117, 137);

	private Color dim = Color.FromArgb(167, 164, 176);

	private Rectangle[] hit = new Rectangle[7]
	{
		new Rectangle(543, 13, 38, 38),
		new Rectangle(32, 286, 530, 53),
		new Rectangle(32, 339, 530, 53),
		new Rectangle(361, 469, 198, 49),
		new Rectangle(32, 392, 530, 53),new Rectangle(32, 108, 530, 80),new Rectangle(32, 193, 530, 80)
	};

	private readonly System.Windows.Forms.Timer intro = new System.Windows.Forms.Timer
	{
		Interval = 15
	};

	private readonly Stopwatch elapsed = new Stopwatch();

	private Bitmap introImage;

	private double softness;

	private bool installing;

	[DllImport("user32.dll")]
	private static extern bool ReleaseCapture();

	[DllImport("user32.dll")]
	private static extern IntPtr SendMessage(IntPtr h, int m, IntPtr w, IntPtr l);

	private static GraphicsPath Round(Rectangle r, int d)
	{
		GraphicsPath graphicsPath = new GraphicsPath();
		graphicsPath.AddArc(r.X, r.Y, d, d, 180f, 90f);
		graphicsPath.AddArc(r.Right - d, r.Top, d, d, 270f, 90f);
		graphicsPath.AddArc(r.Right - d, r.Bottom - d, d, d, 0f, 90f);
		graphicsPath.AddArc(r.Left, r.Bottom - d, d, d, 90f, 90f);
		graphicsPath.CloseFigure();
		return graphicsPath;
	}

	private void Fill(Graphics g, Rectangle r, int d, Color c)
	{
		using GraphicsPath path = Round(r, d);
		using SolidBrush brush = new SolidBrush(c);
		g.FillPath(brush, path);
	}

	private void Write(Graphics g, string s, float x, float y, float size, Color c, bool bold = false)
	{
		using Font font = Plus.Face(size, bold);
		using SolidBrush brush = new SolidBrush(c);
		g.DrawString(s, font, brush, x, y, StringFormat.GenericTypographic);
	}

	[DllImport("user32.dll")]
	private static extern bool SystemParametersInfo(uint action, uint arg, out int value, uint flags);

	private bool MotionAllowed()
	{
		if (!SystemInformation.HighContrast && !SystemInformation.TerminalServerSession && SystemParametersInfo(4162u, 0u, out var value, 0u))
		{
			return value != 0;
		}
		return false;
	}

	protected override void OnLoad(EventArgs e)
	{
		base.OnLoad(e);
		if (MotionAllowed())
		{
			softness = 1.0;
			base.Opacity = 0.0;
			intro.Tick += delegate
			{
				Animate(elapsed.Elapsed.TotalMilliseconds);
			};
		}
	}

	protected override void OnShown(EventArgs e)
	{
		base.OnShown(e);
		if (base.Opacity == 0.0)
		{
			elapsed.Restart();
			intro.Start();
		}
	}

	private void Animate(double ms)
	{
		double num = Math.Min(1.0, ms / 300.0);
		softness = 1.0 - num * num * (3.0 - 2.0 * num);
		Invalidate();
		base.Opacity = num * num * (3.0 - 2.0 * num);
		if (num >= 1.0)
		{
			intro.Stop();
			elapsed.Stop();
			if (introImage != null)
			{
				introImage.Dispose();
				introImage = null;
			}
		}
	}

	protected override void Dispose(bool disposing)
	{
		if (disposing)
		{
			intro.Dispose();
			if (introImage != null)
			{
				introImage.Dispose();
				introImage = null;
			}
		}
		base.Dispose(disposing);
	}

	#if QA
    internal void Snapshot(string file){
        using var bmp=new Bitmap(594,544);
        using var g=Graphics.FromImage(bmp);
        DrawSetup(g);
        bmp.Save(file,ImageFormat.Png);
    }
    #endif

    public SetupWindow()
	{
		Text = "Eclipse+ 2.2.8";
		base.Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath);
		base.FormBorderStyle = FormBorderStyle.None;
		base.AutoScaleMode=AutoScaleMode.None;
        base.ClientSize = new Size(594, 544);
		base.StartPosition = FormStartPosition.CenterScreen;
		DoubleBuffered = true;
		BackColor = Color.FromArgb(10, 10, 12);
		base.KeyPreview = true;
		using (GraphicsPath path = Round(base.ClientRectangle, 28))
		{
			base.Region = new Region(path);
		}
		backdrop = new Bitmap(594, 544);
		using (Graphics graphics = Graphics.FromImage(backdrop))
		{
			graphics.Clear(BackColor);
			graphics.SmoothingMode = SmoothingMode.AntiAlias;
            graphics.TextRenderingHint=TextRenderingHint.AntiAliasGridFit;
            graphics.InterpolationMode=InterpolationMode.HighQualityBicubic;
            graphics.PixelOffsetMode=PixelOffsetMode.Half;
            graphics.FillRectangle(Brushes.Black,0,0,594,60);
            using(var badge=Art("Badge"))graphics.DrawImage(badge,20,13,34,34);
            using(var logo=Art("Wordmark"))graphics.DrawImage(logo,new Rectangle(199,1,196,58),196,290,196,58,GraphicsUnit.Pixel);
            Write(graphics,"2.2.8",61,22,13,dim);
            Write(graphics,Plus.Missing()?"Установка":"Обновление",33,69,22,Color.White,true);
            using var pen = new Pen(Color.FromArgb(43,42,48));
            foreach(int y in new[]{338,391,451}) graphics.DrawLine(pen,36,y,558,y);
        }
        RefreshPaths();
		base.FormClosing += delegate(object s, FormClosingEventArgs e)
		{
			if (installing)
			{
				e.Cancel = true;
			}
		};
		base.MouseMove += delegate(object s, MouseEventArgs e)
		{
			int num11 = Array.FindIndex(hit, (Rectangle r) => r.Contains(e.Location));
			if (num11 != hover)
			{
				hover = num11;
				Cursor = ((num11 < 0) ? Cursors.Default : Cursors.Hand);
				Invalidate();
			}
		};
		base.MouseDown += delegate(object s, MouseEventArgs e)
		{
			if (intro.Enabled)
			{
				Animate(320.0);
			}
			if (e.Button == MouseButtons.Left)
			{
				int num11 = Array.FindIndex(hit, (Rectangle r) => r.Contains(e.Location));
				if (num11 == -1 && e.Y < 96)
				{
					ReleaseCapture();
					SendMessage(base.Handle, 161, (IntPtr)2, IntPtr.Zero);
				}
			}
		};
		base.MouseClick += delegate(object s, MouseEventArgs e)
		{
			if (e.Button == MouseButtons.Left)
			{
				ActionAt(Array.FindIndex(hit, (Rectangle r) => r.Contains(e.Location)));
			}
		};
		base.KeyDown += delegate(object s, KeyEventArgs e)
		{
			if (e.KeyCode == Keys.Escape)
			{
				Close();
			}
			if (e.KeyCode == Keys.Return)
			{
				ActionAt(3);
			}
		};
		base.FormClosed += delegate
		{
			
			backdrop.Dispose();folderIcon.Dispose();mediaIcon.Dispose();
		};
	}

	private async void Apply()
    {
        if(installing)return;
        installing=true;
        status="Подготовка файлов. Это может занять несколько минут.";
        Invalidate();
        try{
            status=await Task.Run(()=>Plus.Install(eco,game,autorun,autorun!=started));
            done=true;
        }catch(Exception e){
            status=e.Message;
        }finally{
            installing=false;
            Invalidate();
        }
    }

    private void ActionAt(int i){
        if(installing)return;
        if(i==0){ Close();return; }
        if(i==3){
            if(!done){Apply();return;}
            try{
                Process.Start(new ProcessStartInfo(Plus.Core){WorkingDirectory=Path.GetDirectoryName(Plus.Core),UseShellExecute=false});
                Close();
            }catch(Exception e){status=e.Message;Invalidate();}
            return;
        }
        if(done)return;
        if(i==5 || i==6){
            if(i==5 && !Plus.Missing()){status="Обновление выполняется в текущей папке.";Invalidate();return;}
            using var picker=new FolderBrowserDialog{Description=i==5?"Выберите диск или папку программы":"Папка для новых клипов",ShowNewFolderButton=true};
            picker.SelectedPath=i==5?Path.GetDirectoryName(Plus.home):Plus.clips;
            if(picker.ShowDialog(this)!=DialogResult.OK)return;
            var choice=picker.SelectedPath;
            if(i==5){
                var path=Path.Combine(choice,Plus.Leaf);
                if(path.Length>155 || path.StartsWith(@"\") || (Directory.Exists(path)&&Directory.GetFileSystemEntries(path).Length>0)){
                    status="Выберите пустое расположение на локальном диске.";Invalidate();return;
                }
                Plus.home=path;
            }else{
                Plus.clips=Path.GetPathRoot(choice)==choice?Path.Combine(choice,"Eclipse"):choice;
                Plus.changeClips=true;
            }
            status=i==6?"Старые клипы останутся на месте.":"";
            RefreshPaths();
        }
        if(i==1)eco=!eco;
        if(i==2)game=!game;
        if(i==4)autorun=!autorun;
        Invalidate();
    }

    string appSpace,clipSpace;
    static string Space(string path){
        try{return "Свободно "+(new DriveInfo(Path.GetPathRoot(path)).AvailableFreeSpace/1073741824d).ToString("0.#")+" ГБ";}catch{return "Недоступно";}
    }
    void RefreshPaths(){appSpace=Space(Plus.home);clipSpace=Space(Plus.clips);}
    void Folder(Graphics g,int id,string label,string path,string space,bool locked){
        var b=hit[id];
        Fill(g,b,15,hover==id&&!locked?Color.FromArgb(36,28,31):Color.FromArgb(23,23,26));
        g.InterpolationMode=InterpolationMode.HighQualityBicubic;
        g.DrawImage(id==5?folderIcon:mediaIcon,b.Left+13,b.Top+11,23,23);
        Write(g,label,b.Left+45,b.Top+12,15,Color.White,true);
        Write(g,space,b.Left+222,b.Top+13,13,dim);
        Write(g,locked?"Текущая":"Выбрать",b.Right-87,b.Top+13,14,locked?dim:accent,false);
        using var font=Plus.Face(14,false);
        using var brush=new SolidBrush(dim);
        using var fmt=new StringFormat{Trimming=StringTrimming.EllipsisPath,FormatFlags=StringFormatFlags.NoWrap};
        g.DrawString(path,font,brush,new RectangleF(b.Left+12,b.Top+42,b.Width-24,28),fmt);
    }
    private void Toggle(Graphics g, int y, bool on, int i)
	{
		Fill(g, new Rectangle(510, y, 48, 26), 26, on ? accent : Color.FromArgb((hover == i) ? 78 : 54, 53, 60));
		using SolidBrush brush = new SolidBrush(on ? BackColor : Color.White);
		g.FillEllipse(brush, on ? 536 : 514, y + 4, 18, 18);
	}

	protected override void OnPaint(PaintEventArgs e)
	{
		if (softness > 0.001)
		{
			if (introImage == null)
			{
				introImage = new Bitmap(base.ClientSize.Width, base.ClientSize.Height);
				using Graphics g = Graphics.FromImage(introImage);
				DrawSetup(g);
			}
			using Bitmap image = FocusEffect.Frame(introImage, softness, 8.0);
			e.Graphics.DrawImageUnscaled(image, 0, 0);
			return;
		}
		DrawSetup(e.Graphics);
	}

	private void DrawSetup(Graphics g)
	{
		g.SmoothingMode = SmoothingMode.AntiAlias;
		g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
		g.DrawImageUnscaled(backdrop, 0, 0);
		using (Pen pen = new Pen((hover == 0) ? Color.White : dim, 1.6f))
		{
			g.DrawLine(pen, 554, 25, 567, 38);
			g.DrawLine(pen, 554, 38, 567, 25);
		}
        Folder(g,5,"Папка программы",Plus.home,appSpace,!Plus.Missing());
        Folder(g,6,"Папка клипов",Plus.clips,clipSpace,false);
        Write(g,"Экономия памяти",36,301,16,Color.White,false);
        Write(g,"Игровой режим",36,354,16,Color.White,false);
        Write(g,"Запуск с Windows",36,407,16,Color.White,false);
        Toggle(g,299,eco,1);Toggle(g,352,game,2);Toggle(g,405,autorun,4);
        using (Font font=Plus.Face(14f,false))
        using (SolidBrush brush=new SolidBrush(done?accent:dim)){
            string s=status!=""?status:(Plus.Missing()?"При запуске начнётся захват экрана\nи звука. Микрофон выключен.":"Клипы и настройки сохранятся.\nБуфер повтора очистится.");
            g.DrawString(s,font,brush,new RectangleF(34f,468f,313f,70f));
        }
        Fill(g, hit[3], 16, (hover == 3) ? Color.FromArgb(255, 152, 165) : accent);
		using Font font2 = Plus.Face(17f, bold: true);
		using SolidBrush brush2 = new SolidBrush(BackColor);
		StringFormat stringFormat = new StringFormat();
		stringFormat.Alignment = StringAlignment.Center;
		stringFormat.LineAlignment = StringAlignment.Center;
		using StringFormat format = stringFormat;
		g.DrawString(done ? "Запустить Eclipse" : (installing ? "Установка…" : (Plus.Missing() ? "Установить" : "Обновить")), font2, brush2, hit[3], format);
	}
}




