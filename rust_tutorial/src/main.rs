fn main() {
    println!("Hi there!");

    println!("{:?}", ("a", 2, false));

    let x = 10;
    println!("{}", x);

    let mut y = 1;
    y = 2;
    println!("{}", y);

    first_function(2, 3);
}

fn first_function(x: i32, y: i32) {
    println!("Calling a function");
    println!("sum vars: {}", x + y);
}
