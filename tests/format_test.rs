use hexdump::{format_line, format_lines, HexLine};

fn header_line() -> HexLine {
    HexLine {
        offset: 0,
        bytes: vec![],
        ascii: String::new(),
    }
}

#[test]
fn format_line_header_no_color() {
    let out = format_line(&header_line(), false);
    assert_eq!(out, "OFFSET  BYTES  ASCII");
    assert!(!out.contains("\x1b["));
}

#[test]
fn format_line_header_with_color() {
    let out = format_line(&header_line(), true);
    assert!(out.contains("OFFSET"));
    assert!(out.contains("BYTES"));
    assert!(out.contains("ASCII"));
    assert!(out.contains("\x1b["));
}

#[test]
fn format_line_data_no_color() {
    let line = HexLine {
        offset: 0,
        bytes: vec![0x48, 0x65],
        ascii: "He".to_string(),
    };
    let out = format_line(&line, false);
    assert!(out.contains("00000000"));
    assert!(out.contains("48 65"));
    assert!(out.contains("He"));
    assert!(!out.contains("\x1b["));
}

#[test]
fn format_line_data_with_color() {
    let line = HexLine {
        offset: 16,
        bytes: vec![0x41],
        ascii: "A".to_string(),
    };
    let out = format_line(&line, true);
    assert!(out.contains("\x1b["));
    assert!(!out.contains("\x1b[\x1b["));
}

#[test]
fn format_lines_includes_header_and_data() {
    let lines = vec![HexLine {
        offset: 0,
        bytes: vec![0x41],
        ascii: "A".to_string(),
    }];
    let plain = format_lines(&lines, false);
    assert!(plain.starts_with("OFFSET  BYTES  ASCII"));
    assert!(plain.contains("00000000"));
    assert!(plain.contains("41"));
    assert!(plain.contains("A"));
    assert!(!plain.contains("\x1b["));

    let colored = format_lines(&lines, true);
    assert!(colored.contains("\x1b["));
}
