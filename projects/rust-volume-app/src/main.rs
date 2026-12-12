use std::fs;

fn main() {
    let path = "/data/count.txt";

    let count: u32 = match fs::read_to_string(path) {
        Ok(content) => content.trim().parse().unwrap(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
        Err(e) => panic!("Failed to read counter: {e}"),
    };

    let new_count = count + 1;

    fs::write(path, new_count.to_string()).unwrap();

    println!("Application has run {} times", new_count);
}
