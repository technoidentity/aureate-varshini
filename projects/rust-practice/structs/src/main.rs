#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
fn area (rect: &Rectangle) -> u32{
    rect.width * rect.height
}

fn main() {
    let rect = Rectangle {width: 30, height: 60};
    println!("Area: {}", area(&rect));
    println!("Structure: {:#?}", rect);
}