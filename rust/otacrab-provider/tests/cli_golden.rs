use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_otacrab-provider");

#[test]
fn help_matches_golden() {
    let out = Command::new(BIN).arg("--help").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    let golden = include_str!("golden/help.txt");
    assert_eq!(stdout, golden, "--help output drifted from golden file");
}

#[test]
fn no_image_source_is_an_error() {
    let out = Command::new(BIN).output().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("required"), "unexpected stderr: {stderr}");
}

#[test]
fn filepath_and_image_list_conflict() {
    let out = Command::new(BIN)
        .args(["-f", "a.ota", "-o", "list.json"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("cannot be used with"),
        "unexpected stderr: {stderr}"
    );
}

#[test]
fn parses_python_matter_server_invocation() {
    let out = Command::new(BIN)
        .args([
            "--passcode",
            "20202021",
            "--discriminator",
            "3840",
            "--secured-device-port",
            "0",
            "--KVS",
            "/tmp/chip_kvs_ota_provider_1",
            "--filepath",
            "/tmp/firmware.ota",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "python-matter-server invocation failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn parses_full_flag_set() {
    let out = Command::new(BIN)
        .args([
            "-f",
            "fw.ota",
            "-a",
            "awaitNextAction",
            "-c",
            "-i",
            "bdx://abc",
            "-p",
            "30",
            "-q",
            "busy",
            "-t",
            "10",
            "-u",
            "deferred",
            "-x",
            "2",
            "-y",
            "1",
            "-P",
            "500",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
}
