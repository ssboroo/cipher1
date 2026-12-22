using System.Collections.Generic;
using System.IO.Compression;
using System;
using System.IO;
using System.Drawing;
using System.Diagnostics;
using System.Windows.Forms;
using System.Threading.Tasks;

class Desktop : Form {
    bool mp4;
    const string pref=@"HKEY_CURRENT_USER\Software\Cipher1Desktop";
    static int lang=0;
    static string[][] words=new string[][]{"CIPHER-1  •  Файл шахах, задлах|Үйлдэл|Задлах дээд хэмжээ|Шахах|Задлах|Файл эсвэл хавтсаа энд чирж оруулна уу|Файл сонгох|Хавтас сонгох|Хадгалах зам|Өөрчлөх…|Эх файлыг хэвээр хадгална.|Хавтсыг нээх|Нэг файл эсвэл хавтас сонгоно уу.|Хавтас   •   ZIP|ZIP архив|Zstandard архив|Файл|ZIP задлах|Zstandard задлах|Хавтас шахах  •  ZIP|Файл шахах  •  ZST|Эх файлаа сонгоно уу.|Энэ нэртэй файл байна. Өөр нэр сонгоно уу.|Задалж байна…|Шахаж байна…|Задлах дээд хэмжээг нэмээд дахин оролдоно уу.|Файлын формат, бүрэн бүтэн байдал болон хадгалах замыг шалгана уу.|Хадгаллаа   •   |ZIP архив гэмтсэн, хэт том эсвэл зөвшөөрөгдөөгүй замтай байна.| зүйл   •   |MP4 алдагдалгүй шахах|Хэмжээ багассангүй. Архив хадгалаагүй.|Хоёр түвшнээр шахаж, байт бүрийг шалгаж байна…|Чанар алдахгүй. Тоглуулахын өмнө задална.".Split('|'),
"CIPHER-1 Desktop|Action|Extraction limit|Compress|Extract|Drop a file or folder here|Choose file|Choose folder|Destination|Change…|Your original is preserved.|Show in folder|Select one file or folder.|Folder   •   ZIP|ZIP archive|Zstandard archive|File|Extract ZIP|Extract Zstandard|Compress folder   •   ZIP|Compress file   •   ZST|Select a source.|Destination exists. Choose another name.|Extracting…|Compressing…|Raise the extraction limit and try again.|Check the format, data integrity and output path.|Saved   •   |ZIP is damaged, too large or contains an unsafe path.| items   •   |Lossless MP4 archive|Already compressed. No smaller archive was saved.|Comparing two compression levels and verifying every byte…|Lossless archive. Extract before playback.".Split('|'),
"CIPHER-1 Desktop|Действие|Лимит распаковки|Сжать|Распаковать|Перетащите файл или папку сюда|Выбрать файл|Выбрать папку|Сохранить в|Изменить…|Оригинал сохранится.|Показать в папке|Выберите файл или папку.|Папка   •   ZIP|Архив ZIP|Архив Zstandard|Файл|Распаковать ZIP|Распаковать Zstandard|Сжать папку   •   ZIP|Сжать файл   •   ZST|Выберите файл.|Файл существует. Измените имя.|Распаковка…|Сжатие…|Увеличьте лимит распаковки.|Проверьте формат, данные и путь.|Сохранено   •   |Повреждённый, большой или небезопасный ZIP.| объектов   •   |MP4 без потерь|Уменьшить размер не удалось. Архив не сохранён.|Сравнение уровней сжатия и проверка данных…|Для просмотра распакуйте архив.".Split('|'),
"CIPHER-1 Desktop|操作|解压上限|压缩|解压|拖入文件或文件夹|选择文件|选择文件夹|保存位置|更改…|保留原始文件。|打开所在文件夹|请选一个文件或文件夹。|文件夹   •   ZIP|ZIP 压缩包|Zstandard 压缩包|文件|解压 ZIP|解压 Zstandard|压缩文件夹   •   ZIP|压缩文件   •   ZST|请选择文件。|目标已存在，请更名。|正在解压…|正在压缩…|请提高解压上限。|请检查文件格式、完整性和路径。|已保存   •   |ZIP 损坏、过大或路径不安全。| 项   •   |无损压缩 MP4|无法进一步减小文件，未保存压缩包。|正在比较两种压缩级别并逐字节验证…|无损归档，播放前请先解压。".Split('|'),
"CIPHER-1 Desktop|操作|展開上限|圧縮|展開|ファイルまたはフォルダーをドロップ|ファイルを選択|フォルダーを選択|保存先|変更…|元のファイルを保持します。|フォルダーを開く|1つ選んでください。|フォルダー   •   ZIP|ZIP アーカイブ|Zstandard アーカイブ|ファイル|ZIP を展開|Zstandard を展開|フォルダーを圧縮   •   ZIP|ファイルを圧縮   •   ZST|元ファイルを選択してください。|同名のファイルがあります。|展開中…|圧縮中…|展開上限を増やしてください。|形式、データ、保存先を確認してください。|保存済み   •   |ZIP が破損、大きすぎる、または危険なパスです。| 件   •   |MP4 可逆圧縮|小さくならないため保存しませんでした。|圧縮率を比較し、全バイトを検証中…|再生の前に展開してください。".Split('|'),
"CIPHER-1 Desktop|작업|압축 해제 한도|압축|압축 해제|파일 또는 폴더를 여기에 놓으세요|파일 선택|폴더 선택|저장 위치|변경…|원본을 유지합니다.|폴더 열기|파일이나 폴더 하나를 선택하세요.|폴더   •   ZIP|ZIP 압축 파일|Zstandard 압축 파일|파일|ZIP 풀기|Zstandard 풀기|폴더 압축   •   ZIP|파일 압축   •   ZST|파일을 선택하세요.|다른 이름을 선택하세요.|압축 해제 중…|압축 중…|압축 해제 한도를 늘리세요.|파일 형식과 저장 경로를 확인하세요.|저장됨   •   |ZIP 손상, 크기 초과 또는 안전하지 않은 경로입니다.|개   •   |MP4 무손실 압축|크기가 줄지 않아 저장하지 않았습니다.|두 압축 수준을 비교하고 모든 바이트를 확인하는 중…|재생 전에 압축을 해제하세요.".Split('|')};
    static string L(int i){return words[lang][i];}
    ComboBox language=new ComboBox();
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
        Text=L(0);
        Font=new Font("Segoe UI",10); ForeColor=ink; BackColor=Color.FromArgb(241,245,250);
        AutoScaleMode=AutoScaleMode.Dpi; ClientSize=new Size(656,544);
        FormBorderStyle=FormBorderStyle.FixedSingle; MaximizeBox=false; StartPosition=FormStartPosition.CenterScreen;
        Label title=Caption("CIPHER-1",28,21,300); title.Font=new Font("Segoe UI",16,FontStyle.Bold);
        title.Height=37; title.ForeColor=blue;
        language.DropDownStyle=ComboBoxStyle.DropDownList;
        language.Items.AddRange(new string[]{"Монгол","English","Русский","中文","日本語","한국어"});
        Add(language,423,25,205,32);language.SelectedIndex=lang;
        language.SelectedIndexChanged+=delegate{
            if(busy)return;
            try{
                Microsoft.Win32.Registry.SetValue(pref,"Language",language.SelectedIndex.ToString());
                Application.Restart();
            }catch(Exception ex){status.Text=ex.Message;}
        };
        Caption(L(1),28,78,220); Caption(L(2),348,78,255);
        mode.DropDownStyle=limit.DropDownStyle=ComboBoxStyle.DropDownList;
        mode.Items.AddRange(new string[]{L(3),L(4)});
        limit.Items.AddRange(new string[]{"64 MiB","1 GiB","10 GiB","100 GiB","1 TiB"});
        Add(mode,28,108,286,32); Add(limit,348,108,280,32); limit.SelectedIndex=1;
        Panel card=Add(new Panel{BackColor=Color.White},28,156,600,143);
        card.SendToBack();
        details=Caption(L(5),44,167,558);
        details.ForeColor=blue;details.Font=new Font(Font,FontStyle.Bold);
        Add(source,44,201,566,32); source.ReadOnly=true;source.BackColor=Color.White; source.BorderStyle=BorderStyle.None;
        browse=Btn(L(6),44,244,270);
        folder=Btn(L(7),328,244,282);
        folder.BackColor=ink;
        Caption(L(8),28,314,480);Add(dest,28,349,468,30);dest.ReadOnly=true;dest.BackColor=Color.White;
        save=Btn(L(9),508,344,120);save.BackColor=ink;
        Add(bar,28,402,600,7);status=Caption(L(10),28,422,600);
        run=Btn(L(3),28,470,360);run.Height=46;run.Font=new Font(Font,FontStyle.Bold);AcceptButton=run;
        reveal=Btn(L(11),402,470,226);reveal.Height=46;reveal.BackColor=ink;reveal.Enabled=false;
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
            else status.Text=L(12);
        };
        FormClosing+=delegate(object o,FormClosingEventArgs e){if(busy)e.Cancel=true;};
        run.Click+=async delegate{await Execute();};
        Shown+=delegate{
            if(test){Environment.ExitCode=1;
                if(Environment.GetEnvironmentVariable("CIPHER_TEST_LANGUAGE")!=null && Environment.GetEnvironmentVariable("CIPHER_TEST_LANGUAGE")!=lang.ToString()){Close();return;}
                for(int k=0;k<6;k++)if(words[k].Length!=34){Close();return;} Pick(args[2],args[1]);if(IsDisposed)return;dest.Text=args[3];run.PerformClick();}
            else if(a.Length==2) Pick(a[1],a[0]);
            else if(a.Length==1) Pick(a[0],null);
        };
    }
    void Pick(string path,string action){
        try{
            directory=Directory.Exists(path); zip=false;mp4=false;
            bool zst=false;
            string full=Path.TrimEndingDirectorySeparator(Path.GetFullPath(path));
            string kind=L(13);
            if(directory){Check(Path.GetPathRoot(full)!=full);}
            else using(var f=File.OpenRead(full))using(var reader=new BinaryReader(f)){
                uint magic=f.Length<4?0u:reader.ReadUInt32();
                zip=magic==0x04034b50||magic==0x06054b50;
                zst=magic==0xfd2fb528;
                mp4=!zip&&!zst&&f.Length>=12&&reader.ReadUInt32()==0x70797466&&full.EndsWith(".mp4",StringComparison.OrdinalIgnoreCase);
                kind=(mp4?"MP4":zip?L(14):zst?L(15):L(16))+"   •   "+SizeText(f.Length);
            }
            source.Text=full; details.Text=kind; reveal.Enabled=false;
            mode.SelectedIndex=(!directory && (action=="--extract" || (action!="--compress" && (zip||zst))))?1:0;
            mode.Enabled=!directory; Suggest();
        }catch(Exception e){source.Clear();dest.Clear();status.Text=e.Message;if(test)Close();}
    }
    void Suggest(){
        bool decode=mode.SelectedIndex==1; limit.Enabled=decode;
        run.Text=decode?L(4):L(3);
        string input=source.Text;
        if(input=="")return;
        string suffix=zip?".zip":".zst";
        string target=decode?(input.EndsWith(suffix,StringComparison.OrdinalIgnoreCase)?input.Substring(0,input.Length-suffix.Length):input+".out"):input+(directory?".zip":".zst");
        run.Text=decode?(zip?L(17):L(18)):(directory?L(19):L(20));
        if(String.IsNullOrEmpty(Path.GetFileName(target)))target=input+".out";
        if(mp4&&!decode)run.Text=L(30);
        string name=target;
        for(int i=1; File.Exists(name)||Directory.Exists(name);i++)
            name=Path.Combine(Path.GetDirectoryName(target),Path.GetFileNameWithoutExtension(target)+" ("+i+")"+Path.GetExtension(target));
        dest.Text=name; status.Text=mp4&&!decode?L(33):L(10);bar.Value=0;
    }
    async Task Execute(){
        if(busy)return;
        try{
            string input=source.Text,output=dest.Text;
            if(!File.Exists(input)&&!Directory.Exists(input))throw new Exception(L(21));
            if(File.Exists(output)||Directory.Exists(output))throw new Exception(L(22));
            bool decode=mode.SelectedIndex==1;
            long max=new long[]{67108864L,1L<<30,10L<<30,100L<<30,1L<<40}[limit.SelectedIndex];
            string command=(decode?"stream-decompress":"stream-compress")+" \""+input+"\" \""+output+"\""+(decode?" --max-output-bytes "+max:"");
            long bytes=0;bool archive=directory||(decode&&zip);
            bool video=mp4&&!decode;
            if(video)command="\""+input+"\" \""+output+"\"";
            busy=true; language.Enabled=folder.Enabled=reveal.Enabled=run.Enabled=browse.Enabled=save.Enabled=mode.Enabled=limit.Enabled=false;
            bar.Style=ProgressBarStyle.Marquee; status.Text=video?L(32):decode?L(23):L(24);
            await Task.Run(delegate{
                if(archive){bytes=ZipJob(input,output,decode,max);return;}
                using(Process p=Process.Start(new ProcessStartInfo(video?Path.Combine(AppContext.BaseDirectory,"best.exe"):engine,command){UseShellExecute=false,CreateNoWindow=true,RedirectStandardError=true})){
                    string error=p.StandardError.ReadToEnd();p.WaitForExit();
                    if(error.Contains("NO_GAIN"))throw new Exception(L(31));
                    if(p.ExitCode!=0)throw new Exception(error.Contains("exceeds configured")?L(25):L(26));
                }
            });
            resultPath=output;reveal.Enabled=true;status.Text=L(27)+SizeText(archive?bytes:new FileInfo(output).Length);
            bar.Style=ProgressBarStyle.Blocks;bar.Value=100;
            if(test)Environment.ExitCode=0;
        }catch(Exception e){bar.Style=ProgressBarStyle.Blocks;bar.Value=0;status.Text=e.Message;}
        finally{busy=false;language.Enabled=folder.Enabled=run.Enabled=browse.Enabled=save.Enabled=true;mode.Enabled=!directory;limit.Enabled=mode.SelectedIndex==1;if(test)Close();}
    }

    static void Check(bool ok){
        if(!ok)throw new InvalidDataException(L(28));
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
                    if(e.Length>max-total)throw new IOException(L(25));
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
        if(count==1||count%100==0)BeginInvoke(new Action(delegate{status.Text=count+L(29)+SizeText(bytes);}));
    }
    static string SizeText(long n){
        double size=n;int i=0;while(size>=1024 && i<4){size/=1024;i++;}
        return size.ToString("0.##")+" "+new[]{"B","KiB","MiB","GiB","TiB"}[i];
    }
    [STAThread] static void Main(string[] args){
        try{int selected;if(int.TryParse(Convert.ToString(Microsoft.Win32.Registry.GetValue(pref,"Language","0")),out selected)&&selected>=0&&selected<6)lang=selected;}catch{}
        Application.EnableVisualStyles(); Application.Run(new Desktop(args));
    }
}