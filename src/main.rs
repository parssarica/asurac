use asurac::diagnostics::diagnostics::print_diagnostics;
use clap::Parser;

fn main() {
    let args = asurac::cli::Args::parse();
    let file = &args.files[0];
    let content = std::fs::read(file).unwrap_or_else(|_| {
        println!("ERROR: File '{}' isn't found.", file);
        std::process::exit(1);
    });
    let (tokens, errors) = asurac::compiler::compile(&content);

    if errors.len() != 0 {
        print_diagnostics(
            file,
            &content,
            args.no_color,
            match tokens {
                Some(ref n) => Some(n),
                None => None,
            },
            &errors,
        );
        std::process::exit(1);
    }
}
