#![no_std]
#![no_main]

mod serial;

use bootloader_api::{entry_point, BootInfo};
use core::fmt::Write;

entry_point!(kernel_main);

fn kernel_main(_boot_info: &'static mut BootInfo) -> ! {
    let mut port = serial::initialize();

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
    let _ = writeln!(serial::initialize(), "QbitOS KERNEL PANIC: {info}");
    loop {
        x86_64::instructions::hlt();
    }
}
