use clap::Parser;

mod codegen;
mod emitter;
mod lexer;
mod parser;

use codegen::call_codegen;
use emitter::call_emitter;
use lexer::call_lexer;
use parser::call_parser;

use crate::{codegen::CodeGenError, emitter::EmitterError, lexer::LexerError, parser::ParserError};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Only do the lexing stage
    #[arg(short, long)]
    lex: bool,

    /// Only do the lexing and parsing stages
    #[arg(short, long)]
    parse: bool,

    /// Only do the lexing, parsing and codegen stages
    #[arg(short, long)]
    codegen: bool,

    /// Source file to compile
    source_file: String,
}

#[derive(Debug)]
pub struct CompilerError(String);

impl std::error::Error for CompilerError {}

impl std::fmt::Display for CompilerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.0))
    }
}

impl From<ParserError> for CompilerError {
    fn from(value: ParserError) -> Self {
        CompilerError(value.to_string())
    }
}

impl From<LexerError> for CompilerError {
    fn from(value: LexerError) -> Self {
        CompilerError(value.to_string())
    }
}

impl From<CodeGenError> for CompilerError {
    fn from(value: CodeGenError) -> Self {
        CompilerError(value.to_string())
    }
}

impl From<EmitterError> for CompilerError {
    fn from(value: EmitterError) -> Self {
        CompilerError(value.to_string())
    }
}

impl From<std::io::Error> for CompilerError {
    fn from(value: std::io::Error) -> Self {
        CompilerError(value.to_string())
    }
}

fn main() -> Result<(), CompilerError> {
    let args = Args::parse();

    // open file and get contents
    let Ok(source) = std::fs::read_to_string(&args.source_file) else {
        panic!("Couldn't open {}", args.source_file);
    };

    // run preprocessor
    preprocess(&args.source_file)?;

    if args.lex {
        let _ = call_lexer(&source)?;
        return Ok(());
    }

    if args.parse {
        let mut tokens = call_lexer(&source)?;
        let program = call_parser(&mut tokens)?;
        dbg!(&program);
        return Ok(());
    }

    if args.codegen {
        let mut tokens = call_lexer(&source)?;
        let program = call_parser(&mut tokens)?;
        let assembly = call_codegen(&program)?;
        dbg!(&assembly);
        return Ok(());
    }

    let mut tokens = call_lexer(&source)?;
    let program = call_parser(&mut tokens)?;
    let assembly = call_codegen(&program)?;
    let assembly_filename = call_emitter(&assembly, &args.source_file)?;
    link(&assembly_filename)?;

    Ok(())
}

fn preprocess(source_file: &String) -> Result<(), CompilerError> {
    // setup output filename
    let mut cpp_output = source_file.trim_end_matches("c").to_string();
    cpp_output.push('i');

    let _cpp_out = std::process::Command::new("gcc")
        .arg("-E")
        .arg("-P")
        .arg(source_file)
        .arg("-o")
        .arg(cpp_output)
        .output()?;

    Ok(())
}

fn link(assembly_file: &String) -> Result<(), CompilerError> {
    // setup output filename
    let linker_output = assembly_file.trim_end_matches(".s");

    let _linker_out = std::process::Command::new("gcc")
        .arg(assembly_file)
        .arg("-o")
        .arg(linker_output)
        .output()?;

    Ok(())
}
