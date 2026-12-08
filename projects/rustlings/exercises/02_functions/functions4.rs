// This store is having a sale where if the price is an even number, you get 10
// Rustbucks off, but if it's an odd number, it's 3 Rustbucks off.
// Don't worry about the function bodies themselves, we are only interested in
// the signatures for now.

fn is_even(num: i64) -> bool {
    num % 2 == 0
}

// TODO: Fix the function signature.
<<<<<<< HEAD
fn sale_price(price: i64) -> {
=======
fn sale_price(price: i64) -> i64 {
>>>>>>> 4300c9bdc1cf43ce4e47173f58b06cdb0c5e15a2
    if is_even(price) {
        price - 10
    } else {
        price - 3
    }
}

fn main() {
    let original_price = 51;
    println!("Your sale price is {}", sale_price(original_price));
}
