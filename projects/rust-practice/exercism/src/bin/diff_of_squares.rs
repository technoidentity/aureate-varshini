pub fn square_of_sum(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i;
    }
    sum = sum * sum;
    sum
}
pub fn sum_of_squares(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i * i;
    }
    sum
}
pub fn difference(n: u32) -> u32 {
    let diff = square_of_sum(n) - sum_of_squares(n);
    diff
}


fn main (){
    let mut input = String::new();
    println!("Enter a number:");
    std::io::stdin().read_line(&mut input).expect("Failed to read");

    let num: u32 = input.trim().parse().expect("Enter a valid number");
    
    let square_sum = square_of_sum(num);
    let sum_square = sum_of_squares(num);
    println!("Square of the sum: {}", square_sum);
    println!("Sum of the squares: {}", sum_square);
    let diff = difference(num);
 
    println!("Difference: {}", diff);
}