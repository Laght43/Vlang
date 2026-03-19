# VL Language (lang)

A simple, basic interpreted programming language written in Rust. 

This project is a custom tree-walk interpreter that includes a custom lexer, parser, and evaluation engine. It reads scripts from `.vl` files, builds an Abstract Syntax Tree (AST), and executes the instructions on the fly.

## ✨ Features

Currently, the language supports the following fundamental features:

- **Dynamic Typing:** Integers, Floats, Strings, and Booleans (`true`, `false`).
- **Variables:** Declaration and initialization using the `def` keyword.
- **Math Operations:** Addition (`+`), subtraction (`-`), multiplication (`*`), and division (`/`).
- **Control Flow:** Basic `if` / `else` statements and block scopes `{ ... }`.
- **Built-in Functions:** `print()` for console output.

## 📝 Syntax Example

Here is an example of what `.vl` code looks like:

```text
def check = true
def x = 10
def y = 20.5
def text = "Hello, World!"

if check {
    print(text)
    print(x + y)
} else {
    print("Condition is false")
}```

🚀 Getting Started

Since the interpreter is written in Rust, you need to have Cargo and Rust installed on your system.
1. Clone the repository
Bash

git clone [https://github.com/Laght43/Vlang.git](https://github.com/Laght43/Vlang.git)
cd Vlang

2. Run a script

You can run a script directly using Cargo. Just pass the path to your .vl file:
Bash

cargo run -- main.vl

3. Build the executable

If you want to compile the interpreter into a standalone binary:
Bash

cargo build --release

The compiled binary will be located in target/release/lang. You can now run scripts like this:
Bash

./target/release/lang main.vl

🛠️ Future Plans (Roadmap)

The language is in active development. Planned features include:

    Comparison operators (==, !=, <, >).

    Loops (while, for).

    Reassignment of existing variables (e.g., x = x + 1).

    Custom function declarations.


👤 Author

Developed by Laght.
