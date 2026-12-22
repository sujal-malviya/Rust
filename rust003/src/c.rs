// Challenge 1 — Student information

// // Create a tuple containing a student's name, age, and marks. Print each value separately.

pub fn student_info() {
    let student = ("sujal", 22, 95);

    println!("Student Name : {}", student.0);
    println!("Age : {}", student.1);
    println!("Mark : {}", student.2);
}

// Challenge 2 — Tuple destructuring

// Create a tuple containing two integers and one floating-point number. Destructure it into three variables and print them.

pub fn tuple_destructuring() {
    let volume = (22, 23, 96.1);

    let (width, breadth, height) = volume;

    println!("Width : {}", width);
    println!("Breadth : {}", breadth);
    println!("Height : {}", height);
}

// Challenge 3 — Swap two numbers

// Use tuple destructuring to swap two variables.

// Hint:
// (a, b) = (b, a);

pub fn swap_via_destructuring() {
    let tuple = (10, 20);

    let (mut a, mut b) = tuple;

    println!("A = {a}\nB = {b}");
    (a, b) = (b, a);
    println!("A = {a}\nB = {b}");
}

// Challenge 4 — Function returning a tuple

// Write a function that receives two integers and returns:
// - Their sum
// - Their difference
// - Their product
// Return all three values as a tuple.

pub fn opr_tuple(a: i32, b: i32) -> (i32, i32, i32) {
    let sum = a + b;
    let diff: i32 = a - b;
    let product = a * b;

    (sum, diff, product)
}
