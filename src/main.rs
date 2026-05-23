use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use atty::Stream;
use clap::Parser;
use hexdump::{dump_lines, format_lines, DumpConfig};

#[derive(Parser)]
#[command(name = "hexdump", about = "Hex dump a file")]
struct Cli {
    /// Path to the file to dump
    path: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let bytes = fs::read(&cli.path)?;
    let cfg = DumpConfig::default();
    let lines = dump_lines(&bytes, &cfg);
    let color = atty::is(Stream::Stdout);
    let formatted = format_lines(&lines, color);
    let mut dump_lines_iter = formatted.lines();
    dump_lines_iter.next(); // skip column header row
    let mut stdout = io::stdout().lock();
    for line in dump_lines_iter {
        writeln!(stdout, "{line}")?;
    }
    Ok(())
}
