// Your practical exercise
// Create a struct:
// struct Student {
//     name: String,
//     age: u32,
//     marks: u32,
// }


// Create a student instance and destructure it to:
// 1. Extract name and marks.
// 2. Ignore age using ...
// 3. Print the extracted values.
// Try it yourself and share your code. We'll review it, then move to more advanced patterns.



struct Student  {
    name:String,
    age:u32,
    marks:u32,
}


pub fn pattern_impl() {
    let student = Student {
        name:String::from("Sujal"),
        age:22,
        marks:70,
    };

    let Student  {
        name,
        marks,
        ..
    } = student;

    println!("{} {} ",name,marks);
}


// Your exercise
// Extend the enum with another variant:
// BankTransfer(String, u32)


// The two values represent:
// - Account holder name
// - Transfer amount
// Add a matching arm that extracts both values and prints them.


// enum Payment {
//     BankTransfer(String, u32),
// }

// fn bank_transfer_impl(payment: Payment) {
//     match payment {
//         Payment::BankTransfer(name, amount) => {
//             println!("Account Holder: {}", name);
//             println!("Transfer Amount: {}", amount);
//         }
//     }
// }

// pub fn checking_bank_transfer_impl() {
//     let transfer = Payment::BankTransfer(
//         String::from("Sujal"),
//         200
//     );

//     bank_transfer_impl(transfer);
// }

enum Payment {
    Cash(u32),
    BankTransfer(String, u32),
    Upi(u32,String),
}

struct Employee {
    name: String,
    payment: Payment,
}

pub fn display_employee(employee: Employee) {
    match employee {
        Employee {
            name,
            payment: Payment::Cash(amount),
        } => {
            println!("{} paid {} in cash", name, amount);
        }

        Employee {
            name,
            payment: Payment::BankTransfer(account, amount),
        } => {
            println!("{} transferred {} from {}", name, amount, account);
        }
        Employee {
            name,
            payment: Payment::Upi(amount,id), } => {
                println!("{} transferred {} rupee through {} id",name,amount,id);
        }
    }
}

pub fn test_employee_payment() {
    let payment = Payment::Cash(100);


    let payment_through_upi = Payment::Upi(200,String::from("sma23@axl"));
    let emp = Employee {
        name: String::from("Sujal"),
        payment: payment_through_upi,
    };

    display_employee(emp);
}

// Your match currently handles only two variants.

// When we add the UPI variant, Rust will require another matching arm because match must be exhaustive.

// Next, we'll add UPI and then move to if let patterns, match guards, and @ bindings.


