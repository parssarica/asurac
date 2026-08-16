use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[arg(short, long)]
    pub output: Option<String>,

    #[arg(long, default_value_t = false)]
    pub no_color: bool,

    #[arg(num_args(1..), required = true)]
    pub files: Vec<String>,
}
