use clap::Parser;

mod cli;

fn main() {
    let args = cli::Args::parse();

    println!(
        "Output: {}",
        args.output.as_deref().unwrap_or("No output file")
    );
    println!("Files:");
    args.files.iter().for_each(|x| println!("\t{}", x));
}
