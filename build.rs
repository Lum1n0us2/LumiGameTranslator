fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // The Android asset keeps its own version on Windows-only releases.
        println!("cargo:rerun-if-changed=ui/index.html");
        let html = std::fs::read_to_string("ui/index.html").unwrap();
        let (before, footer) = html.rsplit_once("<span>v").expect("UI version");
        let (_, after) = footer
            .split_once("</span></footer>")
            .expect("version footer");
        let version = std::env::var("CARGO_PKG_VERSION").unwrap();
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        std::fs::write(
            out.join("windows.html"),
            format!("{before}<span>v{version}</span></footer>{after}"),
        )
        .unwrap();
    }
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/lumi.ico");
        winresource::WindowsResource::new()
            .set("ProductName", "LumiTrans")
            .set("FileDescription", "LumiTrans")
            .set("InternalName", "LumiTrans")
            .set("OriginalFilename", "LumiTrans.exe")
            .set_icon("assets/lumi.ico")
            .compile()
            .expect("embed LumiTrans resources");
    }
}
