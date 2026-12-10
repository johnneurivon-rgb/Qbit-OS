//! Serial output for early kernel diagnostics.
//!
//! QEMU exposes a 16550-compatible UART at the first serial port (COM1).

use uart_16550::backend::PioBackend;
use uart_16550::{Config, Uart16550Tty};

/// Initialize and return the COM1 serial port writer.
///
/// # Safety
/// This assumes the platform provides a 16550-compatible UART at I/O port
/// `0x3F8`, as configured by our initial QEMU machine setup.
pub fn initialize() -> Uart16550Tty<PioBackend> {
    // SAFETY: The initial QEMU x86_64 platform provides COM1 at 0x3F8.
    unsafe { Uart16550Tty::new_port(0x3F8, Config::default()) }
        .expect("failed to initialize the COM1 serial port")
}
