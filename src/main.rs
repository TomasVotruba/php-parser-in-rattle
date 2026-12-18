mod ast;
mod dumper;
mod lexer;
mod operators;
mod parser;
mod printable;
mod token;

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arguments = std::env::args();
    let _program = arguments.next();
    let Some(path) = arguments.next() else {
        eprintln!("usage: php_parser_in_rattle <file.php>");
        return ExitCode::from(2);
    };
    let source = match std::fs::read(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::from(2);
        }
    };

    match parse_and_dump(&source) {
        Ok(dump) => {
            print!("{dump}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{path}:{}: {}", error.line, error.message);
            ExitCode::from(1)
        }
    }
}

fn parse_and_dump(source: &[u8]) -> Result<String, token::ParseError> {
    let tokens = lexer::lex(source)?;
    let root = parser::parse(&tokens)?;
    Ok(dumper::dump(source, &tokens, &root))
}
