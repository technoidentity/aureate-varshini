use std::io;
use time::{PlainDateTime, Duration};
use time::macros::format_description;

pub fn after(start: PlainDateTime) -> PlainDateTime {
    const GIGASECOND: i64 = 1_000_000_000;

    start + Duration::seconds(GIGASECOND)
}

fn main() {
    let mut input = String::new();

    println!("Enter date and time (YYYY-MM-DD HH:MM:SS):");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let format = format_description!(
        "[year]-[month]-[day] [hour]:[minute]:[second]"
    );

    let start = match PlainDateTime::parse(input.trim(), &format) {
        Ok(date) => date,
        Err(_) => {
            println!("Invalid date or time!");
            return;
        }
    };

    let result = after(start);

    println!("Starting date: {start}");
    println!("Date after one gigasecond: {result}");
}