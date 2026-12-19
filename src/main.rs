// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-kernel-debian — Debian Trixie kernel meta-info and boot-parameter validator.

use std::env;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-kernel-debian <command> [args]\n\
commands:\n\
  meta                         print suite, meta-package, and default cmdline\n\
  validate-cmdline <params>    reject unsafe or malformed kernel parameters";

const FORBIDDEN_PARAMS: &[&str] = &["init=/bin/sh", "init=/bin/bash", "selinux=0", "apparmor=0"];

fn validate_cmdline(params: &str) -> Result<(), String> {
    for tok in params.split_whitespace() {
        if FORBIDDEN_PARAMS.contains(&tok) {
            return Err(format!("insecure boot parameter rejected: '{tok}'"));
        }
        if tok.contains([';', '|', '`', '$']) {
            return Err(format!("invalid shell metacharacter in parameter '{tok}'"));
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match cmd {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "meta" => {
            println!("suite=trixie");
            println!("package=linux-image-amd64");
            println!("cmdline=quiet splash lockdown=integrity");
            ExitCode::SUCCESS
        }
        "validate-cmdline" => {
            let params = args[1..].join(" ");
            match validate_cmdline(&params) {
                Ok(()) => {
                    println!("valid: {params}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-kernel-debian: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("sigmaos-kernel-debian: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
