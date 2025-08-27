use std::{io::Write, path::PathBuf};

use crate::codegen::AssemblyProgram;

#[derive(Debug)]
pub struct EmitterError(String);

impl std::error::Error for EmitterError {}

impl std::fmt::Display for EmitterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("Emitter Error:{}", self.0))
    }
}

impl From<std::io::Error> for EmitterError {
    fn from(value: std::io::Error) -> Self {
        EmitterError(value.to_string())
    }
}

pub fn call_emitter(
    assembly: &AssemblyProgram,
    source_file: &String,
) -> Result<String, EmitterError> {
    // get the filename and strip the .c to get the assembly filename
    let Some(output_filename) = source_file.strip_suffix(".c") else {
        return Err(EmitterError(format!("Not a .c file {}", source_file)));
    };
    // appened .s suffiix
    let mut output_filename = output_filename.to_string();
    output_filename.push_str(".s");
    let output_filepath = PathBuf::from(output_filename.clone());

    // open file
    let mut output_file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .truncate(true)
        .create(true)
        .open(output_filepath)?;

    // write function definition
    let function = assembly.function();
    output_file.write_fmt(format_args!("\t.globl _{}\n", function.name()))?;
    // write function label
    output_file.write_fmt(format_args!("_{}:\n", function.name()))?;
    for instruction in function.instructions().iter().rev() {
        output_file.write_fmt(format_args!("\t{}\n", instruction.as_asm()))?;
    }
    output_file.flush()?;
    Ok(output_filename)
}
