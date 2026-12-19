// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_prints_trixie_meta_and_rejects_insecure_cmdline() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-kernel-debian");

    // Act
    let meta = Command::new(bin).arg("meta").output().expect("meta");
    let ok = Command::new(bin)
        .args(["validate-cmdline", "quiet", "splash", "lockdown=integrity"])
        .output()
        .expect("ok");
    let bad = Command::new(bin)
        .args(["validate-cmdline", "init=/bin/sh"])
        .output()
        .expect("bad");

    // Assert
    let out = String::from_utf8_lossy(&meta.stdout);
    assert!(out.contains("suite=trixie"));
    assert!(out.contains("package=linux-image-amd64"));
    assert!(ok.status.success());
    assert!(!bad.status.success());
}
