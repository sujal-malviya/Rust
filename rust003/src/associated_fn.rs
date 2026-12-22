// Practice Exercise 8
// Create an Employee struct with:
// - name: String
// - age: u32
// - salary: f64
// Inside impl Employee, create an associated function:
// fn new(name: String, age: u32, salary: f64) -> Employee

// Then:
// 1. Create an employee using Employee::new().
// 2. Implement display_info(&self).
// 3. Call display_info() to print the employee details.

struct Employee {
    name: String,
    age: u32,
    salary: f64,
}

impl Employee {
    fn new(name: String, age: u32, salary: f64) -> Employee {
        Employee { name, age, salary }
    }

    fn increase_salary(&mut self, amount: f64) {
        self.salary += amount;
    }
    fn display_info(&self) {
        println!("Employee name: {}", self.name);
        println!("Employee age: {}", self.age);
        println!("Employee salary: {}", self.salary);
    }

    fn annual_salary(&self) -> f64 {
        self.salary * 12.0
    }
}

pub fn implement() {
    let mut employee = Employee::new(String::from("Narayan"), 22, 25000.00);

    employee.display_info();

    employee.increase_salary(5000.00);

    employee.display_info();

    let annual_amount = employee.annual_salary();

    println!("Annual Salary: {}", annual_amount);
}

// Implement these four functions:
// 1. new() — creates an employee.
// 2. increase_salary(&mut self, amount: f64) — increases salary.
// 3. annual_salary(&self) -> f64 — returns annual salary.
// 4. display_info(&self) — displays all employee information, including annual salary.
// In your main function:
// 1. Create an employee with a monthly salary of 25000.0.
// 2. Increase the salary by 5000.0.
// 3. Display the employee information.
// Expected annual salary: 360000.0.
