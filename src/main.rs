use std::io;

fn main() {
    let mut depth = String::new();

    let arr = [1, 2, 3, 4];
    let frag_arr = &arr[1..2];

    println!("{}", frag_arr[0]);

    println!("Enter the desired depth of the Fibonacci sequence:");

    io::stdin()
        .read_line(&mut depth)
        .expect("Failed to read line.");

    let depth: u32 = depth.trim().parse().expect("Not a number.");

    let nth = (0..depth).fold((0, 1), |(a, b), _| (b, a + b)).0;

    println!("The {depth} Fibonacci number is: {nth}");
}
