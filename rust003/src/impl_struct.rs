// Create an Employee struct with:
// - name: String
// - age: u32
// - salary: f64
// Then:
// 1. Implement a method called display_info().
// 2. Use &self as its parameter.
// 3. Print all employee details inside the method.
// 4. Create an employee instance and call employee.display_info().

struct Employee {
    name: String,
    age: u32,
    salary: f64,
}

impl Employee {
    fn display_info(&self) {
        println!("Employee name: {}", self.name);
        println!("Employee age: {}", self.age);
        println!("Employee salary: {}", self.salary);
    }
}

pub fn impl_structure() {
    let mut employee1 = Employee {
        name: String::from("Sam"),
        age: 22,
        salary: 30000.00,
    };

    employee1.increase_salary(5000.00);
    employee1.display_info();
    // employee1.increase_salary(2000.00);
    employee1.display_info();
}

// Practice Exercise 7
// Create an Employee struct with:
// - name: String
// - age: u32
// - salary: f64
// Implement two methods:
// 1. increase_salary(&mut self, amount: f64) — increases the salary.
// 2. display_info(&self) — displays employee details.
// In your main function:
// 1. Create an employee with salary 25000.0.
// 2. Increase the salary by 5000.0.
// 3. Display the updated information.

impl Employee {
    fn increase_salary(&mut self, salary: f64) {
        self.salary += salary;
    }
}
