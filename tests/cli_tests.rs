use std::fs::{self, File};
use std::io::Write;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_cli_pack_unpack_lifecycle() {
    let tmp_dir = tempdir().unwrap();
    let source_dir = tmp_dir.path().join("data");
    fs::create_dir(&source_dir).unwrap();
    let mut file = File::create(source_dir.join("test.txt")).unwrap();
    writeln!(file, "Hello CLI Lifecycle").unwrap();

    let original_cwd = std::env::current_dir().unwrap();
    std::env::set_current_dir(tmp_dir.path()).unwrap();

    let status = Command::new(env!("CARGO_BIN_EXE_eaf-cli"))
        .arg("p")
        .arg("-i")
        .arg("data")
        .status()
        .expect("Failed to execute CLI pack");
    assert!(status.success());

    let default_archive = tmp_dir.path().join("data.eaf");
    assert!(default_archive.exists());

    let extract_dir = tmp_dir.path().join("extracted");
    fs::create_dir(&extract_dir).unwrap();
    std::env::set_current_dir(&extract_dir).unwrap();

    let status = Command::new(env!("CARGO_BIN_EXE_eaf-cli"))
        .arg("u")
        .arg("-i")
        .arg(&default_archive)
        .status()
        .expect("Failed to execute CLI unpack");
    assert!(status.success());

    std::env::set_current_dir(original_cwd).unwrap();

    let extracted_file = extract_dir.join("data").join("test.txt");
    assert!(extracted_file.exists());
    assert_eq!(
        fs::read_to_string(extracted_file).unwrap(),
        "Hello CLI Lifecycle\n"
    );
}

#[test]
fn test_cli_extract_single() {
    let tmp_dir = tempdir().unwrap();
    let source_dir = tmp_dir.path().join("data");
    fs::create_dir(&source_dir).unwrap();
    let mut file = File::create(source_dir.join("single.txt")).unwrap();
    writeln!(file, "CLI Single Extract").unwrap();

    let archive_path = tmp_dir.path().join("single.eaf");

    // Pack
    Command::new(env!("CARGO_BIN_EXE_eaf-cli"))
        .arg("pack")
        .arg("-i")
        .arg(&source_dir)
        .arg("-o")
        .arg(&archive_path)
        .status()
        .unwrap();

    // List to get ID (parsing output)
    let output = Command::new(env!("CARGO_BIN_EXE_eaf-cli"))
        .arg("l")
        .arg("-i")
        .arg(&archive_path)
        .output()
        .expect("Failed to execute CLI list");

    let stdout = String::from_utf8_lossy(&output.stdout);
    // Find line with 'single.txt' and get the first column
    let line = stdout
        .lines()
        .find(|l| l.contains("single.txt"))
        .expect("single.txt not found in list");
    let id_str = line.split_whitespace().next().expect("ID not found");

    // Extract single
    let extract_dir = tmp_dir.path().join("extracted_single");
    fs::create_dir(&extract_dir).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_eaf-cli"))
        .arg("u")
        .arg("-i")
        .arg(&archive_path)
        .arg("-o")
        .arg(&extract_dir)
        .arg("--file")
        .arg(id_str)
        .status()
        .expect("Failed to execute CLI extract single");
    assert!(status.success());

    let extracted_file = extract_dir.join("single.txt");
    assert!(extracted_file.exists());
    assert_eq!(
        fs::read_to_string(extracted_file).unwrap(),
        "CLI Single Extract\n"
    );
}
