fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/lumi.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/lumi.ico")
            .compile()
            .expect("embed Lumi executable icon");
    }
}
