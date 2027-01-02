# SigmaOS-kernel-debian

Debian Trixie kernel meta-component: apt package plan, initramfs-tools modules, kernel cmdline + boot-param validator

**Status:** Beta · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `kernel`, `debian-kernel-profile`, `initramfs-plan`, `kernel-cmdline`, `cmdline-validator`
- **Depends on:** none declared
- **Test evidence:** `7 tests green; CLI e2e verified (demo/params/plan/modules/conf/packages, validate-cmdline rejects init=/bin/sh)`
- **Next milestone:** kernel flavor variants (backports/rt), dracut backend, live patching, secure-boot shim signing

## Modules

- `profile`

## Overview

Debian Trixie kernel meta-component — apt package plan, initramfs-tools
modules, kernel command line, and a boot-parameter security validator.
Debian member of the `SigmaOS-kernel-<distro>` variant family.

- **Category:** Boot / Kernel
- **Language:** Rust
- **Provides:** kernel, debian-kernel-profile, initramfs-plan, kernel-cmdline, cmdline-validator

## What it does

- **`DEBIAN_KERNEL_PACKAGES`** — ordered `apt-get install` set:
  `linux-image-amd64 linux-headers-amd64 linux-image-amd64-dbg
  initramfs-tools initramfs-tools-core grub-pc grub-efi-amd64
  linux-firmware`.
- **`INITRAMFS_MODULES`** — `/etc/initramfs-tools/modules` entries
  (storage essentials: sd_mod/sr_mod/usb_storage/uas/nvme/ahci/mmc/
  virtio/btrfs/ext4/xfs/zstd…).
- **`KernelParams`** — root spec + **`ro` default** (Debian
  convention) + `DEFAULT_EXTRA` (`quiet splash lockdown=integrity`,
  Secure Boot posture); `--no-defaults`/`--extra` overrides;
  whitespace rejected.
- **`install_plan`** — ordered `InstallStep`s: apt install →
  initramfs modules write → `update-initramfs -u -k all` →
  `update-grub` → bootloader cmdline.
- **`validate_cmdline`** — rejects `init=/bin/sh`, `init=/bin/bash`,
  `selinux=0`, `apparmor=0` and shell metacharacters (`; | ` $`).

## CLI

```sh
sigmaos-kernel-debian meta
sigmaos-kernel-debian validate-cmdline 'quiet splash lockdown=integrity'
sigmaos-kernel-debian params 'UUID=1234-ABCD' --extra foo=bar
sigmaos-kernel-debian plan 'UUID=x' --rw
sigmaos-kernel-debian modules|conf|packages|demo
```

## Contents

- `config/` — kernel fragment config (64-bit x86_64, SMP,
  `PREEMPT_DYNAMIC`, HZ=1000, BTRFS/EXT4/XFS, hardware drivers)
- `kernel.params` — default cmdline template
- `src/profile.rs` — package/module/params/plan model
- `src/main.rs` — CLI

## Honest limits

Plan/config *generation* only — does not run apt, update-initramfs,
or update-grub. Replaces the thin meta+validator CLI with the full
profile model used by `SigmaOS-kernel-ubuntu`/`SigmaOS-kernel-arch`.

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — system profiles
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-debian)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
