// Practice Exercise 1
// Your turn
// Create an Employee struct with these fields:
// Field	Data type
// name	String
// age	u32
// salary	f64
// employee_id	u32

// Your tasks:
// 1. Define the Employee struct.
// 2. Create two employee instances with different information.
// 3. Print all fields of both employees.
#[derive(Debug)]
struct Employee {
    name: String,
    age: u32,
    salary: f64,
    employee_id: u32,
}

fn print_employee(employee: &Employee) {
    println!("Employee name: {}", employee.name);
    println!("Employee age: {}", employee.age);
    println!("Employee salary: {}", employee.salary);
    println!("Employee Id: {}", employee.employee_id);
}

pub fn employee_info() {
    let employee1 = Employee {
        name: String::from("Rahul"),
        age: 22,
        salary: 25000.0,
        employee_id: 101,
    };
    let employee2 = Employee {
        name: String::from("Ram"),
        employee_id: 102,
        ..employee1
    };
    println!("{}", employee1.age);
    print_employee(&employee1);

    print_employee(&employee2);

    // println!("Employee id: {}",employee_001.employee_id);
    // println!("Employee name: {}",employee_001.name);
    // println!("Employee salary: {}",employee_001.salary);
    // println!("Employee age: {}",employee_001.age);
    // println!();
    // println!("Employee id: {}",employee_002.employee_id);
    // println!("Employee name: {}",employee_002.name);
    // println!("Employee salary: {}",employee_002.salary);
    // println!("Employee age: {}",employee_002.age);

    // println!("{:?}",employee_001);
    // println!("{:?}",employee_002);
    // print_employee(&employee_001);
    // print_employee(&employee_002);
    // emp_info();
}

// Practice Exercise 2
// Create an Employee struct with:
// - name: String
// - age: u32
// - salary: f64
// Your tasks:
// 1. Create a mutable employee instance.
// 2. Initially assign salary as 25000.0.
// 3. Change the salary to 30000.0.
// 4. Increase the employee's age by one.
// 5. Print the updated information.

struct Employe {
    name: String,
    age: u32,
    salary: f64,
}

pub fn emp_info() {
    let mut employee = Employe {
        name: String::from("ravi"),
        age: 21,
        salary: 25000.00,
    };

    employee.salary = 30000.00;
    employee.age += 1;

    // print_employee(&employee);

    let employee2 = Employe {
        name: String::from("Ganesh"),
        ..employee
    };

    // print_employee(&employee2);
}

// Practice Exercise 3
// Consider this struct:
// struct Employee {
//     name: String,
//     age: u32,
//     salary: f64,
//     employee_id: u32,
// }

// Create the first employee:
// let employee1 = Employee {
//     name: String::from("Rahul"),
//     age: 22,
//     salary: 25000.0,
//     employee_id: 101,
// };

// Now create employee2 using struct update syntax with these changes:
// - Name: "Ram"
// - Employee ID: 102
// - Keep the age and salary from employee1.
// Your task
// 1. Create employee2 using ..employee1.
// 2. Print all four fields of employee2.
// 3. Try printing employee1.age after creating employee2.
// Bonus question: Can you print employee1.name after creating employee2? Explain why.
