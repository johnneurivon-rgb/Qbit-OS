# QbitOS Roadmap

Milestones are complete only when implemented and verified.

## Mission 001 — Foundation
- [x] Select project name and general-purpose direction.
- [x] Select Rust and initial x86_64/UEFI/QEMU targets.
- [x] Establish initial project documentation.
- [ ] Configure Rust and QEMU development environment.
- [ ] Establish the kernel crate and reproducible build instructions.
- [ ] Boot a minimal QbitOS kernel in QEMU.
- [ ] Display a verified early-boot message.

**Acceptance:** A documented command builds the kernel and launches it in QEMU; emulator output confirms the QbitOS kernel entry point ran.

## Mission 002 — Kernel diagnostics and CPU foundation
Serial output, panic handling, CPU initialization, interrupt setup, and exception reporting.

## Mission 003 — Memory management
Physical memory map, frame allocation, virtual memory, page tables, and heap allocation where needed.

## Mission 004 — Tasks and processes
Kernel task model, context switching, scheduling, and process-isolation groundwork.

## Mission 005 — Devices and storage
Device abstraction, timer and input support, storage drivers, and filesystem interface.

## Mission 006 — User space
System calls, user-mode execution, program loading, and a basic command-line environment.

## Mission 007 — Networking and security
Network-device support, network stack, permissions, isolation, and security testing.

## Mission 008 — Graphics and desktop
Graphics abstraction, windowing foundations, desktop shell, settings, and accessibility.

## Mission 009 — General-purpose platform
Audio, multimedia, developer tooling, application support, installer, and update strategy.

## Mission 010 — Release engineering
Automated tests, reproducible builds, documentation, known-limitations inventory, and versioned release images.

## Working rule
Keep milestones small. Update status only when implementation or verification changes the project's actual state.
