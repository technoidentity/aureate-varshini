fn main() {
    let mut stock = 120;
    let received = 30;
    let sold = 45;

    stock += received;
    stock -= sold;

    println!("Remaining stock: {stock}");
}
