use std::collections::VecDeque;

#[derive(Debug)]
pub struct ParserError(String);

impl std::error::Error for ParserError {}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("Parse Error:{}", self.0))
    }
}

#[derive(Debug)]
pub struct ASTProgram {
    function_definition: ASTFunction,
}

impl ASTProgram {
    pub fn function(&self) -> &ASTFunction {
        &self.function_definition
    }
}

#[derive(Debug)]
pub struct ASTFunction {
    name: String,
    body: ASTReturn,
}

impl ASTFunction {
    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn body(&self) -> &ASTReturn {
        &self.body
    }
}

#[derive(Debug)]
pub struct ASTReturn {
    expression: ASTConstant,
}

impl ASTReturn {
    pub fn expression(&self) -> &ASTConstant {
        &self.expression
    }
}

#[derive(Debug)]
pub struct ASTConstant(ASTInt);

impl ASTConstant {
    pub fn value(&self) -> &ASTInt {
        &self.0
    }
}

#[derive(Debug)]
pub struct ASTInt(String);

impl ASTInt {
    pub fn as_string(&self) -> String {
        self.0.clone()
    }

    pub fn as_i64(&self) -> Option<i64> {
        let Ok(int) = self.0.parse() else {
            return None;
        };
        Some(int)
    }
}

pub fn call_parser(tokens: &mut VecDeque<String>) -> Result<ASTProgram, ParserError> {
    // parse main program symbol
    let function = parse_function(tokens)?;
    if !tokens.is_empty() {
        return Err(ParserError(
            format!(
                "Unexpected token {}",
                tokens.front().unwrap_or(&"Unknown".to_string())
            )
            .to_string(),
        ));
    }
    Ok(ASTProgram {
        function_definition: function,
    })
}

fn parse_function(tokens: &mut VecDeque<String>) -> Result<ASTFunction, ParserError> {
    // parse return type
    expect("int", tokens)?;
    // parse function name
    let Some(name) = tokens.pop_front() else {
        return Err(ParserError("Function missing name".to_string()));
    };
    let name = name.to_string();
    if !name.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(ParserError(format!("Function name is invalid '{name}'")));
    }

    // bracket
    expect("(", tokens)?;
    // function parameters
    expect("void", tokens)?;
    // bracket
    expect(")", tokens)?;

    // start of function scope
    expect("{", tokens)?;
    let return_exp = parse_statement(tokens)?;
    // end of function scope
    expect("}", tokens)?;

    Ok(ASTFunction {
        name,
        body: return_exp,
    })
}

fn parse_statement(tokens: &mut VecDeque<String>) -> Result<ASTReturn, ParserError> {
    expect("return", tokens)?;
    let return_val = parse_exp(tokens)?;
    if !return_val.chars().all(|c| c.is_ascii_digit()) {
        return Err(ParserError(format!("Invalid return value '{return_val}'")));
    }
    expect(";", tokens)?;
    Ok(ASTReturn {
        expression: ASTConstant(ASTInt(return_val)),
    })
}

fn parse_exp(tokens: &mut VecDeque<String>) -> Result<String, ParserError> {
    if let Some(exp) = tokens.pop_front() {
        let exp = exp.to_string();
        return Ok(exp);
    }

    Err(ParserError("Missing expression".to_string()))
}

fn expect(token: &str, tokens: &mut VecDeque<String>) -> Result<(), ParserError> {
    if let Some(new_token) = tokens.pop_front() {
        if token != new_token {
            return Err(ParserError(format!(
                "Syntax Error: expected {token}, found {new_token}"
            )));
        }
    }
    Ok(())
}
