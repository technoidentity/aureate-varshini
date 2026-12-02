pub fn is_armstrong_number(mut num: u64) -> bool {
    let length = num.to_string().len();
    let mut sum = 0;
    let t = num;
    let mut r: u64;
    while num > 0 {
        r = num % 10;
        sum += r.pow((length as u64).try_into().unwrap());
        num = num/10;
    }
    if t == sum {
        return true;
    }
    return false;
}
fn main() {
    let mut input = String::new();
    println!("Enter a number:");
    std::io::stdin().read_line(&mut input).expect("Failed to read");
    let num: u64 = input.trim().parse().expect("Invalid input");
    if is_armstrong_number(num) {
        println!("{} is an Armstrong number", num);
    } else {
        println!("{} is not an Armstrong number", num);
    }
}