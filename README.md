# SigmaOS-kernel-debian

Debian-track kernel profile for SigmaOS — ships a fragment `.config`
(based on the Linux 6.6.x Debian x86_64 config), a default
`kernel.params` cmdline, and a small CLI that prints suite metadata
and validates boot parameters.

- **Category:** Boot / Kernel
- **Language:** Rust

## Contents

- `config` — kernel fragment config (64-bit x86_64, SMP,
  `PREEMPT_DYNAMIC`, HZ=1000, BTRFS/EXT4/XFS, hardware drivers)
- `kernel.params` — default cmdline
  (`root=UUID=__ROOT_UUID__ ro quiet splash` — UUID filled by the
  installer)
- `sigmaos-kernel-debian` — validator binary

## CLI

```
sigmaos-kernel-debian meta                     # suite/meta-pkg/default cmdline
sigmaos-kernel-debian validate-cmdline <params>  # reject unsafe params
```

`validate-cmdline` rejects shell metacharacters and a forbidden list:
`init=/bin/sh`, `init=/bin/bash`, `selinux=0`, `apparmor=0` — these
would weaken the integrity posture the Debian track relies on.

This is **not** a kernel build tree — the config is consumed by
[SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel)
/ [SigmaOS-kernel-image](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-image)
and the ISO build.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: Integration with system profile
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-initramfs](https://github.com/AaryanSinghChauhan09/SigmaOS-initramfs) — initramfs builder
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
