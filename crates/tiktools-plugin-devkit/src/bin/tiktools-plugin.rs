fn main() {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    if let Err(error) = tiktools_plugin_devkit::run(std::env::args().skip(1).collect()) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
