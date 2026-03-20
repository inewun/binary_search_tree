use binary_search_tree::BST;
use rand::{self, RngExt};
use std::io::{self, Write};
use std::str::FromStr;

fn prompt_input<T: FromStr>(prompt: &str) -> T {
    loop {
        print!("{}: ", prompt);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse() {
            Ok(value) => break value,
            Err(_) => {
                println!("Invalid input. Please try again.");
                continue;
            }
        }
    }
}

fn main() {
    let mut tree: BST<i32> = BST::new();
    let mut rng = rand::rng();
    println!();
    let nums_of_nodes: i32 = prompt_input("Сколько нужно узлов");
    for i in 1..=nums_of_nodes {
        tree.insert(i);
        // tree.insert(rng.random_range(-100..=100));
        println!("*****************");
        println!("{}", tree);
        println!("*****************");
    }
}
