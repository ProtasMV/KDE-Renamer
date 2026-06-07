use std::io::{self, Write};
use colored::*;

const SYS_COLOR: Color = Color::TrueColor{r: 255, g: 255, b: 0};
const AUTOR_COLOR: Color = Color::TrueColor {r: 255, g: 165, b: 0};

fn main() {
    println!("{}", "Welcome to KDE Renamer!".color(SYS_COLOR).bold());
    println!("{}", "Made by: @ProtasMV".color(AUTOR_COLOR));
    println!();

    loop {
        print!("{}", "Name: ".color(SYS_COLOR));
        flush();
        
        let mut user_word = input();
        user_word = to_kde(user_word);

        print!("{}", "KDE: ".color(SYS_COLOR));
        flush();
        println!("{}", user_word.trim());

        println!();
        if !want_continue() {break};
    }
}

fn to_kde(mut user_word: String) -> String {
    if user_word.trim().to_lowercase().starts_with("c") {
        user_word.remove(0);
        user_word.insert(0, 'K');
    } else {
        user_word.insert(0, 'K');
    }

    user_word
}

fn flush() {
    match io::stdout().flush() {
        Ok(()) => {},
        Err(er) => {println!("an error occurred: {er}")}
    }
}

fn input() -> String {
    let mut data = String::new();
    io::stdin()
        .read_line(&mut data)
        .expect("an error occurred: input error");
    data
}

fn want_continue() -> bool { 
    loop{
        print!("{}", "Continue? (Y/N): ".color(SYS_COLOR));
        flush();
        
        let user_cont = input();
        if user_cont.trim().to_lowercase() == "y" {
            return true;
        } else if user_cont.trim().to_lowercase() == "n" {
            return false
        } else {
            println!("Invalid input, please try again"); 
            println!();
        }
    }
}