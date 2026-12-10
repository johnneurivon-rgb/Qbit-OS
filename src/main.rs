use ovmf_prebuilt::{Arch, FileType, Prebuilt, Source};
use std::env;
use std::process::Command;

fn main() {
    let image = env!("UEFI_PATH");
    let firmware = Prebuilt::fetch(Source::LATEST, "target/ovmf")
        .expect("failed to fetch OVMF UEFI firmware");

    let code = firmware.get_file(Arch::X64, FileType::Code);
    let vars = firmware.get_file(Arch::X64, FileType::Vars);

    let mut qemu = Command::new("qemu-system-x86_64");
    qemu.arg("-machine")
        .arg("q35")
        .arg("-m")
        .arg("512M")
        .arg("-serial")
        .arg("stdio")
        .arg("-display")
        .arg("none")
        .arg("-drive")
        .arg(format!("format=raw,file={image}"))
        .arg("-drive")
        .arg(format!(
            "if=pflash,format=raw,unit=0,file={},readonly=on",
            code.display()
        ))
        .arg("-drive")
        .arg(format!(
            "if=pflash,format=raw,unit=1,file={},snapshot=on",
            vars.display()
        ));

    let status = qemu.status().expect("failed to start QEMU");
    if !status.success() {
        eprintln!("QEMU exited with status: {status}");
        std::process::exit(status.code().unwrap_or(1));
    }
}
