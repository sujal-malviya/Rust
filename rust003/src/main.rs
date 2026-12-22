// use crate::a::{count_num};
// use crate::b::{mark_anaylyzer};
// use crate::c::{opr_tuple, student_info, swap_via_destructuring, tuple_destructuring};
// use crate::{d::{count_vow_conso, reverse_String, string_opr, word_counter}, vector::vector_opr};
// use crate::vector::largest_number;
// use crate::array::array_slicing;
// use crate::borrow::borrowing;
// use crate::mutable_borrow::square;
// use crate::structure::employee_info;
// use crate::tuplestruct::tuple_structs;
// use crate::unitstructs::unit_struct_impl;
// use crate::impl_struct::impl_structure;
// use crate::associated_fn::implement;
// use crate::rectangle::rectangle_info;
// use crate::enums::display_directions;
// use crate::options::options_with_enum;
// use crate::module::opr;
// use crate::company::employee;
// use crate::collections as other_collections;
// use crate::error::panic_impl;
// use crate::emp_std::student::display;
// use crate::payments::cash::payment;
// use crate::vector::genric_impl;
use crate::testfile::test::{self, multiply};
mod testfile;
mod payments;
mod emp_std;
mod error;
mod collections;
mod company;
mod a;
mod array;
mod associated_fn;
mod b;
mod borrow;
mod c;
mod d;
mod enums;
mod impl_struct;
mod module;
mod mutable_borrow;
mod options;
mod rectangle;
mod structure;
mod tuplestruct;
mod unitstructs;
mod vector;
fn main() {
    //    printArray();
    // let Result = sum_of_array();
    // println!("Sum: {Result}");

    // let result = largest_num();
    // print!("Largest : {result}");

    // reverse_arr();

    // count_num();
    // mark_anaylyzer();

    // let student = ("Rahul", 21, 85.5);

    // let (name, age, marks) = student;

    // println!("{name}");
    // println!("{age}");
    // println!("{marks}");

    // student_info();
    // tuple_destructuring();
    // swap_via_destructuring();

    // let result  = opr_tuple(12, 14);
    // println!("Result = {:?}",result);

    // string_opr();

    // reverse_String();

    // count_vow_conso();

    // is_pallindrome("hello");
    // let result = word_counter("Rust is a systems programming language");
    // println!("Word Count is : {result}");

    // vector_opr();

    // largest_number();

    // array_slicing();
    // borrowing();
    // let n = 5;
    // let sq_of_n = square(&n);
    // println!("Square of {n} is {}",sq_of_n);

    // employee_info();

    // tuple_structs();
    // unit_struct_impl();
    // impl_structure();

    // implement();

    // rectangle_info();

    // display_directions();

    // options_with_enum();

    // opr();
    // company::employee::get_info();

    // collections::vector::vector_impl();
    // collections::hashmap::word_frequency_counter();
    // let  naem = String::from("sujal");
    // let name = naem.clone();
    // println!("{}",name);
    // // naem = "sam";
    // println!("{}",naem);
    // panic_impl();
    // checking_vec_opr();
    // genric_impl();
    // display();
    // payment();
    // let result = testfile::test::multiply(5, 4);
    // println!("Result: {}", result);

    let result = testfile::test::is_even(12);
    println!("Even Number: {}",result);

}
