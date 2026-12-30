//! Puts the icon and the version details into beatscope.exe.

fn main() {
    println!("cargo:rerun-if-changed=packaging/beatscope.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut exe = winresource::WindowsResource::new();
        exe.set_icon("packaging/beatscope.ico").set("ProductName", "beatscope").set("FileDescription", "beatscope - terminal music visualizer");
        // Only looks are at stake, so a missing resource compiler must not stop the build.
        if let Err(e) = exe.compile() {
            println!("cargo:warning=no icon in beatscope.exe: {e}");
        }
    }
}
