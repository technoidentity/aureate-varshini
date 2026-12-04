use std::io;
pub fn square(s: u32) -> u64 {
    let mut grains = 1;
    if s == 1 {
        return 1
    }
    for i in 1..=s-1 {
        grains = grains * 2;
    }
    return grains
}

pub fn total() -> u64 {
    let mut sum = 0;
    for i in 1..=64 {
        sum += square(i);
    }
    return sum
}

fn main() {
    let mut num = String::new();
    println!("Enter a number:");
    io::stdin().read_line(&mut num).expect("Fail to input");
    let num: u32 = num.trim().parse().expect("Invalid input");
    println!("Square: {}", square(num));
    println!("total:{}", total());
}