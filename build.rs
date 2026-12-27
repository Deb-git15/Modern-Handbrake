fn main() {
    println!("cargo:rerun-if-changed=app.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("app.ico").set("ProductName", "HandBrake Modern Experiment").set("FileDescription", "HandBrake Modern Experiment");
    r.compile().unwrap();
}
