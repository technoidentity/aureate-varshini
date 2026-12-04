fn main() {
    const FEE: u32 = 50;

    let mut balance: u32 = 5000;
    let deposit = 1500;
    let withdrawal = 2000;

    balance += deposit;
    balance -= withdrawal;
    balance -= FEE;

    println!("Final balance: {balance}");
}
