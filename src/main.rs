use std::io;


fn main() {
    println!("Hello, world!");

    println!("This will output your input");

    let mut input = String::from("this string is acctually empty...");

    println!("This is the input initially: {input} ");

    input.clear();
    io::stdin()
        .read_line(&mut input)
        .expect("Something went wrong...");

    println!("This is input's new value: {input} ");
}
