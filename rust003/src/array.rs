// Create an array:
// let numbers = [10, 20, 30, 40, 50, 60, 70];

// Your task:
// 1. Create a slice containing 20, 30, 40, 50.
// 2. Print the slice.
// 3. Print its length.
// 4. Calculate the sum of its elements using a loop.

pub fn array_slicing() {
    let numbers = [10, 20, 30, 40, 50, 60, 70];

    let slice = &numbers[1..5];

    println!("Length : {}", slice.len());

    let mut sum = 0;
    for &number in slice {
        sum += number;
    }

    println!("Sum : {}", sum);

    let largest_num = slice_func(&numbers);
    println!("Largest :{}", largest_num);

    extract_string();

    let numbers = vec![15, 25, 35, 95, 45];

    let largest = slice_func(&numbers);

    println!("Largest in Vector: {largest}");
}

// Question 2
//  Function Using Slices

// Write a function that accepts &[i32] and returns the largest number. Test it with both an array and a vector.
fn slice_func(numbers: &[i32]) -> i32 {
    let mut largest = numbers[0];
    for i in 0..numbers.len() {
        if numbers[i] > largest {
            largest = numbers[i];
        }
    }
    largest
}

// Question 3
//  Mini Project — Text Extractor

// Given a string such as "Rust Programming Language", extract and print:
// - "Rust"
// - "Programming"
// - "Language"
// Use string slices and indexes. Be careful with byte positions.

fn extract_string() {
    let string = String::from("Rust Programming Language");

    for word in string.split_whitespace() {
        println!("{}", word);
    }
}
