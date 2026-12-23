fn main() {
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
