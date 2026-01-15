fn main() {
    println!("test");

    if 1 < 2 {
        println!("1 is lesser than 2");
    }

    let cond = (3 > 5) || 1 > 2;
    if cond {
        println!("this does execute because 1<2");
    } else {
        println!("this may or not be executed");
    }

    let mut x = 0;

    // do while
    loop {
        println!("{}", x);
        x += 1;
        if x == 4 { break; }
    }

    // while
    while x > 0 {
        println!(" {}", x);
        x -= 1;
    }

    // for (ranged)
    for x in 0..5 {
        println!("  {}", x);
    }

    // for (iter)
    let arr = [10, 20, 30, 40];
    for y in arr.iter() {
        println!("{}", y);
    }
}
