using System.Collections.Generic;
using System.IO.Compression;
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
    Button run, browse, save, folder, reveal;
    Label details;
    bool directory, zip;
    string resultPath;
    ProgressBar bar = new ProgressBar();
    bool busy, test;
    string[] args;
    static Color ink = Color.FromArgb(21,34,57), blue = Color.FromArgb(26,92,199);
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
        Font=new Font("Segoe UI",10); ForeColor=ink; BackColor=Color.FromArgb(241,245,250);
        AutoScaleMode=AutoScaleMode.Dpi; ClientSize=new Size(656,544);
        FormBorderStyle=FormBorderStyle.FixedSingle; MaximizeBox=false; StartPosition=FormStartPosition.CenterScreen;
        Label title=Caption("CIPHER-1",28,21,300); title.Font=new Font("Segoe UI",16,FontStyle.Bold);
        title.Height=37; title.ForeColor=blue;
        Caption("WINDOWS   /   0.1.0   •   ZIP + ZSTD",369,26,265).TextAlign=ContentAlignment.MiddleRight;
        Caption("Үйлдэл",28,78,220); Caption("Задлах дээд хэмжээ",348,78,255);
        mode.DropDownStyle=limit.DropDownStyle=ComboBoxStyle.DropDownList;
        mode.Items.AddRange(new string[]{"Шахах","Задлах"});
        limit.Items.AddRange(new string[]{"64 MiB","1 GiB","10 GiB","100 GiB","1 TiB"});
        Add(mode,28,108,286,32); Add(limit,348,108,280,32); limit.SelectedIndex=1;
        Panel card=Add(new Panel{BackColor=Color.White},28,156,600,143);
        card.SendToBack();
        details=Caption("Файл эсвэл хавтсаа энд чирж оруулна уу",44,167,558);
        details.ForeColor=blue;details.Font=new Font(Font,FontStyle.Bold);
        Add(source,44,201,566,32); source.ReadOnly=true;source.BackColor=Color.White; source.BorderStyle=BorderStyle.None;
        browse=Btn("Файл сонгох",44,244,270);
        folder=Btn("Хавтас сонгох",328,244,282);
        folder.BackColor=ink;
        Caption("Хадгалах зам",28,314,480);Add(dest,28,349,468,30);dest.ReadOnly=true;dest.BackColor=Color.White;
        save=Btn("Өөрчлөх…",508,344,120);save.BackColor=ink;
        Add(bar,28,402,600,7);status=Caption("Эх файлыг хэвээр хадгална.",28,422,600);
        run=Btn("Шахах",28,470,360);run.Height=46;run.Font=new Font(Font,FontStyle.Bold);AcceptButton=run;
        reveal=Btn("Хавтсыг нээх",402,470,226);reveal.Height=46;reveal.BackColor=ink;reveal.Enabled=false;
        reveal.Click+=delegate{Process.Start(new ProcessStartInfo("explorer.exe","/select,\""+resultPath+"\""){UseShellExecute=true});};
        folder.Click+=delegate{using(var d=new FolderBrowserDialog()){if(d.ShowDialog()==DialogResult.OK)Pick(d.SelectedPath,null);}};
        mode.SelectedIndexChanged+=delegate{ Suggest(); };
        mode.SelectedIndex=0;
        browse.Click+=delegate{using(OpenFileDialog d=new OpenFileDialog()){
            if(d.ShowDialog()==DialogResult.OK) Pick(d.FileName,null);
        }};
        save.Click+=delegate{if(zip && mode.SelectedIndex==1){using(var f=new FolderBrowserDialog()){if(f.ShowDialog()==DialogResult.OK)dest.Text=Path.Combine(f.SelectedPath,Path.GetFileName(dest.Text));}return;}using(SaveFileDialog d=new SaveFileDialog()){
            d.FileName=Path.GetFileName(dest.Text); d.AddExtension=false;
            d.OverwritePrompt=false;
            if(d.ShowDialog()==DialogResult.OK) dest.Text=d.FileName;
        }};
        AllowDrop=true;
        DragEnter+=delegate(object o,DragEventArgs e){if(!busy && e.Data.GetDataPresent(DataFormats.FileDrop))e.Effect=DragDropEffects.Copy;};
        DragDrop+=delegate(object o,DragEventArgs e){
            string[] files=e.Data.GetData(DataFormats.FileDrop) as string[];
            if(!busy && files!=null && files.Length==1 && (File.Exists(files[0])||Directory.Exists(files[0]))) Pick(files[0],null);
            else status.Text="Нэг файл эсвэл хавтас сонгоно уу.";
        };
        FormClosing+=delegate(object o,FormClosingEventArgs e){if(busy)e.Cancel=true;};
        run.Click+=async delegate{await Execute();};
        Shown+=delegate{
            if(test){Environment.ExitCode=1; Pick(args[2],args[1]);if(IsDisposed)return;dest.Text=args[3];run.PerformClick();}
            else if(a.Length==2) Pick(a[1],a[0]);
            else if(a.Length==1) Pick(a[0],null);
        };
    }
    void Pick(string path,string action){
        try{
            directory=Directory.Exists(path); zip=false;
            bool zst=false;
            string full=Path.TrimEndingDirectorySeparator(Path.GetFullPath(path));
            string kind="Хавтас   •   ZIP";
            if(directory){Check(Path.GetPathRoot(full)!=full);}
            else using(var f=File.OpenRead(full))using(var reader=new BinaryReader(f)){
                uint magic=f.Length<4?0u:reader.ReadUInt32();
                zip=magic==0x04034b50||magic==0x06054b50;
                zst=magic==0xfd2fb528;
                kind=(zip?"ZIP архив":zst?"Zstandard архив":"Файл")+"   •   "+SizeText(f.Length);
            }
            source.Text=full; details.Text=kind; reveal.Enabled=false;
            mode.SelectedIndex=(!directory && (action=="--extract" || (action!="--compress" && (zip||zst))))?1:0;
            mode.Enabled=!directory; Suggest();
        }catch(Exception e){source.Clear();dest.Clear();status.Text=e.Message;if(test)Close();}
    }
    void Suggest(){
        bool decode=mode.SelectedIndex==1; limit.Enabled=decode;
        run.Text=decode?"Задлах":"Шахах";
        string input=source.Text;
        if(input=="")return;
        string suffix=zip?".zip":".zst";
        string target=decode?(input.EndsWith(suffix,StringComparison.OrdinalIgnoreCase)?input.Substring(0,input.Length-suffix.Length):input+".out"):input+(directory?".zip":".zst");
        run.Text=decode?(zip?"ZIP задлах":"Zstandard задлах"):(directory?"Хавтас шахах  •  ZIP":"Файл шахах  •  ZST");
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
            if(!File.Exists(input)&&!Directory.Exists(input))throw new Exception("Эх файлаа сонгоно уу.");
            if(File.Exists(output)||Directory.Exists(output))throw new Exception("Энэ нэртэй файл байна. Өөр нэр сонгоно уу.");
            bool decode=mode.SelectedIndex==1;
            long max=new long[]{67108864L,1L<<30,10L<<30,100L<<30,1L<<40}[limit.SelectedIndex];
            string command=(decode?"stream-decompress":"stream-compress")+" \""+input+"\" \""+output+"\""+(decode?" --max-output-bytes "+max:"");
            long bytes=0;bool archive=directory||(decode&&zip);
            busy=true; folder.Enabled=reveal.Enabled=run.Enabled=browse.Enabled=save.Enabled=mode.Enabled=limit.Enabled=false;
            bar.Style=ProgressBarStyle.Marquee; status.Text=decode?"Задалж байна…":"Шахаж байна…";
            await Task.Run(delegate{
                if(archive){bytes=ZipJob(input,output,decode,max);return;}
                using(Process p=Process.Start(new ProcessStartInfo(engine,command){UseShellExecute=false,CreateNoWindow=true,RedirectStandardError=true})){
                    string error=p.StandardError.ReadToEnd();p.WaitForExit();
                    if(p.ExitCode!=0)throw new Exception(error.Contains("exceeds configured")?"Задлах дээд хэмжээг нэмээд дахин оролдоно уу.":"Файлын формат, бүрэн бүтэн байдал болон хадгалах замыг шалгана уу.");
                }
            });
            resultPath=output;reveal.Enabled=true;status.Text="Хадгаллаа   •   "+SizeText(archive?bytes:new FileInfo(output).Length);
            bar.Style=ProgressBarStyle.Blocks;bar.Value=100;
            if(test)Environment.ExitCode=0;
        }catch(Exception e){bar.Style=ProgressBarStyle.Blocks;bar.Value=0;status.Text=e.Message;}
        finally{busy=false;folder.Enabled=run.Enabled=browse.Enabled=save.Enabled=true;mode.Enabled=!directory;limit.Enabled=mode.SelectedIndex==1;if(test)Close();}
    }

    static void Check(bool ok){
        if(!ok)throw new InvalidDataException("ZIP архив гэмтсэн, хэт том эсвэл зөвшөөрөгдөөгүй замтай байна.");
    }
    static string Safe(string root,string raw){
        string name=raw.Replace('/','\\');
        if(name.EndsWith("\\"))name=name.Substring(0,name.Length-1);
        foreach(string part in name.Split('\\')){
            Check(part.Length>0 && !part.EndsWith(".") && !part.EndsWith(" ") && part.IndexOfAny(Path.GetInvalidFileNameChars())<0);
            Check(!System.Text.RegularExpressions.Regex.IsMatch(part,@"^(CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|COM[0-9¹²³]|LPT[0-9¹²³]) *(?:\.|$)",System.Text.RegularExpressions.RegexOptions.IgnoreCase));
        }
        string full=Path.GetFullPath(Path.Combine(root,name));
        Check(full.StartsWith(root+"\\",StringComparison.OrdinalIgnoreCase));
        return full;
    }
    static IEnumerable<string> Walk(string root,int depth){
        Check(depth<100 && (File.GetAttributes(root)&FileAttributes.ReparsePoint)==0);
        foreach(string item in Directory.EnumerateFileSystemEntries(root)){
            FileAttributes attr=File.GetAttributes(item);
            Check((attr&FileAttributes.ReparsePoint)==0);
            yield return item;
            if((attr&FileAttributes.Directory)!=0)foreach(string sub in Walk(item,depth+1))yield return sub;
        }
    }
    static uint[] Table(){
        uint[] t=new uint[256];
        for(uint i=0;i<256;i++){
            uint v=i;
            for(int n=0;n<8;n++)v=(v>>1)^((v&1)==0?0u:0xedb88320u);
            t[i]=v;
        }
        return t;
    }
    static readonly uint[] crc=Table();
    long ZipJob(string input,string output,bool unpack,long max){
        string tmp=Path.Combine(Path.GetDirectoryName(output),".cipher-"+Guid.NewGuid().ToString("N"));
        long total=0; int count=0;
        byte[] buffer=new byte[131072];
        if(!unpack){
            Check(!output.StartsWith(input+"\\",StringComparison.OrdinalIgnoreCase));
            try{
                using(var f=new FileStream(tmp,FileMode.CreateNew,FileAccess.Write))
                using(var z=new ZipArchive(f,ZipArchiveMode.Create)){
                    foreach(string path in Walk(input,0)){
                        Check(++count<=100000 && path!=tmp);
                        string relative=Path.GetRelativePath(input,path).Replace('\\','/');
                        bool directory=Directory.Exists(path);
                        var entry=z.CreateEntry(relative+(directory?"/":""),CompressionLevel.Optimal);
                        if(!directory)using(var src=File.OpenRead(path))using(var dst=entry.Open()){
                            src.CopyTo(dst); total+=src.Position;
                        }
                        Report(count,total);
                    }
                }
                File.Move(tmp,output);
                return new FileInfo(output).Length;
            }finally{if(File.Exists(tmp))File.Delete(tmp);}
        }
        try{
            Directory.CreateDirectory(tmp);
            using(var f=File.OpenRead(input))
            using(var z=new ZipArchive(f,ZipArchiveMode.Read)){
                Check(z.Entries.Count<=100000);
                foreach(var e in z.Entries){
                    string path=Safe(tmp,e.FullName);
                    Check((e.ExternalAttributes&1024)==0 && ((e.ExternalAttributes>>16)&61440)!=40960);
                    if(e.Length>max-total)throw new IOException("Задлах дээд хэмжээг нэмээд дахин оролдоно уу.");
                    if(e.FullName.EndsWith("/")||e.FullName.EndsWith("\\")){
                        Check(e.Length==0);Directory.CreateDirectory(path);
                    }else{
                        Directory.CreateDirectory(Path.GetDirectoryName(path));
                        using(var src=e.Open())using(var dst=new FileStream(path,FileMode.CreateNew,FileAccess.Write)){
                            int n;uint sum=0xffffffffu;
                            while((n=src.Read(buffer,0,buffer.Length))>0){
                                Check(n<=max-total && n<=e.Length-dst.Position);
                                for(int k=0;k<n;k++)sum=(sum>>8)^crc[(sum^buffer[k])&255];
                                dst.Write(buffer,0,n);total+=n;
                            }
                            Check(dst.Position==e.Length && ~sum==e.Crc32);
                        }
                    }
                    Report(++count,total);
                }
            }
            Directory.Move(tmp,output);
            return total;
        }finally{if(Directory.Exists(tmp))Directory.Delete(tmp,true);}
    }
    void Report(int count,long bytes){
        if(count==1||count%100==0)BeginInvoke(new Action(delegate{status.Text=count+" зүйл   •   "+SizeText(bytes);}));
    }
    static string SizeText(long n){
        double size=n;int i=0;while(size>=1024 && i<4){size/=1024;i++;}
        return size.ToString("0.##")+" "+new[]{"B","KiB","MiB","GiB","TiB"}[i];
    }
    [STAThread] static void Main(string[] args){
        Application.EnableVisualStyles(); Application.Run(new Desktop(args));
    }
}