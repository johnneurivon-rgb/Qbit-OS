use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    let kernel = PathBuf::from(
        std::env::var_os("CARGO_BIN_FILE_KERNEL_kernel")
            .expect("Cargo must provide the compiled kernel artifact"),
    );

    let uefi_path = out_dir.join("qbitos-uefi.img");
    bootloader::UefiBoot::new(&kernel)
        .create_disk_image(&uefi_path)
        .expect("failed to create QbitOS UEFI disk image");

    println!("cargo:rustc-env=UEFI_PATH={}", uefi_path.display());
}
