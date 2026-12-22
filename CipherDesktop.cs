using System;
using System.IO;
using System.Drawing;
using System.Diagnostics;
using System.Windows.Forms;
using System.Threading.Tasks;

class Desktop : Form {
    TextBox source = new TextBox(), dest = new TextBox();
    ComboBox mode = new ComboBox(), limit = new ComboBox();
    Label status;
    Button run, browse, save;
    ProgressBar bar = new ProgressBar();
    bool busy, test;
    string[] args;
    static Color ink = Color.FromArgb(21,34,57), blue = Color.FromArgb(32,92,215);
    static string engine = Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"cipher1.exe");
    T Add<T>(T c,int x,int y,int w,int h) where T:Control {
        c.SetBounds(x,y,w,h); Controls.Add(c); return c;
    }
    Label Caption(string s,int x,int y,int w) {
        return Add(new Label{Text=s,AutoEllipsis=true,TextAlign=ContentAlignment.MiddleLeft},x,y,w,26);
    }
    Button Btn(string s,int x,int y,int w) {
        Button b=Add(new Button{Text=s,FlatStyle=FlatStyle.Flat,BackColor=blue,ForeColor=Color.White,Cursor=Cursors.Hand},x,y,w,36);
        b.FlatAppearance.BorderSize=0; return b;
    }
    Desktop(string[] a) {
        args=a; test=a.Length==4 && a[0]=="--ui-test";
        Text="CIPHER-1  •  Файл шахах, задлах";
        Font=new Font("Segoe UI",10); ForeColor=ink; BackColor=Color.FromArgb(245,248,253);
        AutoScaleMode=AutoScaleMode.Dpi; ClientSize=new Size(630,460);
        FormBorderStyle=FormBorderStyle.FixedSingle; MaximizeBox=false; StartPosition=FormStartPosition.CenterScreen;
        Label title=Caption("CIPHER-1",28,19,300); title.Font=new Font("Segoe UI",16,FontStyle.Bold);
        Caption("Zstandard   /   0.1.0",457,21,155).ForeColor=blue;
        Caption("Үйлдэл",28,63,220); Caption("Задлах дээд хэмжээ",339,63,245);
        mode.DropDownStyle=limit.DropDownStyle=ComboBoxStyle.DropDownList;
        mode.Items.AddRange(new string[]{"Файл шахах","Файл задлах"});
        limit.Items.AddRange(new string[]{"64 MiB","1 GiB","10 GiB","100 GiB","1 TiB"});
        Add(mode,28,94,280,32); Add(limit,339,94,262,32); limit.SelectedIndex=0;
        Caption("Эх файл  ·  Энд файл чирж оруулж болно",28,143,550);
        Add(source,28,177,442,30); source.ReadOnly=true;
        browse=Btn("Сонгох…",481,172,120);
        Caption("Хадгалах зам",28,224,480); Add(dest,28,258,442,30); dest.ReadOnly=true;
        save=Btn("Өөрчлөх…",481,253,120);
        Add(bar,28,313,573,7); status=Caption("Эх файлыг хэвээр хадгална.",28,332,573);
        run=Btn("Шахах",28,391,573); AcceptButton=run;
        mode.SelectedIndexChanged+=delegate{ Suggest(); };
        mode.SelectedIndex=0;
        browse.Click+=delegate{using(OpenFileDialog d=new OpenFileDialog()){
            if(d.ShowDialog()==DialogResult.OK) Pick(d.FileName,null);
        }};
        save.Click+=delegate{using(SaveFileDialog d=new SaveFileDialog()){
            d.FileName=Path.GetFileName(dest.Text); d.AddExtension=false;
            d.OverwritePrompt=false;
            if(d.ShowDialog()==DialogResult.OK) dest.Text=d.FileName;
        }};
        AllowDrop=true;
        DragEnter+=delegate(object o,DragEventArgs e){if(!busy && e.Data.GetDataPresent(DataFormats.FileDrop))e.Effect=DragDropEffects.Copy;};
        DragDrop+=delegate(object o,DragEventArgs e){
            string[] files=e.Data.GetData(DataFormats.FileDrop) as string[];
            if(!busy && files!=null && files.Length==1 && File.Exists(files[0])) Pick(files[0],null);
            else status.Text="Нэг файл сонгоно уу.";
        };
        FormClosing+=delegate(object o,FormClosingEventArgs e){if(busy)e.Cancel=true;};
        run.Click+=async delegate{await Execute();};
        Shown+=delegate{
            if(test){Environment.ExitCode=1; Pick(args[2],args[1]);dest.Text=args[3];run.PerformClick();}
            else if(a.Length==2) Pick(a[1],a[0]);
            else if(a.Length==1) Pick(a[0],null);
        };
    }
    void Pick(string path,string action){
        if(!File.Exists(path)){status.Text="Файл олдсонгүй.";if(test)Close();return;}
        source.Text=Path.GetFullPath(path);
        mode.SelectedIndex=action=="--extract" || (action==null && path.EndsWith(".zst",StringComparison.OrdinalIgnoreCase))?1:0;
        Suggest();
    }
    void Suggest(){
        bool decode=mode.SelectedIndex==1; limit.Enabled=decode;
        run.Text=decode?"Задлах":"Шахах";
        string input=source.Text;
        if(input=="")return;
        string target=decode?(input.EndsWith(".zst",StringComparison.OrdinalIgnoreCase)?input.Substring(0,input.Length-4):input+".out"):input+".zst";
        if(String.IsNullOrEmpty(Path.GetFileName(target)))target=input+".out";
        string name=target;
        for(int i=1; File.Exists(name)||Directory.Exists(name);i++)
            name=Path.Combine(Path.GetDirectoryName(target),Path.GetFileNameWithoutExtension(target)+" ("+i+")"+Path.GetExtension(target));
        dest.Text=name; status.Text="Эх файлыг хэвээр хадгална.";bar.Value=0;
    }
    async Task Execute(){
        if(busy)return;
        try{
            string input=source.Text,output=dest.Text;
            if(!File.Exists(input))throw new Exception("Эх файлаа сонгоно уу.");
            if(File.Exists(output)||Directory.Exists(output))throw new Exception("Энэ нэртэй файл байна. Өөр нэр сонгоно уу.");
            bool decode=mode.SelectedIndex==1;
            long max=new long[]{67108864L,1L<<30,10L<<30,100L<<30,1L<<40}[limit.SelectedIndex];
            string command=(decode?"stream-decompress":"stream-compress")+" \""+input+"\" \""+output+"\""+(decode?" --max-output-bytes "+max:"");
            busy=true; run.Enabled=browse.Enabled=save.Enabled=mode.Enabled=limit.Enabled=false;
            bar.Style=ProgressBarStyle.Marquee; status.Text=decode?"Задалж байна…":"Шахаж байна…";
            await Task.Run(delegate{
                using(Process p=Process.Start(new ProcessStartInfo(engine,command){UseShellExecute=false,CreateNoWindow=true,RedirectStandardError=true})){
                    string error=p.StandardError.ReadToEnd();p.WaitForExit();
                    if(p.ExitCode!=0)throw new Exception(error.Contains("exceeds configured")?"Задлах дээд хэмжээг нэмээд дахин оролдоно уу.":"Файлын формат, бүрэн бүтэн байдал болон хадгалах замыг шалгана уу.");
                }
            });
            status.Text="Амжилттай хадгаллаа  ·  "+new FileInfo(output).Length.ToString("N0")+" байт";
            bar.Style=ProgressBarStyle.Blocks;bar.Value=100;
            if(test)Environment.ExitCode=0;
        }catch(Exception e){bar.Style=ProgressBarStyle.Blocks;bar.Value=0;status.Text=e.Message;}
        finally{busy=false;run.Enabled=browse.Enabled=save.Enabled=mode.Enabled=true;limit.Enabled=mode.SelectedIndex==1;if(test)Close();}
    }
    [STAThread] static void Main(string[] args){
        Application.EnableVisualStyles(); Application.Run(new Desktop(args));
    }
}