# QbitOS

QbitOS is an independent, general-purpose operating system project built from the ground up, beginning with a custom kernel written in Rust.

## Vision

Build a reliable, secure, and extensible operating system for everyday computing on desktops, laptops, and workstations.

## Initial engineering targets

- **Kernel language:** Rust (`no_std` for kernel code)
- **Initial CPU architecture:** x86_64
- **Firmware interface:** UEFI
- **Development and testing:** QEMU
- **Version control:** Git and GitHub

These are initial project decisions, not claims of existing hardware support.

## Development principles

1. Build in small, verifiable milestones.
2. Prefer correctness, safety, and clear interfaces over premature complexity.
3. Test in an emulator before considering real hardware.
4. Document architectural decisions and known limitations.
5. Do not claim a subsystem works until it has been implemented and tested.

## Project status

QbitOS is at the foundation stage. This repository currently contains project documentation; kernel implementation has not yet begun.

- [Architecture](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)

## License

No license has been selected yet. Until one is chosen, all rights are reserved by default; do not assume this repository grants permission to reuse its contents.
