fn main() {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let mut args = vec!["stage-native".to_owned()];
    args.extend(std::env::args().skip(1));
    if let Err(error) = tiktools_plugin_devkit::run(args) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
