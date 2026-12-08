fn main() {
    slint_build::compile("ui/app.slint").expect("failed to compile ui/app.slint");

    #[cfg(windows)]
    {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/CommitQuill.ico");
        let version = format!("{}.0", env!("CARGO_PKG_VERSION"));
        resource.set("FileVersion", &version);
        resource.set("ProductVersion", &version);
        resource.set("ProductName", "CommitQuill");
        resource.set("FileDescription", "CommitQuill");
        resource.compile().expect("failed to embed the Windows icon");
    }
}
