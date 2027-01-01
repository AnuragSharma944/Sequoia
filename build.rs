fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/sequoia.ico");
        res.set("ProductName", "Sequoia Browser");
        res.set("FileDescription", "Sequoia — Fast Minimalist Desktop Browser");
        let _ = res.compile();
    }
}
