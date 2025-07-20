use std::collections::VecDeque;

use regex_lite::Regex;

#[derive(Debug, Default)]
pub struct LexerError(String);

impl std::error::Error for LexerError {}

impl std::fmt::Display for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("Lexer Error:{}", self.0))
    }
}

pub fn call_lexer(input: &str) -> Result<VecDeque<String>, LexerError> {
    let mut tokens = VecDeque::new();

    let block_comment_regex = Regex::new("\\/\\*[\\s\\S]*?\\*\\/").unwrap();
    let identifier_regex = Regex::new("^[a-zA-Z]\\w*\\b").unwrap();
    let constant_regex = Regex::new("^[0-9]+\\b").unwrap();

    let mut input_string = input.to_string();
    while !input_string.is_empty() {
        input_string = input_string.trim_start().to_string();
        if input_string.is_empty() {
            continue;
        }
        // remove C style block comments
        input_string = block_comment_regex
            .replace_all(&input_string, "")
            .to_string();

        // handle C++ style comments
        if input_string.starts_with("//") {
            let (_, new_input) = input_string.split_once('\n').unwrap();
            input_string = new_input.to_string();
            continue;
        }

        // handle newlines
        if input_string.starts_with('\n') {
            eprintln!("newline");
            let (_, new_input) = input_string.split_at(1);
            input_string = new_input.to_string();
            dbg!(input_string.is_empty());
            continue;
        }

        // handle braces and semicolons
        if input_string.starts_with([';', '(', ')', '{', '}']) {
            let (token, new_input) = input_string.split_at(1);
            tokens.push_back(token.to_string());
            input_string = new_input.to_string();
            continue;
        }

        // handle identifier and constant tokens
        let token = if let Some(token) = identifier_regex.find(&input_string) {
            token
        } else {
            let Some(token) = constant_regex.find(&input_string) else {
                // wasn't either an identifier or a constant
                return Err(LexerError(
                    format!("Unrecognized value {input_string}").to_string(),
                ));
            };
            token
        };
        tokens.push_back(token.as_str().to_string());

        let (_other, new_input) = input_string.split_at(token.end());
        input_string = new_input.to_string();
    }

    // check for missing brackets and braces
    let count = tokens
        .iter()
        .filter(|x| matches!(x.as_str(), "{" | "}"))
        .count();
    if !count.is_multiple_of(2) {
        return Err(LexerError("Missing brace".to_string()));
    }

    let count = tokens
        .iter()
        .filter(|x| matches!(x.as_str(), "(" | ")"))
        .count();
    if !count.is_multiple_of(2) {
        return Err(LexerError("Missing bracket".to_string()));
    }

    Ok(tokens)
}
