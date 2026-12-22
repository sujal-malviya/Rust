// Your practical exercise
// Let's extend your previous Payment example.
// Create this function:
// fn check_payment(amount: u32) {
//     // implement match guards here
// }
// Requirements:
// Payment amount	Output
// Greater than 10000	Large Payment
// Greater than 5000	Medium Payment
// Greater than 0	Small Payment
// Equal to 0	Invalid Payment
// // Rules:
// - Use match.
// - Use match guards (if).
// - Don't use if-else outside the match.

pub fn check_payment(amount:u32) {
    match amount {
        value if value > 10000 => {
            println!("Large Payment");
        },
        value if value > 5000 => {
            println!("Medium Payment");
        },
        value if value > 0 =>{ 
            println!("Small Payment");
        },
        _=> {
            println!("Invalid Payment");
        }
    }
}

pub fn test_match_guard() {

    let amount = 10000;

    check_payment(amount);
}

// Your exercise
// Write a function:
// fn check_marks(marks: u32) {
//     // use @ bindings
// }


// Requirements:
// - Marks from 90 to 100 → Excellent.
// - Marks from 75 to 89 → Very Good.
// - Marks from 50 to 74 → Good.
// - Anything else → Needs Improvement.
// Use @ bindings to capture the matched marks and print them along with the result.


fn check_marks(marks:u32) {
    match marks {
        mark @ 90..=100 => println!("{} - Excellent ",mark),
        mark @ 75..90 => println!("{} - Very Good",mark),
        mark @ 50..75 => println!("{} - Good",mark),
        mark => println!("{} - Need Improvement",mark),
    }
}

pub fn test_binding_operator() {

    let marks = 23;

    check_marks(marks);
}




// Your practical exercise
// Create a vector:
// let marks = vec![95, 80, 65, 35, 100];
// Use a for loop and match to classify each mark:
// - 90–100 → Excellent
// - 75–89 → Very Good
// - 50–74 → Good
// - Below 50 → Failed
// Requirements:
// 1. Iterate using &marks.
// 2. Use match with range patterns.
// 3. Print both the marks and their classification.
// 4. Don't use if-else.


pub fn nested_match_impl() {

    let marks = vec![95, 80, 65, 35, 100];

    for mark in &marks {
        match mark {
            value @ 90..=100 => println!("{} - Excellent",value),
            value @ 75..90 => println!("{} - Very Good",value),
            value @ 50..75 => println!("{} - Good",value),
            value => println!("{} - Failed",value),
        }
    }
}

enum EmployeeStatus {
    Active(u32),
    OnLeave(u32),
    Terminated,
}

pub fn display_status(status:EmployeeStatus) {
    match status {
        EmployeeStatus::Active(number @ 100..=200) => {
            println!("{} - Active employees in Special Range ",number);
        },
        EmployeeStatus::Active(number) => {
            println!("{} - Currently Working",number);
        },
        EmployeeStatus::OnLeave(number) => {
            println!("{} - Employee's OnLeave",number);
        },
        EmployeeStatus::Terminated => {
            println!("Employees Terminated!");
        },
    }
}


pub fn test_display_status() {
    let employee_status = EmployeeStatus::Active(100);

    display_status(employee_status);

    let emp_status = EmployeeStatus::OnLeave(5);

    display_status(emp_status);

    let emp_status01 = EmployeeStatus::Terminated;

    display_status(emp_status01);
}