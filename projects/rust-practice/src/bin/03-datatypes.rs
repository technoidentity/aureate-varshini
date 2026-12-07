fn main() {
    let employee: (u32, &str, &str, &str, bool) = (101, "Anil", "Engineering", "45000", true);

    // TODO: Destructure the employee tuple.
    // Bind the values to id, name, department,
    // monthly_salary and active.

    let (id, name, department, _monthly_salary, active) = employee;

    // TODO: Convert monthly_salary to u32
    // using shadowing.
    let monthly_salary: u32 = employee.3.trim().parse().expect("Failure");

    // TODO: Calculate annual_salary.
    let annual_salary = monthly_salary * 12;

    println!("Employee ID: {id}");
    println!("Name: {name}");
    println!("Department: {department}");
    println!("Monthly salary: {monthly_salary}");
    println!("Annual salary: {annual_salary}");
    println!("Active: {active}");
}
