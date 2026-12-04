fn main() {
    const MAX_CAPACITY: u32 = 50;
    const FEE: u32 = 250;

    let registered = "10";
    let new_registrations = 5;
    let cancellations = 3;

    // TODO: Convert registered into a numeric value
    // using shadowing.

    let registered: u32 = registered.trim().parse().expect("Invalid");

    // TODO: Update the registered count.
    let registered = registered + new_registrations - cancellations;
    // TODO: Calculate available seats.
    let available = MAX_CAPACITY - registered;

    // TODO: Calculate total revenue.
    let revenue = registered * FEE;

    println!("Registered: {registered}");
    println!("Available: {available}");
    println!("Revenue: {revenue}");
}
