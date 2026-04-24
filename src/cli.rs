use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[arg(short, long)]
    pub output: Option<String>,

    #[arg(num_args(1..), required = true)]
    pub files: Vec<String>,
}
