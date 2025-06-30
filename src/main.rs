use clap::Parser;

mod lexer;
mod parser;
mod codegen;
mod emitter;


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Only do the lexing stage
    #[arg(short, long)]
    lexer: Option<bool>,

    /// Only do the lexing and parsing stages
    #[arg(short, long)]
    parse: Option<bool>,

    /// Only do the lexing, parsing and codegen stages
    #[arg(short, long)]
    codegen: Option<bool>,

    /// Source file to compile
    source_file: String,
}

fn main() {
    let args = Args::parse();
    println!("Hello, world!");
}
