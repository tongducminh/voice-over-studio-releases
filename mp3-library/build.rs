fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        // Otherwise the library carries the folder it was built in as its name.
        println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/libvos_mp3.dylib");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
