use std::io;
// fn main() {
//     // let x = 5;

//     // let x = x + 1;

//     // {
//     //     let x = x * 2;
//     //     println!("The value of x in the inner scope is: {x}");
//     // }

//     // println!("The value of x is: {x}");


//     // let tup: (i32, f64, u8) = (500, 6.4, 1);
//     // let (x, y, z) = tup;
//     // println!("The value of y is: {y}");

//     let mut a = [1, 2, 3, 4, 5];

//     println!("Please enter an array index");
//     let mut index = String::new();

//     io::stdin().read_line(&mut index).expect("Failed to read line");

//     let index: usize = index.trim().parse().expect("Please enter valid index number");
//     let element = a[index];
//     println!("The value of the element at index {index} is: {element}");
// }


// Functions

// fn main() {
//     println!("Main function");

//     another_function(5, 'i');
// }
// fn another_function(x: i32, letter: char) {
//     println!("{x}, {letter}");
// }

// Expressions and Statements
// fn main() {
//     let x = {
//         5 + 6;
//     };
//     println!("The value of x is: {x}");
// }

// Functions with Return Values
// fn add (x: i32, y:i32) -> i32 {
//     x+y
// }
// fn main(){
//     let mut x = String::new();
//     println!("Enter two numbers to add");
//     io::stdin().read_line(&mut x).expect("Failed");
//     let x: i32 = x.trim().parse().expect("Enter valid no.");
//     let mut y = String::new();
//     io::stdin().read_line(&mut y).expect("Failed");
//     let y: i32 = y.trim().parse().expect("Enter valid no.");
//     let result = add(x,y);
//     println!("The sum of {x} and {y} is: {result}");
// }

// Control Flow
// fn main() {

//     println!("Enter two numbers to compare");
//     let mut x = String::new();
//     println!("Enter the first number");
//     io::stdin().read_line(&mut x).expect("Failed");
//     let x: i32 = x.trim().parse().expect("Invalid");

//     let mut y = String::new();
//     println!("Enter the second number");
//     io::stdin().read_line(&mut y).expect("Failed");
//     let y: i32 = y.trim().parse().expect("Invalid");

//     if x < y {
//         println!("{x} is less than {y}");
//     } else if x > y {
//         println!("{x} is greater than {y}");
//     } else {
//         println!("{x} is equal to {y}");
//     }
// }

// Disambigutating with loop labels
fn main() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}
