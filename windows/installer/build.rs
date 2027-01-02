fn main() {
    println!("cargo:rustc-link-arg-bins=../negative.res");
    println!("cargo:rerun-if-changed=../negative.res");
    println!("cargo:rerun-if-changed=../target/x86_64-pc-windows-msvc/release/negative.exe");
}
