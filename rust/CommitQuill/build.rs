fn main() {
    slint_build::compile("ui/app.slint").expect("failed to compile ui/app.slint");

    #[cfg(windows)]
    {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/CommitQuill.ico");
        resource.set("FileVersion", "1.7.4.0");
        resource.set("ProductVersion", "1.7.4.0");
        resource.set("ProductName", "CommitQuill");
        resource.set("FileDescription", "CommitQuill");
        resource.compile().expect("failed to embed the Windows icon");
    }
}










