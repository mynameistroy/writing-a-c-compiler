use std::collections::VecDeque;

use crate::parser::{ASTFunction, ASTProgram};

#[derive(Debug)]
pub struct CodeGenError(String);

impl std::error::Error for CodeGenError {}

impl std::fmt::Display for CodeGenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("CodeGen Error:{}", self.0))
    }
}

#[derive(Debug)]
pub struct AssemblyProgram {
    function: AssemblyFunction,
}

impl TryFrom<&ASTProgram> for AssemblyProgram {
    type Error = CodeGenError;
    fn try_from(value: &ASTProgram) -> Result<Self, Self::Error> {
        let function = value.function().try_into()?;
        Ok(AssemblyProgram { function })
    }
}

impl AssemblyProgram {
    pub fn function(&self) -> &AssemblyFunction {
        &self.function
    }
}

#[derive(Debug)]
pub struct AssemblyFunction {
    name: String,
    instructions: VecDeque<AssemblyInstructions>,
}

impl AssemblyFunction {
    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn instructions(&self) -> &VecDeque<AssemblyInstructions> {
        &self.instructions
    }
}

impl TryFrom<&ASTFunction> for AssemblyFunction {
    type Error = CodeGenError;
    fn try_from(value: &ASTFunction) -> Result<Self, Self::Error> {
        let mut instructions = VecDeque::new();

        // convert expressions into assembly syntax notation
        let ast_return_exp = value.body().expression();
        let Some(exp_value) = ast_return_exp.value().as_i64() else {
            return Err(CodeGenError(format!(
                "Invalid expression {}",
                ast_return_exp.value().as_string()
            )));
        };
        let instruction = AssemblyInstructions::Mov {
            src: Operand::Imm(exp_value),
            dst: Operand::Register,
        };
        instructions.push_front(instruction);
        instructions.push_front(AssemblyInstructions::Ret);

        Ok(AssemblyFunction {
            name: value.name().to_string(),
            instructions: instructions,
        })
    }
}

#[derive(Debug)]
pub enum AssemblyInstructions {
    Mov { src: Operand, dst: Operand },
    Ret,
}

impl AssemblyInstructions {
    pub fn as_asm(&self) -> String {
        match self {
            Self::Mov { src, dst } => {
                format!("movl {}, {}", src.as_asm(), dst.as_asm())
            }
            Self::Ret => "ret".to_string(),
        }
    }
}

#[derive(Debug)]
pub enum Operand {
    Imm(i64),
    Register,
}

impl Operand {
    pub fn as_asm(&self) -> String {
        match self {
            Operand::Imm(i) => {
                format!("${i}")
            }
            Operand::Register => "%eax".to_string(),
        }
    }
}

pub fn call_codegen(ast: &ASTProgram) -> Result<AssemblyProgram, CodeGenError> {
    let assembly = ast.try_into()?;
    Ok(assembly)
}
