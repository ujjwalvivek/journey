//! Puts the icon and the game's name into the Windows program. Elsewhere a program file has
//! no icon of its own: see packaging/.
fn main() {
    println!("cargo:rerun-if-changed=../packaging/icon/strike-a-note.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let made = winresource::WindowsResource::new()
        .set_icon("../packaging/icon/strike-a-note.ico")
        .set("ProductName", "Strike A Note")
        .set("FileDescription", "Strike A Note")
        .compile();
    //* The game runs without it, so it must not stop a build on a machine with no rc.exe.
    if let Err(e) = made {
        println!("cargo:warning=no icon in the program: {e}");
    }
}
