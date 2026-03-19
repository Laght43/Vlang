use lang::interpreter::Interpreter;
use lang::lexer::Lexer;
use lang::parser::Parser;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Error. Dont mention file to execute");
        eprintln!("Using: {} <file_name.vl>", args[0]);
    }
    let file_path = &args[1];

    let source_code = match fs::read_to_string(file_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error file read {}: {}", file_path, e);
            process::exit(1);
        }
    };

    let mut lexer = Lexer::new(&source_code);
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(tokens);
    let ast = parser.parse();

    let mut interpreter = Interpreter::new();
    interpreter.interpret(ast);
}
