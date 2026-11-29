# SigmaOS-kernel-debian

debian-inspired Linux kernel configuration for SigmaOS.

## Overview

Provides a comprehensive kernel configuration optimized for debian-based systems. Includes security hardening, performance tuning, and debian-specific optimizations.

## Features

- **Security hardening**: KASAN, FORTIFY_SOURCE, STACKPROTECTOR, RANDOMIZE_BASE
- **Performance tuning**: PREEMPT_DYNAMIC, CPU_FREQ governors, SLUB allocator
- **Filesystem support**: BTRFS, EXT4, XFS, ZFS
- **Hardware support**: GPU drivers, network drivers, storage controllers
- **debian optimizations**: Distro-specific kernel parameters

## Configuration

The kernel configuration is in `config` file. Boot parameters are in `kernel.params`.

## Build

```bash
make defconfig
./scripts/config --file config --enable CONFIG_VIRTIO
make -j$(nproc)
make modules_install install
```

## See Also

- [SigmaOS-kernel-generic](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-generic) — Generic kernel
- [SigmaOS-sigma-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-kernel) — Core kernel implementation
- [SigmaOS-initramfs](https://github.com/AaryanSinghChauhan09/SigmaOS-initramfs) — Initramfs builder
