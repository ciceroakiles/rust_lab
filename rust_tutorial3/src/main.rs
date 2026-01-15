use std::io;

fn main() {
    println!("Hi there! Now enter something: ");
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("error");
    println!("You typed: {}", s);
}
