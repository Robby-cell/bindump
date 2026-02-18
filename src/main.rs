use std::{
    fs,
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
};

use anyhow::Result;
use clap::Parser;

const fn byte_to_bits(byte: u8) -> [u8; 8] {
    let mut out = [0u8; 8];
    let mut i = 0;

    while i < 8 {
        out[i] = if (byte & (1 << (7 - i))) != 0 {
            b'1'
        } else {
            b'0'
        };
        i += 1;
    }

    out
}

const fn generate_lut() -> [[u8; 8]; 256] {
    let mut table = [[0u8; 8]; 256];
    let mut i = 0;

    while i < 256 {
        table[i] = byte_to_bits(i as u8);
        i += 1;
    }

    table
}

const LUT: [[u8; 8]; 256] = generate_lut();

#[derive(Parser)]
struct App {
    /// File to dump as binary
    file: PathBuf,
}

impl App {
    fn run(self) -> Result<()> {
        let mut r = BufReader::new(fs::File::open(self.file)?);

        let mut stdout = BufWriter::new(std::io::stdout());

        let mut buf = [0u8; 8192];
        let mut out = vec![0u8; 8192 * 8];

        loop {
            let bytes = r.read(&mut buf)?;
            if bytes == 0 {
                break;
            }

            for (i, &b) in buf[..bytes].iter().enumerate() {
                let start = i * 8;
                out[start..start + 8].copy_from_slice(&LUT[b as usize]);
            }

            stdout.write_all(&out[..bytes * 8])?;
        }
        stdout.flush()?;

        Ok(())
    }
}

fn main() -> Result<()> {
    let app = App::parse();

    app.run()?;

    Ok(())
}
