fn main() {
    const MAX_CAPACITY: u32 = 1000;

    let stock: u8 = 240;
    let incoming: u8 = 40;
    let sold: u8 = 15;

    let price: f64 = 125.50;

    // Calculate the current stock.
    let mut stock = stock as u32 + incoming as u32;
    stock -= sold as u32;

    // Calculate the available capacity.
    let available = MAX_CAPACITY - stock;

    // Calculate the utilization percentage.
    let utilization = (stock as f64 / MAX_CAPACITY as f64) * 100.0;

    // Calculate the inventory value.
    let inventory_value = stock as f64 * price;

    // Determine whether the warehouse is full.
    let full: bool = stock == MAX_CAPACITY;

    println!("Current stock: {stock}");
    println!("Available capacity: {available}");
    println!("Utilization: {utilization:.2}%");
    println!("Inventory value: {inventory_value:.2}");
    println!("Full: {full}");
}
