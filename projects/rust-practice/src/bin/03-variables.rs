fn main() {
    let capacity = "150";
    let servers = 4;

    // TODO: Shadow capacity as a u32.
    // Use parse() to convert the string.

    let capacity: u32 = capacity.parse().expect("Invalid");

    let total = capacity * servers;

    println!("Capacity per server: {capacity}");
    println!("Total capacity: {total}");
}
