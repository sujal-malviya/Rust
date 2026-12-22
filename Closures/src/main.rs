use crate::lib::{display,calculate_length,exp,exp_01};
mod lib;


fn main() {
   
//    let is_even = |a:i32|a%2==0;


//    let result = is_even(10);
//    println!("Even: {}",result);
//    let result1 = is_even(7);
//    println!("Even: {}",result1);

    // let tax = 18;

    // let calculate = |product: u32| product+ product*tax/100 ;

    // // let result = calculate(1000);

    // println!("Result: {}",calculate(1000));

    //with mutable borrow closure example 
    let mut count = 0;

    // closures is mutable becauseing it is capturing a mutable value so to capture it . it should also be mutable .
    let mut increment = || count+=1;

    increment();
    increment();
    increment();

    // println!("Count: {}",count);

    // immutable example : closures
    let name = String::from("Rust");

    let closures = || println!("Language: {}",name);

    // closures();
    
    // as we are only reading so the name will get printed ,we have not tranfered the ownership .
    // println!("Original: {}",name);


    // Move Ownership : Closure example

    // let name1 = String::from("CPP");

    // let tranfer_name = move || println!("Langauge: {}",name1);

    // tranfer_name();
    // it will not get printed because the ownership is been transfered .
    // println!("Orginal: {}",name1);

    // let number = 100;

    // let display = move || {
    //     println!("Number: {}", number);
    // };
    // println!("this will work because here copy trait is applied.");
    // display();

    // println!("Original: {}", number);
    // test();

    exp_01();
}

// fn test() {
//     let numbers = vec![10, 20, 30];

//     let display = move || {
//         println!("{:?}", numbers);
//     };

    // display();
    // display();

//     println!("{:?}", numbers);
// }