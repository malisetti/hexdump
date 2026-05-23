use std::fs;
use std::io::Write;
use std::process::Command;

#[test]
fn cli_dumps_32_byte_file_with_two_lines() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("sample.bin");
    let mut file = fs::File::create(&path).expect("create temp file");
    let bytes: Vec<u8> = (0u8..32).collect();
    file.write_all(&bytes).expect("write temp file");
    drop(file);

    let bin = env!("CARGO_BIN_EXE_hexdump");
    let output = Command::new(bin)
        .arg(&path)
        .output()
        .expect("run hexdump binary");

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout.lines().count(),
        2,
        "expected 2 dump lines, got:\n{stdout}"
    );
}
