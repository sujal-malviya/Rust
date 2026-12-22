// Question 1
//  Vector Operations

// Create a vector containing five numbers.
// 1. Print all elements.
// 2. Add two new numbers using push().
// 3. Remove the last element using pop().
// 4. Print the updated vector.
// 5. Print its length.

use core::num;
use std::result;
// use std::intrinsics::simd::SimdAlign::Vector;

pub fn vector_opr() {
    let mut number = vec![10, 20, 30, 40, 50];
    number.push(60);
    number.push(70);
    number.pop();

    println!("{:?}", number);
    println!("Lenght of Vector : {}", number.len());
}

// Question 2
//  **Find the Largest Number

// Create a vector of integers and find the largest number using a loop.

// Do not use .max().
pub fn largest_number() {
    let mut number: Vec<i32> = Vec::new();
    number.push(10);
    number.push(20);
    number.push(30);
    number.push(40);
    number.push(50);
    number.push(60);
    number.push(70);
    number.push(80);

    let mut largest = number[0];

    for i in 0..number.len() {
        if largest < number[i] {
            largest = number[i];
        }
    }

    println!("Largest Element : {}", largest);
}

// Question 3 — Mini Project
//  Student Marks Analyzer

// Create a vector to store student marks and calculate:
// - Total marks
// - Average marks
// - Highest marks
// - Lowest marks
// - Number of passing and failing students
// Use a passing mark of 60.


pub fn checking_vec_opr() {
    let vec = vec![1,2,3,4];

    // println!("{}",vec[4]);
    println!("{:?}",vec.get(3));
}


pub fn genric_impl() {
    print_name("Sujal");
    print_name(100);
    print_name(25.5);
}


fn print_name<T:std::fmt::Display>(val:T) {
    println!("value: {}",val);
}