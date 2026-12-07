fn main() {
    let monday: u32 = 25;
    let tuesday: u32 = 30;
    let wednesday: u32 = 33;
    let days: u32 = 3;

    let total = monday + tuesday + wednesday;

    let average = total as f64 / days as f64;

    println!("Total attendance: {total}");
    println!("Average attendance: {average:.2}");
}
