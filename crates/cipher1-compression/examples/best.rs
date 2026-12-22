use cipher1_compression::streaming::{compress_zstd,decompress_zstd,linked_zstd_version};
use std::{env,fs::{self,File},io::{self,Read,Write},path::PathBuf};

struct Compare(File, Vec<u8>);
impl Write for Compare {
    fn write(&mut self, data:&[u8])->io::Result<usize>{
        self.1.resize(data.len(),0);
        self.0.read_exact(&mut self.1)?;
        if self.1!=data {return Err(io::Error::other("verification failed"))}
        Ok(data.len())
    }
    fn flush(&mut self)->io::Result<()>{Ok(())}
}
struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self){let _=fs::remove_file(&self.0);} }
fn main()->io::Result<()> {
    let mut args=env::args_os().skip(1);
    let input=PathBuf::from(args.next().ok_or(io::ErrorKind::InvalidInput)?);
    let output=PathBuf::from(args.next().ok_or(io::ErrorKind::InvalidInput)?);
    if linked_zstd_version()<10600 || !input.is_file() || output.exists(){return Err(io::ErrorKind::InvalidInput.into())}
    let len=fs::metadata(&input)?.len();
    let mut best=None;
    let mut smallest=len;
    for level in [3,16] {
        let path=output.with_file_name(format!(".cipher-{}-{level}.tmp",std::process::id()));
        let file=File::create_new(&path)?;
        let tmp=Temp(path);
        let (writer,stats)=compress_zstd(File::open(&input)?,file,level,0)?;
        writer.sync_all()?;
        drop(writer);
        if stats.output_bytes<smallest {
            smallest=stats.output_bytes;
            best=Some(tmp);
        }
    }
    let Some(tmp)=best else {eprintln!("NO_GAIN");return Err(io::Error::other("already compressed"))};
    let (mut check,stats)=decompress_zstd(File::open(&tmp.0)?,Compare(File::open(&input)?,Vec::new()),len)?;
    if stats.output_bytes!=len || check.0.read(&mut [0])?!=0{return Err(io::Error::other("length mismatch"))}
    fs::hard_link(&tmp.0,output)
}
