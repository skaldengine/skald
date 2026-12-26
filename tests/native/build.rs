fn main() {
    let luau = std::env::var("LUAU_SOURCE").expect("LUAU_SOURCE names the folder luau of luau0-src");
    println!("cargo:rerun-if-changed=src/feedback.cpp");
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .flag_if_supported("-ffp-contract=off")
        .include(format!("{luau}/Common/include"))
        .include(format!("{luau}/CodeGen/include"))
        .file("src/feedback.cpp")
        .compile("feedback");
}
