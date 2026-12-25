fn main() {
    println!("cargo:rerun-if-changed=xmh_logo.ico");
    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("xmh_logo.ico")
        .set("ProductName", "HashTool")
        .set("FileDescription", "HashTool")
        .compile()
        .expect("failed to embed xmh_logo.ico into the executable");
}
