//! Embeds `assets/windows/icon.ico` into the compiled `.exe`'s Windows
//! resources, so Explorer (and the taskbar/alt-tab, since the app never
//! calls `egui::ViewportBuilder::with_icon` — see README "Using the app")
//! show it. A no-op when building for anything other than Windows:
//! `winresource::WindowsResource` only produces a `.res` file understood
//! by the MSVC/GNU Windows linker, so there is nothing for it to do on
//! other targets, and checking `CARGO_CFG_TARGET_OS` first (rather than
//! relying on that) keeps it a no-op even when cross-compiling *to*
//! Windows from a non-Windows host.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/windows/icon.ico");
        res.compile().expect("failed to embed the Windows icon resource");
    }
}
