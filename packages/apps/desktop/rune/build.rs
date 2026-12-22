fn main() {
    // The light-sensor fallback reads brightness through the private
    // DisplayServices framework.
    #[cfg(target_os = "macos")]
    println!("cargo:rustc-link-search=framework=/System/Library/PrivateFrameworks");
}
