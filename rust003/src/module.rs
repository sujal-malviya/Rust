// Your first module exercise
// Write a program with:
// 1. A module named calculator.
// 2. A public function named add() inside it.
// 3. The function should accept two i32 values and return their sum.
// 4. Call that function from main() and print the result.
// Expected output:
// Addition: 30

// Use 10 and 20 as your inputs.

mod calculator {
    pub fn add(x: i32, y: i32) -> i32 {
        x + y
    }
}
pub fn opr() {
    // let result = calculator::add(10,20);
    // println!("Result: {}",result);

    let result = school::student::get_name("Rahul".to_owned());
    println!("Result: {}", result);
    let result2 = school::student::get_age(10);
    println!("Age: {}", result2);
}

// Your next exercise
// Create the following structure:

// - Module school
// - Nested module student
//   - Public function get_name() returning a String containing "Rahul".
//   - Public function get_age() returning 20.
// Call both functions from main() and print their results.

mod school {
    pub mod student {
        pub fn get_name(name: String) -> String {
            name
        }
        pub fn get_age(x: i32) -> i32 {
            x
        }
    }
}
