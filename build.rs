// Ikona i metadane pliku .exe na Windowsie.
fn main() {
    println!("cargo:rerun-if-changed=assets/glosmod.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/glosmod.ico")
            .set("ProductName", "Glosmod")
            .set("FileDescription", "Glosmod – zmieniacz głosu i soundboard");
        if let Err(e) = res.compile() {
            println!("cargo:warning=nie udało się dodać ikony do .exe: {e}");
        }
    }
}
