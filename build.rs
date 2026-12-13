fn main() {
    // скрываем консоль в release
    #[cfg(not(debug_assertions))]
    println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS");
    println!("cargo:rustc-link-arg=/ENTRY:mainCRTStartup");
}
