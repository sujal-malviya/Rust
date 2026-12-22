use crate::List::Cons;
mod lib;
use crate::lib::reference_cycle_check;
fn main() {
    // println!("Hello, world!");
    // rc_impl_update();
    reference_cycle_check();
}

// Create a Box containing an integer and then:
// 1. Print its value.
// 2. Create another variable by dereferencing the Box.
// 3. Print both values.

fn box_impl() {
    let number =  Box::new(100);
    println!("Number:  {}",number);

    let another_var = *number;

    println!("Number: {} and Another_Number: {}",number,another_var);
}

fn box_impl_01() { 
    
    let a = Box::new(100);
    let b = *a;

    println!("a = {}", a);
    println!("b = {}", b);

}

struct Employee {
    name:String,
    salary:f64,
}

fn box_with_struct() {

    // let employee = Employee {
    //     name:String::from("Sujal"),
    //     salary:20000.00,
    // };

    let employee = Box::new(Employee {
        name:String::from("Sujal"),
        salary:40000.00,
    });

    println!("{}",employee.name);
    println!("{}",employee.salary);
    
}


enum List  {
    Cons(i32, Box<List>),
    Nil,
}
fn link_list_impl () {
    let linklist = List::Cons(
        01,
        Box::new(
            List::Cons(02,
            Box::new(
                List::Cons(03,
                Box::new(List::Nil)
            )
            )
        )
        )
    );
    

}