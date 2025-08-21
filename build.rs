fn main() {
    // 告诉 Cargo 重新构建条件：C 源文件改动时重新编译
    println!("cargo:rerun-if-changed=c_src/add.c");

    // 使用 cc crate 编译 C 文件
    cc::Build::new()
        .file("c_src/add.c")  // C 文件路径
        .include("c_src")     // 头文件搜索路径
        .compile("add");      // 输出静态库 libadd.a
}