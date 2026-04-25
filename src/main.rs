mod tokenizer;
// mod parser;

use std::io::Write;

fn main() {
    println!("~~~ CLI Calculator ~~~"); 

    loop {
        print!("\n>>> ");
        std::io::stdout().flush().unwrap();
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read console input.");
        let input = input.trim();

        if input == ":q" {
            break;
        }

        let tokens = tokenizer::tokenize(input);
        println!("{:#?}", tokens);

        // let abstract_syntax_tree = parser::parse(tokens);
        // println!("{:#?}", abstract_syntax_tree);
    }
}
