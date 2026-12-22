use core::num;
use std::sync::RwLock;
use std::{result, vec};
use std::iter::Sum;
fn main() {
    // flat_map_impl();

    // let mut counter = Counter {count:0};

    // while let Some(value) = counter.next() {
    //     println!("{}",value);
    // }

    // let result:Vec<u32> = counter.collect();
    // println!("{:?}",result);
    // let result:Vec<u32> = counter.filter(|num|*num > 4)
    // .map(|num|num*2)
    // .collect();

    // println!("{:?}",result);
    practise_iterator();
}
// Write a program that:
// 1. Creates a vector containing [10, 20, 30, 40, 50].
// 2. Creates an iterator using .iter().
// 3. Uses .next() to retrieve all five elements.
// 4. Calls .next() one additional time.
// 5. Prints the result of every call.

fn exercise() {
    let numbers = vec![10,20,30,40,50];

    let mut it =  numbers.iter();

    println!("{:?}",it.next());
    println!("{:?}",it.next());
    println!("{:?}",it.next());
    println!("{:?}",it.next());
    println!("{:?}",it.next());
    println!("{:?}",it.next());
}

// Exercise 2: .iter_mut()
// Write a program that:
// 1. Creates a mutable vector: [10, 20, 30, 40, 50].
// 2. Uses .iter_mut() to iterate through its elements.
// 3. Adds 5 to every element.
// 4. Prints the updated vector

fn excercise_01() {
    let mut numbers = vec![10,20,30,40,50];

    for number in  numbers.iter_mut(){
        *number += 10;
    }

    println!("{:?}",numbers);
    
}

// Create a vector:
// let numbers = vec![2, 4, 6, 8, 10];


// Using .iter(), .map() and .collect():
// 1. Multiply every element by 3.
// 2. Store the results in a new vector.
// 3. Print the new vector.

fn map_excercise() {
    let numbers = vec![2,4,6,8,10];

    let result:Vec<i32> = 
    numbers.iter().
    map(|number| number*3)
    .collect();

    println!("{:?}",result);
}

// Create a vector:
// let numbers = vec![5, 10, 15, 20, 25, 30, 35];


// Using .iter(), .filter() and .collect():
// 1. Select only numbers divisible by 10.
// 2. Store them in a new vector.
// 3. Print the result.

fn filter_excercise() {
    let numbers = vec![5,10,15,20,25,30,35];

    let result:Vec<i32> = 
    numbers.iter().
    filter(|number: &&i32|**number%10==0).
    copied().
    collect();

    println!("{:?}",result);
}
// Exercise: Combine filter() and map()
// Given:
// let numbers = vec![5, 10, 15, 20, 25, 30, 35];


// Perform these operations:
// 1. Select only numbers greater than 15.
// 2. Multiply each selected number by 2.
// 3. Store the result in a new Vec<i32>.
// 4. Print the result.
// Expected output:
// [40, 50, 60, 70]

fn map_filter_excercise() {
    let numbers = vec![5,10,15,20,25,30,35];

    let result:Vec<i32> = 
    numbers.iter()
    .filter(|number|**number>15)
    .map(|number|*number*2)
    .collect();

    println!("{:?}",result);
}

// Create a vector [10, 20, 30, 40, 50].

// Using .iter().for_each():
// 1. Print the square of every element.
// 2. Do not use a traditional for loop.

fn foreach_excercise() {

    let numbers = vec![10,20,30,40,50];

    numbers.iter().for_each(|number|{
        println!("{}",number*number);
    });
}

// Create a vector:
// let numbers = vec![5, 10, 15, 20, 25];


// Use .iter().fold() to calculate the sum of all elements.

// Print the final sum.

fn fold_excercise() {
    let numbers = vec![10,20,30,40,50];

    let result = numbers.iter().fold(0,|acc,number|{
        acc+number
    });

    println!("SUM = {}",result);
}

// Create a vector:
// let marks = vec![85, 90, 76, 95, 88];


// Use .iter().enumerate() to print:


fn enumerate_excercise() {
    let marks = vec![85,90,76,95,88];

    for (i,mark) in marks.iter().enumerate() {
        println!("{} : {}",i,mark);
    }
}


// let numbers = vec![10, 20, 30, 40, 50];


// Write code to:
// 1. Calculate the sum using .iter().sum().
// 2. Count the elements using .iter().count().
// 3. Print both results.

fn sum_and_count_impl() {
    let numbers = vec![10,20,30,40,50];

    let result:i32= numbers.iter().sum() ;
    // let result1 = numbers.iter().count();

    println!("SUM: {}",result);
}

// Using the same vector:
// let numbers = vec![10, 20, 30, 40, 50];


// Write code to check:
// 1. Does any number exceed 45?
// 2. Are all numbers greater than 5?
// 3. Are all numbers even?

fn any_and_all_impl() {
    let numbers = vec![10,20,30,40,50];

    let result = numbers.iter().any(|&num|num>45);

    let result1 =  numbers.iter().all(|&num|num>5 );
    let result2 =  numbers.iter().all(|&num|num%2==0);

    println!("Does number exceeds 45 : {}",result);
    println!("Are all number greater than 5 : {}",result1);
    println!("Are all number even  : {}",result2);

}


// Using the vector:
// let numbers = vec![10, 15, 20, 25, 30, 35];


// 1. Find the first number greater than 20.
// 2. Find the first number divisible by 10.
// 3. Try finding the first number greater than 100.


fn find_impl() {
    let numbers = vec![10,15,20,25,30,35];

    let result = numbers.iter().find(|&&num|num>20);
    let result1 = numbers.iter().find(|&&num|num%10==0);
    let result2 = numbers.iter().find(|&&num|num>100);

    println!("first num greater than 20: {:?}",result);
    println!("first num divisible by 10 : {:?}",result1);
    println!("first num greater than 100: {:?}",result2);
}

// Your exercise: Using [10, 15, 20, 25, 30, 35], find:
// 1. Index of the first number greater than 20.
// 2. Index of the first number divisible by 10.
// 3. Index of the first number greater than 100.

fn position_impl() {
    let numbers = vec![10,15,20,25,30,35];

    let result = numbers.iter().position(|&num|num>20);
    let result1 = numbers.iter().position(|&num|num%10==0);
    let result2 = numbers.iter().position(|&num|num>100);

    println!("first num greater than 20: {:?}",result);
    println!("first num divisible by 10 : {:?}",result1);
    println!("first num greater than 100: {:?}",result2);
}


// Write code to:
// 1. Find the minimum value using .min().
// 2. Find the maximum value using .max().
// 3. Print both results.

fn min_and_max_impl() {
    let numbers = vec![10,15,20,25,30,35];

    let result = numbers.iter().min();
    let result1 = numbers.iter().max();
    

    println!("Minimum: {:?}",result);
    println!("Maximum : {:?}",result1);
    
}

// Given:
// let numbers = vec![10, 15, 20, 25, 30, 35];


// Use iterator methods to:
// 1. Filter numbers greater than 20.
// 2. Multiply each filtered number by 2 using map().
// 3. Collect the result into a new Vec<i32>.
// 4. Print the new vector.


fn filter_and_map_impl () {
    let numbers  = vec![10,15,20,25,30,35];

    let result:Vec<i32> = numbers.iter()
    .filter(|num|**num>20)
    .map(|num|num*2)
    .collect();


    println!("Result: {:?}",result);
}


// Create two vectors:
// let employees = vec!["Rahul", "Amit", "Sujal"];
// let salaries = vec![30000, 40000, 50000];


// Use zip() to combine employee names and salaries, collect them into a vector, and print the result.

fn zip_impl() {
    let  employees = vec!["Rahul", "Amit", "Sujal"];
    let salaries = vec![30000, 40000,5000];

    let result:Vec<(&str,i32)> = employees.iter()
    .copied()
    .zip(salaries.iter().copied())
    .collect();

    println!("Result: {:?}",result);
}

// Using:
// let numbers = vec![10, 20, 30, 40, 50, 60, 70];
// Write code to:
// 1. Get the first four elements using take().
// 2. Skip the first three elements using skip().
// 3. Print both results.


fn take_and_skip_impl () {

    let numbers = vec![10, 20, 30, 40, 50, 60, 70];

    let first_four:Vec<i32> = numbers.iter().copied().take(4).collect();
    let remaining_ele:Vec<i32> = numbers.iter().copied().skip(4).collect();

    println!("First four elements: {:?}",first_four);
    println!("Remaining  elements: {:?}",remaining_ele);
}


// Given:
// let values = vec!["100", "hello", "200", "rust", "300"];


// Use filter_map() to convert valid strings into i32 values and discard invalid ones.

fn filtr_map_impl() {
    let values = vec!["100", "hello", "200", "rust", "300"];

    let new_values:Vec<i32> =  values.iter()
    .filter_map(|num|num.parse::<i32>().ok())
    .collect();

    println!("New values: {:?}",new_values);
}

// Given:
// let numbers = vec![
//     vec![10, 20],
//     vec![30, 40],
//     vec![50, 60]
// ];


// Use flat_map() to convert this nested vector into one flat Vec<i32>.

fn flat_map_impl() {

     let numbers = vec![
    vec![10, 20],
    vec![30, 40],
    vec![50, 60]
    ];

    let result:Vec<i32> = numbers.iter()
    .flat_map(|num|num.iter().copied())
    .collect();

    println!("Result is : {:?}",result);
}

struct Counter {
    count :u32,
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count<10 {
            self.count += 2;
            Some(self.count)
        } else {
            None
        }
    }
}

// Create an employee salary analyzer.

// Given:
// let salaries = vec![25000, 45000, 60000, 35000, 80000, 55000, 20000];


// Implement a function that:
// 1. Uses filter() to select salaries greater than or equal to 40,000.
// 2. Uses map() to increase those salaries by 10%.
// 3. Uses collect() to store updated salaries in a new vector.
// 4. Uses sum() to calculate the total updated salary.
// 5. Uses count() to count employees receiving the increase.
// 6. Prints the updated salaries, total, and employee count.

fn practise_iterator() {

    let salaries = vec![25000, 45000, 60000, 35000, 80000, 55000, 20000];

     let result:Vec<i32> = salaries.iter()
     .filter(|value|**value >= 40000)
     .map(|value| (*value + (*value/10)))
     .collect();

    let total_salary:i32 = result.iter().sum();

    let count_emp = result.iter().count();

    println!("Total salary: {}",total_salary); 
    println!("Emp count: {}",count_emp); 

}
