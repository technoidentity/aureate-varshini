use std::io;

fn main() {
    let mut str = String::new();
    println!("Enter a string:");
    io::stdin().read_line(&mut str).expect("Failed to read");
    // let mut rev_str = String::new();
    // // str = str.chars().rev();
    // for i in str.chars().rev() {
    //     rev_str.push(i);
    // }
    println!("Reversed String: {}", rev(&str));
    
}


fn rev(input: &str) -> String {
    input.chars().rev().collect()
}