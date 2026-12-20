fn main() {
    println!("cargo:rerun-if-changed=app.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("app.ico").set("ProductName", "HandBrake Modern").set("FileDescription", "HandBrake Modern");
    r.compile().unwrap();
}
