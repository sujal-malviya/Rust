// Practice — Question 1
// Write a function:
// fn calculate_length(text: &String) -> usize

// Requirements:
// 1. Create a String containing "Programming".
// 2. Pass it to the function using &.
// 3. Return its length.
// 4. Print the original String after calling the function.
// The main goal: Demonstrate that the original String remains usable after borrowing it.

// Send me your code, and we'll build on this with mutable references (&mut).
pub fn borrowing() {
    let string = String::from("Programming");

    let length = calcualte_length(&string);

    println!("Lenght is : {}", length);
}

fn calcualte_length(text: &String) -> usize {
    text.len()
}
