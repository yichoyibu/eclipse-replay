fn main() {
    println!("cargo:rerun-if-changed=pitch.cpp");
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .flag("/EHsc")
        .include("vendor/linear/include")
        .file("pitch.cpp")
        .compile("pitch");
}
