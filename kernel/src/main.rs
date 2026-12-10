#![no_std]
#![no_main]

use bootloader_api::{entry_point, BootInfo};
use core::fmt::Write;
use uart_16550::backend::PioBackend;
use uart_16550::{Config, Uart16550Tty};

fn serial() -> Uart16550Tty<PioBackend> {
    // SAFETY: QEMU provides a standard 16550-compatible UART at COM1.
    unsafe { Uart16550Tty::new_port(0x3F8, Config::default()) }
        .expect("failed to initialize the COM1 serial port")
}

entry_point!(kernel_main);

fn kernel_main(_boot_info: &'static mut BootInfo) -> ! {
    let mut port = serial();

    writeln!(port, "").ok();
    writeln!(port, "========================================").ok();
    writeln!(port, "              QbitOS").ok();
    writeln!(port, "========================================").ok();
    writeln!(port, "QbitOS kernel has successfully started.").ok();
    writeln!(port, "Architecture: x86_64").ok();
    writeln!(port, "Boot mode: UEFI").ok();
    writeln!(port, "Kernel language: Rust").ok();
    writeln!(port, "").ok();
    writeln!(port, "First kernel milestone: COMPLETE").ok();

    loop {
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let _ = writeln!(serial(), "QbitOS KERNEL PANIC: {info}");
    loop {
        x86_64::instructions::hlt();
    }
}
