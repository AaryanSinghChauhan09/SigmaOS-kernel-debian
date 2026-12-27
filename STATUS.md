# SigmaOS-kernel-debian — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-kernel-debian` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Debian Trixie kernel meta-component for SigmaOS. Tracks linux-image-amd64 and validates boot parameters.
- **Working State:** **Implemented (Tests Passing)**
- **Component Metadata:** Name `sigmaos-kernel-debian` · Version `6.1.0-1-amd64` · Kind `kernel` · Category `sigmaos`
- **Declared Maturity:** `Stable` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 7 tests green; CLI e2e verified (demo/params/plan/modules/conf/packages; validate-cmdline rejects init=/bin/sh and metacharacters); cargo clippy -D warnings clean
- **Next Milestone:** kernel flavor variants (backports/rt), dracut backend, live patching, secure-boot shim signing
- **Primary Language & Build:** `Rust` (`Cargo.toml`, `#![forbid(unsafe_code)]`)
- **Codebase Footprint:** 3 source file(s) (`src/lib.rs`, `src/main.rs`, `src/profile.rs`), 1 integration test file (`tests/cli.rs`), Unit/Inline Tests: Yes
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-debian.git` · Last Commit: `7513eb0 (2026-12-07) docs: fix AGENTS.md — meta-component has no Rust code (was cargo template)` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** kernel
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (0, 0 unresolved):**
- None declared (`depends_on = []`).

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Run `bash -n` on every shell script and enforce `set -euo pipefail`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Bootloader, Kernel & Hardware Abstraction)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** systemd-boot & GRUB2 (boot slot & loader contracts); RAUC & Mender (atomic A/B rootfs & rollback counters); Redox OS & TockOS (safe-Rust OS/driver isolation).

- Enforce atomic state transitions (write-temp + fsync + rename) for boot slot metadata, BCD/BLS entries, and rollback counters.
- Never panic or unwrap on hardware/firmware/ACPI/PCI probe inputs; return explicit typed errors and degrade gracefully.
- Keep `#![forbid(unsafe_code)]` wherever possible; if hardware MMIO/FFI is ever required in isolated crates, document safety invariants.
- Include deterministic failure-path tests simulating power loss, corrupted slot headers, and automatic rollback.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [x] Add AAA + FIRST unit and failure-path tests so working state advances to `Implemented & Tested`.
- [ ] Deliver declared next milestone: Integration with system profile.

### 4.2 Architecture & Feature Roadmap (Bootloader, Kernel & Hardware Abstraction)

1. Harden atomic boot-slot/state persistence with fsync barriers, checksummed headers, and deterministic rollback counters (RAUC/systemd-boot pattern).
2. Add QEMU/OVMF hardware-in-the-loop and fault-injection tests covering corrupted metadata and partial-write recovery.
3. Integrate cleanly with `SigmaOS-system` and `SigmaOS-ISO` boot profiles for end-to-end verified boot.

## Debian-Edition Readiness

- [ ] Align with how the Debian edition actually ships kernels: d-i installs
      `linux-image-6.12-amd64` from the pinned trixie snapshot; any fallback
      path must use Debian kernel packaging (`/boot/vmlinuz-*` +
      initramfs-tools), not a foreign layout.
- [ ] Boot-parameter defaults must match the live image's
      `bootappend-live` line in `SigmaOS-ISO/iso/debian-live`.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Stable`
- **Next milestone:** Integration with system profile
- **Test evidence:** Component builds and functions correctly
- Declared next milestone: Integration with system profile
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
