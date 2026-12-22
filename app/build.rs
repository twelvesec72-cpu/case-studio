//! The icon and version details Windows shows for CaseStudio.exe.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("assets/icon.ico").set("ProductName", "Case Studio").set("FileDescription", "Case Studio").set("LegalCopyright", "MIT License");
    r.compile().expect("the program's icon");
}
