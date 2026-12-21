fn main() {
    println!("cargo:rerun-if-changed=app.ico");
    // the icon and description are inside the .exe only on Windows
    if !cfg!(windows) {
        return;
    }
    let mut r = winresource::WindowsResource::new();
    r.set_icon("app.ico").set("ProductName", "HandBrake Modern").set("FileDescription", "HandBrake Modern");
    r.compile().unwrap();
}
