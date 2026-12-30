fn main() {
    // rust-embed does not notice a dist folder that appears after the first build
    println!("cargo:rerun-if-changed=../forge-dashboard");
}
