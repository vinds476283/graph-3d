fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon_rgba.bin");
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("FileDescription", "vinds-3d-graph");
        res.set("ProductName", "vinds-3d-graph");
        res.set("OriginalFilename", "vinds-3d-graph.exe");
        res.set("FileVersion", env!("CARGO_PKG_VERSION"));
        res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        res.set("LegalCopyright", "Copyright (C) 2026-present vinds476283");
        if let Err(err) = res.compile() {
            eprintln!("failed to compile windows resources: {err}");
        }
    }
}
