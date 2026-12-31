fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match wce_controller::cli::run(&args) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("wce: {}", error.message());
            if error.is_usage() {
                eprintln!();
                eprintln!("{}", wce_controller::cli::USAGE);
                std::process::exit(2);
            }
            std::process::exit(1);
        }
    }
}
