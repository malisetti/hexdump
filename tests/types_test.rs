use hexdump::{DumpConfig, HexLine};

#[test]
fn hex_line_has_expected_fields() {
    let line = HexLine {
        offset: 0,
        bytes: vec![0x48, 0x65],
        ascii: "He".to_string(),
    };
    assert_eq!(line.offset, 0);
    assert_eq!(line.bytes, vec![0x48, 0x65]);
    assert_eq!(line.ascii, "He");
}

#[test]
fn dump_config_has_expected_fields_and_default() {
    let cfg = DumpConfig::default();
    assert_eq!(cfg.bytes_per_line, 16);
    assert!(cfg.ascii_column);
    assert!(!cfg.color);
    assert_eq!(cfg.max_lines, None);

    let cfg = DumpConfig {
        bytes_per_line: 8,
        ascii_column: false,
        color: true,
        max_lines: Some(100),
    };
    assert_eq!(cfg.bytes_per_line, 8);
    assert!(!cfg.ascii_column);
    assert!(cfg.color);
    assert_eq!(cfg.max_lines, Some(100));
}
