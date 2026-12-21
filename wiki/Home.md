# SigmaOS-kernel-debian

Debian kernel meta‑component for SigmaOS. Installs linux-image-6.1.0-aml64 from the Debian repos and applies the distro‑specific boot‑parameters.

## Overview

`SigmaOS-kernel-debian` — Debian Trixie kernel meta-component for SigmaOS. Tracks linux-image-amd64 and validates boot parameters. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
