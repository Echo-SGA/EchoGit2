fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/EchoGit.ico");
    #[cfg(windows)]
    embed_resource::compile("assets/app.rc", embed_resource::NONE);
}