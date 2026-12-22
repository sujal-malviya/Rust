// Practice Question 2
// Write a function called add_text().

// Requirements:
// 1. Create a mutable String containing "Hello".
// 2. Pass it to add_text() using &mut.
// 3. Inside the function, append " Rust" using push_str().
// 4. Print the modified original String.
// Expected output:
// Hello Rust

pub fn mutable_str() {
    let mut name = String::from("Hello");
    println!("Before : {}", name);
    add_text(&mut name);

    println!("After : {}", name);
}

fn add_text(text: &mut String) {
    text.push_str(" Rust!!!");
}

// Question 3 — Mini Project: Safe Reference

// Write a function that:
// 1. Accepts a reference to an integer: &i32.
// 2. Returns its square.
// 3. Does not take ownership of the original value.
// Example:
// let number = 5;
// let result = square(&number);

// println!("{result}"); // 25
// println!("{number}"); // 5

// Send me your answers one at a time.

pub fn square(num: &i32) -> i32 {
    num * num
}
