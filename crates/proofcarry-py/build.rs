//! macOS needs to be told that a Python extension module may leave Python's symbols undefined.
//!
//! With `extension-module` the cdylib must **not** link libpython -- Blender's interpreter provides those symbols at
//! import time. Linux allows that silently; macOS's linker refuses unless told, so the flag is added here rather than
//! in a global `rustflags`, which would apply it to every crate in the workspace.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-undefined,dynamic_lookup");
    }
}
