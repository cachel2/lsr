use std::fs;
use std::io::{self, BufWriter, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(".")? {
        let entry = entry?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort_unstable();
    for name in &names {
        write!(writer, "{} ", name)?;
    }
    writeln!(writer)?;
    writer.flush()?;
    Ok(())
}
