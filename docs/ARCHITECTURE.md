# QbitOS Architecture

**Status:** Initial proposal; this document describes the target, not implemented features.

## Product direction
QbitOS is intended to be a general-purpose operating system for desktops, laptops, and workstations, supporting productivity, software development, networking, multimedia, and other common computing workloads as the platform matures.

## Initial platform
- CPU architecture: x86_64
- Firmware: UEFI
- Kernel language: Rust, using `no_std` for freestanding kernel code
- Emulator: QEMU

## High-level layers
1. Hardware: CPU, memory, storage, display, input, and network devices.
2. Architecture support and drivers: CPU-specific code, interrupts, and device interfaces.
3. Kernel: memory management, scheduling, interrupt handling, process primitives, and system-call boundary.
4. User space: processes, libraries, command-line tools, and applications.
5. System services: storage, networking, audio, graphics, and system management.
6. User experience: shell, desktop environment, settings, and application interaction.

## Kernel design
The initial direction is a monolithic kernel with clearly separated internal subsystems. This decision can be revised through documented engineering decisions.

## Boot strategy
Use a UEFI-compatible boot path and an established Rust bootloader integration initially. The bootloader loads QbitOS; it is not a substitute for the QbitOS kernel. The exact crate, versions, and build workflow will be selected during the first bootable-kernel milestone.

## Engineering constraints
- Test in QEMU before considering real hardware.
- Keep unsafe Rust isolated, documented, and reviewed.
- Validate assumptions with tests and emulator runs.
- Record unsupported devices and incomplete features explicitly.
