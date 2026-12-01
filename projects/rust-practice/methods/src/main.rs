
// struct Rectangle {
//     width: u32,
//     height: u32,
// }

// impl Rectangle {
//     fn area(&self) -> u32 {
//         self.width * self.height
//     }

//     // Implement perimeter() here

//     fn perimeter(&self) -> u32 {
//         2 * (self.width + self.height)
//     }

//     // Implement is_square() here
//     fn is_square(&self) -> bool {
//         if (self.width == self.height) {
//             true
//         }
//         else {
//             false
//         }
//     }

//     fn can_hold(&self, other: &Rectangle) -> bool {
//         self.width > other.width && self.height > other.height
//     }

//     fn is_larger(&self, other: &Rectangle) -> bool {
//         self.area() > other.area()
//     }

//     fn scaled_area(&self, x: u32, y: u32) -> u32 {
//         (self.width * x) * (self.height * y)
//     }

// }

// fn main() {
//     let rect1 = Rectangle {
//         width: 10,
//         height: 20,
//     };

//     let rect2 = Rectangle {
//         width: 15,
//         height: 15,
//     };

//     println!("Area: {}", rect1.area());
//     println!("Area: {}", rect2.area());

//     // Print perimeter and is_square results
//     println!("Perimeter: {}", rect1.perimeter());
//     println!("Perimeter: {}", rect2.perimeter());
//     // for both rectangles.
//     println!("Is_Square: {}", rect1.is_square());
//     println!("Is_Square: {}", rect2.is_square());

//     println!("Can rect2 fit in rect1: {}", rect1.can_hold(&rect2));
//     println!("Is area of rect1 larger than rect2: {}", rect1.is_larger(&rect2));
//     println!("Scaled area: {}", rect1.scaled_area(2,3));
// }

// Student Comparison

// struct Student {
//     name: String,
//     marks: u32,
// }

// impl Student {
//     // Implement has_passed()
//     // Parameter: passing_marks: u32
//     // Return type: bool

//     fn has_passed(&self, passing_mark: u32) -> bool {
//         self.marks > passing_mark
//     }

//     // Implement has_higher_marks()
//     // Parameter: other: &Student
//     // Return type: bool

//     fn has_higher_marks(&self, other: &Student) -> bool {
//         self.marks > other.marks
//     }
// }

// fn main() {
//     let student1 = Student {
//         name: String::from("Ravi"),
//         marks: 85,
//     };

//     let student2 = Student {
//         name: String::from("Priya"),
//         marks: 92,
//     };

//     println!("Ravi passed: {}",
//         student1.has_passed(40));

//     println!("Priya passed: {}",
//         student2.has_passed(40));

//     println!("Ravi scored higher: {}",
//         student1.has_higher_marks(&student2));

//     println!("Priya scored higher: {}",
//         student2.has_higher_marks(&student1));
// }


// Associated Functions
// Example 1
// struct Student {
//     name: String,
//     roll_number: u32,
//     marks: u32,
//     active: bool,
// }

// impl Student {
//     //  new(name, roll_number, marks)	Create an active student
//     fn new(name: String, roll_number: u32, marks: u32) -> Student {
//         Self {
//             name: name,
//             roll_number: roll_number,
//             marks: marks,
//             active: true,
//         }
//     }

//     //  new_admission(name, roll_number)	Create an active student with zero marks
//     fn new_admission(name: String, roll_number: u32) -> Student {
//         Self {
//             name: name,
//             roll_number: roll_number,
//             marks: 0,
//             active: true,
//         }
//     }

//     //  has_passed(&self)	Return whether marks are at least 40
//     fn has_passed(&self) -> bool {
//         self.marks > 40
//     }

//     // display(&self)	Print student details
//     fn display(&self) {
//         println!("Name: {}", self.name);
//         println!("Roll Number: {}", self.roll_number);
//         println!("Marks: {}", self.marks);
//         println!("Active: {}", self.active);
//     }
// }
// fn main() {
//     let student1 = Student::new(String::from("Ravi"), 101, 85);
//     let student2 = Student::new_admission(String::from("Priya"), 102);

//     println!("Student 1:");
//     student1.display();
//     println!("Has passed: {}", student1.has_passed());

//     println!("\nStudent 2:");
//     student2.display();
//     println!("Has passed: {}", student2.has_passed());
// }

// Example 2
// struct BankAccount {
//     account_number: u32,
//     holder_name: String,
//     balance: u32,
//     active: bool,
// }


// impl BankAccount {
//     // BankAccount::new()
//     fn new(account_number: u32, holder_name: String, balance: u32) -> BankAccount {
//         Self {
//             account_number: account_number,
//             holder_name: holder_name,
//             balance: balance,
//             active: true,
//         }
//     }
//     // BankAccount::empty()
//     fn empty(account_number: u32, holder_name: String, balance: u32) -> BankAccount {
//         Self {
//             account_number: account_number,
//             holder_name: holder_name,
//             balance: 0,
//             active: true,
//         }
//     }
//     // account.get_balance() — Returns the current balance.
//     fn get_balance(&self) -> u32 {
//         self.balance
//     }
//     // account.has_sufficient_balance(amount) — Checks whether the balance is sufficient.
//     fn has_sufficient_balance(&self, amount: u32) -> bool {
//         self.balance > amount
//     }
// }

// fn main() {
//     let acc1 = BankAccount::new(
//         101, String::from("Vasavi"), 10000
//     );
//     let acc2 = BankAccount::new(102, String::from("Sreenija"), 0);
//     println!("{}", acc1.get_balance());
//     println!("{}", acc2.get_balance());

//     println!("{}", acc1.has_sufficient_balance(5000));
//     println!("{}", acc1.has_sufficient_balance(15000));
// }


// Method Calls are syntactic sugar for passing self as the first argument to a method. 
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn set_width(&mut self, width: u32) {
        self.width = width;
    }
}

fn main() {
    let mut rect = Rectangle {
        width: 10,
        height: 20,
    };

    // Method call
    let area1 = rect.area();

    // Explicit function call
    let area2 = Rectangle::area(&rect);

    assert_eq!(area1, area2);

    println!("Original area: {area1}");

    rect.set_width(30);
    println!("Modified area: {}", rect.area());

    Rectangle::set_width(&mut rect, 40);
    println!("Final area: {}", rect.area());
}