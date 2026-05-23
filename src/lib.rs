#![forbid(unsafe_code)]

/// One formatted line of a hex dump.
pub struct HexLine {
    pub offset: u64,
    pub bytes: Vec<u8>,
    pub ascii: String,
}

/// Configuration for hex dump output.
pub struct DumpConfig {
    pub bytes_per_line: usize,
    pub ascii_column: bool,
    pub color: bool,
    pub max_lines: Option<usize>,
}

impl Default for DumpConfig {
    fn default() -> Self {
        Self {
            bytes_per_line: 16,
            ascii_column: true,
            color: false,
            max_lines: None,
        }
    }
}

fn byte_to_ascii(b: u8) -> char {
    if (0x20..=0x7e).contains(&b) {
        b as char
    } else {
        '.'
    }
}

/// Split `bytes` into hex dump lines according to `cfg`.
pub fn dump_lines(bytes: &[u8], cfg: &DumpConfig) -> Vec<HexLine> {
    let per_line = cfg.bytes_per_line.max(1);
    let mut lines = Vec::new();
    let mut offset: u64 = 0;

    for chunk in bytes.chunks(per_line) {
        let ascii: String = chunk.iter().map(|&b| byte_to_ascii(b)).collect();
        lines.push(HexLine {
            offset,
            bytes: chunk.to_vec(),
            ascii,
        });
        offset += chunk.len() as u64;
    }

    if let Some(max) = cfg.max_lines {
        lines.truncate(max);
    }

    lines
}

const BYTES_PER_LINE: usize = 16;
const HEADER_TEXT: &str = "OFFSET  BYTES  ASCII";

const RESET: &str = "\x1b[0m";
const COLOR_OFFSET: &str = "\x1b[36m";
const COLOR_BYTES: &str = "\x1b[32m";
const COLOR_ASCII: &str = "\x1b[33m";
const COLOR_HEADER: &str = "\x1b[1m";

fn is_header_line(line: &HexLine) -> bool {
    line.bytes.is_empty() && line.ascii.is_empty()
}

fn paint(text: &str, color: &str, enabled: bool) -> String {
    if enabled {
        format!("{color}{text}{RESET}")
    } else {
        text.to_string()
    }
}

fn format_offset(offset: u64, color: bool) -> String {
    paint(&format!("{offset:08x}"), COLOR_OFFSET, color)
}

fn format_bytes(bytes: &[u8], color: bool) -> String {
    let hex: String = bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ");
    let target_width = BYTES_PER_LINE * 3 - 1;
    let padded = if hex.is_empty() {
        String::new()
    } else {
        format!("{hex:<target_width$}")
    };
    paint(&padded, COLOR_BYTES, color)
}

fn format_ascii(ascii: &str, color: bool) -> String {
    paint(ascii, COLOR_ASCII, color)
}

/// Format a single hex dump line, or the column header when `line` has no payload.
pub fn format_line(line: &HexLine, color: bool) -> String {
    if is_header_line(line) {
        return paint(HEADER_TEXT, COLOR_HEADER, color);
    }

    format!(
        "{}  {}  {}",
        format_offset(line.offset, color),
        format_bytes(&line.bytes, color),
        format_ascii(&line.ascii, color)
    )
}

/// Format a header row plus all dump lines.
pub fn format_lines(lines: &[HexLine], color: bool) -> String {
    let mut out = vec![format_line(
        &HexLine {
            offset: 0,
            bytes: vec![],
            ascii: String::new(),
        },
        color,
    )];
    for line in lines {
        out.push(format_line(line, color));
    }
    out.join("\n")
}

/// Whether stdout is a TTY (useful for default color selection).
pub fn stdout_is_tty() -> bool {
    atty::is(atty::Stream::Stdout)
}
