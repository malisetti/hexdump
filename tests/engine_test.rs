use hexdump::{dump_lines, DumpConfig};

#[test]
fn dump_lines_17_bytes_with_16_per_line_returns_two_lines() {
    let bytes: Vec<u8> = (0u8..17).collect();
    let cfg = DumpConfig {
        bytes_per_line: 16,
        ..DumpConfig::default()
    };

    let lines = dump_lines(&bytes, &cfg);

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].offset, 0);
    assert_eq!(lines[0].bytes.len(), 16);
    assert_eq!(lines[1].offset, 16);
    assert_eq!(lines[1].bytes.len(), 1);
}

#[test]
fn dump_lines_offsets_increment() {
    let bytes = vec![0u8; 48];
    let cfg = DumpConfig {
        bytes_per_line: 16,
        ..DumpConfig::default()
    };

    let lines = dump_lines(&bytes, &cfg);

    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0].offset, 0);
    assert_eq!(lines[1].offset, 16);
    assert_eq!(lines[2].offset, 32);
}

#[test]
fn dump_lines_ascii_uses_dot_for_non_printable() {
    let bytes = vec![0x41, 0x00, 0x20, 0x7f]; // 'A', NUL, space, DEL
    let cfg = DumpConfig {
        bytes_per_line: 4,
        ..DumpConfig::default()
    };

    let lines = dump_lines(&bytes, &cfg);

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].ascii, "A. .");
}
