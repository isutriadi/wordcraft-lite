//! Small, display-independent WordCraft probe for low-memory Linux targets.
//! Only use synthetic inputs. A compressed file limit cannot bound expanded memory.
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

use wordcraft_doc::{Document, StoryRef};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LIMIT: u64 = 2 * 1024 * 1024;

fn load(path: &Path) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    File::open(path)?.take(LIMIT + 1).read_to_end(&mut data)?;
    if data.len() as u64 > LIMIT {
        return Err("probe input exceeds 2 MiB".into());
    }
    Ok(data)
}

fn encode(text: &str) -> Result<Vec<u8>> {
    let doc = Document::from_text(text);
    Ok(wordcraft_docx::write(&doc)?)
}

fn decode(data: &[u8]) -> Result<String> {
    let doc = wordcraft_docx::read(data)?;
    Ok(doc.plain_text(StoryRef::Body))
}

fn save_new(path: &Path, data: &[u8]) -> Result<()> {
    let mut out = File::create_new(path)?;
    out.write_all(data)?;
    out.sync_all()?;
    Ok(())
}

fn memory() {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if line.starts_with("VmHWM:") || line.starts_with("VmRSS:") {
                eprintln!("{line}");
            }
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [mode] if mode == "check" => {
            for count in [1, 100, 1000] {
                let source = "Surat uji 12 – café & biaya < Rp500\n\nLampiran\n".repeat(count);
                let package = encode(&source)?;
                if decode(&package)? != source {
                    return Err("document text changed on reopening".into());
                }
                eprintln!("OK repetitions={count} docx_bytes={}", package.len());
                memory();
            }
        }
        [mode, src, dst] if mode == "export" => {
            let data = load(Path::new(src))?;
            let text = std::str::from_utf8(&data)?;
            save_new(Path::new(dst), &encode(text)?)?;
        }
        [mode, src, dst] if mode == "extract" => {
            let text = decode(&load(Path::new(src))?)?;
            eprintln!("Body text only. Formatting and embedded objects are omitted.");
            save_new(Path::new(dst), text.as_bytes())?;
        }
        _ => return Err("usage: lite_docx check | export IN.txt NEW.docx | extract IN.docx NEW.txt".into()),
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let result = run();
    memory();
    result.map_err(|err| io::Error::other(err.to_string()))
}
