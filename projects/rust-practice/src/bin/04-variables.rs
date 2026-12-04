fn main() {
    let subtotal = 2000;
    let delivery = 50;

    let discount = 300;
    println!("Discount applied: {discount}");

    let final_amount = subtotal - discount + delivery;

    println!("Original subtotal: {subtotal}");
    println!("Final amount: {final_amount}");
}
