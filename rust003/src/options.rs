fn option_impl(val: Option<i32>) {
    match val {
        Option::Some(x) => println!("val: {}", x),
        Option::None => println!("No value available"),
    }
}

pub fn options_with_enum() {
    // let o1 = Option::Some(10);
    // option_impl(o1);
    // let o2 =  Option::None;
    // option_impl(o2);

    // let op1 = accept_option(Some(10));
    // println!("Value: {}",op1);
    // let op2 = accept_option(None);
    // println!("Value: {}",op2);

    // let number1 = Some(100);
    // let number2 = None;
    // let_else(number1);
    // let_else(number2);

    // let number1 = Some(100);
    // let number2 = None;

    // let result = unwrap_or(number1);
    // let result1= unwrap_or(number2);

    // println!("Result is : {}",result);
    // println!("Result is : {}",result1);

    let number1 = Some(100);
    let number2 = None;
    // let r1 = unwrap_fn(number1);
    // let r2 = unwrap_fn(number2);
    //     // when calling unwrap func while passing the argument as None so it will cause a panic at runtime .
    //     thread 'main' (15172) panicked at src\options.rs:150:27:
    // called `Option::unwrap()` on a `None` value
    // note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    // println!("Result 1: {}", r1);
    // println!("Result 2: {}",r2);

    // let r1 = unwrap_or_demo(number1);
    // let r2 = unwrap_or_demo(number2);

    // println!("Result is : {}",r1);
    // println!("Result is : {}",r2);

    // let result = check_val(number1);
    // let result1 = check_val(number2);
    // println!("Result is : {}",result);
    // println!("Result is : {}",result1);

    let result = check_val1(number1);
    let result1 = check_val1(number2);
    println!("Result is : {}", result);
    println!("Result is : {}", result1);
}

// Your next exercise
// Write a function that accepts Option<i32> and returns an i32.

// Rules:
// - If the value is Some(x), return x.
// - If the value is None, return 0.
// Use match to implement it.

fn accept_option(val: Option<i32>) -> i32 {
    match val {
        Option::Some(x) => x,
        Option::None => 0,
    }
}

// Your exercise
// Write a program using if let:
// 1. Create number1 = Some(50).
// 2. Create number2: Option<i32> = None.
// 3. Use if let to print the value when it exists.
// 4. If the value is None, print nothing.

fn if_let_impl() {
    let number1 = Some(50);
    if let Some(value) = number1 {
        println!("{}", value);
    }

    let number2: Option<i32> = None;
    if let Some(value) = number2 {
        println!("{}", value);
    }
}

// Your exercise
// Write a function that accepts Option<i32>.

// Use if let and else:
// - If the value is Some(x), print "Number is: x".
// - If the value is None, print "No number found".
// Call the function twice: once with Some(100) and once with None.

fn if_let_else_let(number: Option<i32>) {
    // let number:Option<i32> = Some(100);

    if let Some(x) = number {
        println!("Value is {}", x);
    } else {
        println!("No value available");
    }
}

// Your exercise
// Write a function that accepts Option<i32>.

// Use let else to:
// 1. Extract the value if it is Some(x).
// 2. If it is None, print "No number found" and return.
// 3. If it is Some(x), print "Number found: x".
// Call the function with Some(50) and None.

fn let_else(number: Option<i32>) {
    let Some(value) = number else {
        println!("No number found");
        return;
    };
    println!("Number found: {}", value);
}

// Your exercise
// Create a function:
// fn get_value(number: Option<i32>) -> i32

// Implement it using unwrap_or().
// - Some(50) should return 50.
// - None should return 0.

fn unwrap_or(number: Option<i32>) -> i32 {
    let number1 = number.unwrap_or(0);
    number1
}

// Your exercise
// Write a function:
// fn check_number(number: Option<i32>) -> i32

// Use unwrap_or() to return -1 when no value exists.

// Test it with:
// - Some(75)
// - None
fn unwrap_fn(number: Option<i32>) -> i32 {
    let number1 = number.unwrap();
    number1
}

// One small exercise
// Implement this function:
// fn check_number(number: Option<i32>) -> i32

// Requirements:
// - Use unwrap_or().
// - Return the contained value when it is Some.
// - Return -1 when it is None.
// Test it with Some(75) and None.

fn unwrap_or_demo(number: Option<i32>) -> i32 {
    number.unwrap_or(-1)
}

fn check_val(number: Option<i32>) -> bool {
    let result1 = number.is_some();
    result1
}

fn check_val1(number: Option<i32>) -> bool {
    number.is_none()
}

fn double_option(number: Option<i32>) -> Option<i32> {
    number.map(|value| value * 2)
}

fn check_and_double(number: Option<i32>) -> Option<i32> {
    let n = number.and_then(|value| if value > 10 { Some(value * 2) } else { None });
    n
}

enum Payment {
    Cash(u32),
    Card(String),
    Upi(String),
    Failed,
}

fn process_payment(payment: Payment) {
    match payment {
        Payment::Card(x) => println!("{}", x),
        Payment::Cash(x) => println!("{}", x),
        Payment::Upi(x) => println!("{}", x),
        Payment::Failed => println!("Payment Failed"),
    }
}
