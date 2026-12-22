use std::io;

pub fn display() {
    let x= 5;
    let square = |x:i32| x*x;

    let result = square(x);
    println!("Square of {} = {}",x,result);

}

// Exercise: Write a closure that accepts a String and returns its length as usize. Use it to calculate the length of "Programming".

pub fn calculate_length() {

    let str1 = String::from("Programming");

    let calculate =  |str1:&str|->usize {
        let length= str1.len();
        length
    };

    let result = calculate(&str1);
    println!("Length: {}",result);
}
// Write a closure that accepts an employee's salary (f64) and returns:
// - Salary greater than or equal to 50,000 → "High Salary"
// - Salary below 50,000 → "Low Salary"
// Test it with 60000.0 and 30000.0.

pub fn exp() {

    let mut emp_sal = String::new();

    io::stdin().read_line(&mut emp_sal).expect("Please enter valid input");

    let emp_sal:f64 = match emp_sal.trim().parse() {
        Ok(value)=>value,
        Err(error)=>0.0,
    };

    let calculate_sal = |emp_sal:f64|->String {
        if emp_sal>=50000.00 {
           return String::from("High Salary") 
        }
        String::from("Low Salary")
    };
    let result = calculate_sal(emp_sal);
    println!("Salary type: {}",result);
}

pub fn exp_01() {

    let int_vec = vec![10,20,30,40,50];

    let check_num = |number:i32| number>25;

    for i in &int_vec {
        if check_num(*i) {
            println!("{}",i);
        }
    }
}