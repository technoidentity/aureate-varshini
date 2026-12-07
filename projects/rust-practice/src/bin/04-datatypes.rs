fn main() {
    let attendance: [u32; 5] = [20, 25, 22, 28, 30];

    let first_day = attendance[0];
    let last_day = attendance[4];

    let days = attendance.len();

    let total = attendance[0] + attendance[1] + attendance[2] + attendance[3] + attendance[4];

    println!("First day: {first_day}");
    println!("Last day: {last_day}");
    println!("Recorded days: {days}");
    println!("Total attendance: {total}");
}
