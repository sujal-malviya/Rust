use core::panic;
use std::result;



pub fn exp_raw_pointer() {
    let number = 100;

    let reference  = &number;

    let raw_pointer =  &number as *const i32;

    println!("Raw Pointer :{:p}",raw_pointer);

    unsafe {
        println!("Value : {}",*raw_pointer);
    }
}



// Your first exercise
// Create a function called raw_pointer_impl().
// Requirements:
// 1. Create an integer variable with value 500.
// 2. Create an immutable raw pointer using *const i32.
// 3. Dereference it inside an unsafe block.
// 4. Print the actual value.


pub fn raw_pointer_impl() {
    let num = 500;
    let num_raw_pointer =  &num as *const i32;

    println!("Raw Pointer {:p}",num_raw_pointer);

    unsafe {
        println!("Value: {}",*num_raw_pointer);
    }
}

pub fn mutable_raw_pointer() {
    // 1. Create a mutable integer variable with value 100.
    // 2. Create a mutable raw pointer (*mut i32).
    // 3. Use an unsafe block to change the value to 500.
    // 4. Print the updated value.

    let mut num = 500;
    let raw_pointer_mutable:*mut i32 = &mut num as *mut i32;

    unsafe {
        println!("Value before updation: {}",*raw_pointer_mutable);
        num += 50;
        println!("Value after updation: {}",*raw_pointer_mutable);
    }
}


pub fn null_pointer() {
    // 1. Create a null raw pointer of type *const i32.
    // 2. Check whether it is null using is_null().
    // 3. Print the result.
    let null_raw_pointer:*const i32 = std::ptr::null();

    let result = null_raw_pointer.is_null();

    println!("null_raw_pointer -> is it null: {}",result);
}


pub fn mutable_null_ptr() {
    let mut num = 100;

    let mut_ptr: *mut i32 = &mut num as *mut i32;

    unsafe {
        *mut_ptr = 50;
        println!("Updated value: {}", *mut_ptr);
    }
}


// Your exercise
// Create an unsafe function named multiply_numbers that:
// 1. Accepts two i32 parameters.
// 2. Returns their product.
// 3. Call it from another function using an unsafe block.
// 4. Print the result.


unsafe fn multiply_numbers(num1:i32,num2:i32)->i32 {
    num1*num2   
}

pub fn calling_unsafe() {
    let num1  = 10;
    let num2  = 20;
    unsafe {
        let result = multiply_numbers(num1,num2);
        println!("Prod = {}",result);
    }
}

static mut TOTAL:i32 = 100;

pub fn update_total() {
    let total_ptr = std::ptr::addr_of_mut!(TOTAL);
    unsafe {
        *total_ptr += 50;
        println!("Total: {}",*total_ptr);
    }
}

// static mut COUNTER: i32 = 0;

// pub fn update_counter() {
//     unsafe {
//         COUNTER = COUNTER + 1;
//         println!("Counter: {}", COUNTER);
//     }
// }

// Your exercise
// Create an unsafe trait named Details:
// 1. Declare a method display(&self).
// 2. Create a struct named Employee with name: String and salary: u32.
// 3. Implement the unsafe trait for Employee.
// 4. Print the employee's name and salary.
// 5. Call the method from main().

struct Employee {
    name:String,
    salary:u32,
}

unsafe trait Details {
    fn display(&self);
}

unsafe impl Details for Employee {
    fn display(&self) {
        println!("Name: {}",self.name);
        println!("salary: {}",self.salary);
    }
}

pub fn unsafe_method_call() {
    let empl = Employee {
        name:String::from("Rahul"),
        salary:20000,
    };

    empl.display();
}

// Your exercise
// Write a function:
// pub fn get_last_element(numbers: &[i32]) -> Option<i32>
// Requirements:
// 1. Handle an empty slice by returning None.
// 2. Get a raw pointer to the last element using as_ptr().
// 3. Dereference it inside an unsafe block.
// 4. Return the value wrapped in Some().

pub fn get_last_element(numbers: &[i32]) -> Option<i32> {
    if numbers.is_empty(){
        return None;
    }
    unsafe {
        let base_ptr = numbers.as_ptr();

        let last_indx = numbers.len()-1;

        let last_ptr = base_ptr.add(last_indx);
        Some(*last_ptr)
    }
}

pub fn test_get_last_ele () {
    let nums = [1,2,3,4,5];

    let result = get_last_element(&nums);
    println!("{:?}",result);
}


// Your exercise
// Create a trait named EmployeeData with an associated type named Salary.
// Requirements:
// 1. Create a struct Employee with name: String and salary: u32.
// 2. Implement EmployeeData for Employee.
// 3. Set Salary = u32.
// 4. Create a method get_salary() that returns Self::Salary.
// 5. Call the method and print the salary.


trait EmployeeData {
    type Salary;

    fn get_salary(&self) -> Self::Salary ;
}

impl EmployeeData for Employee {
    
    type Salary = u32;
    fn get_salary(&self) -> Self::Salary {
        self.salary
    }
}


pub fn testing_employee_data() {
    let empl =Employee {
        name:String::from("Rahul"),
        salary:20000,
    };

    let emp_salary = empl.get_salary();
    println!("Employee Salary: {}",emp_salary);
}


// Your exercise
// Create a generic trait:
// trait Payment<T = u32> {
//     fn pay(&self, amount: T);
// }


// Then:
// 1. Create a struct CashPayment.
// 2. Implement Payment without specifying a type. Use the default u32.
// 3. Create a struct CardPayment.
// 4. Implement Payment<f64> for CardPayment.
// 5. Print the payment amount inside each implementation.

struct CashPayment ;

trait Payment<T=u32> {
    fn pay(&self,amount: T);
}

impl Payment for CashPayment {
    fn pay(&self, amount: u32) {
        println!("Amount Paid By Cash: {}",amount);
    }

}

struct Cardpayment;

impl Payment<f64> for Cardpayment {
    fn pay(&self, amount: f64) {
        println!("Amount Paid by Card: {}",amount);
    }
}

pub fn testing() {
    let cashpay = CashPayment;
    cashpay.pay(2000);
    let cardpay = Cardpayment;
    cardpay.pay(1000.50);

}


// Your exercise
// Create a struct named Rectangle with:
// - width: u32
// - height: u32
use std::ops::Add;


#[derive(Debug)]
struct Rectangle {
    width:u32,
    height:u32,
}

pub fn impl_operator_oveloading() {

    let rectangle =Rectangle {
        width:10,
        height:2,
    };

    let rectangle2 = Rectangle {
        width:5,
        height:6,
    };

    let add_both = rectangle.add(rectangle2);

    println!("{:?}",add_both);


}

impl Add for Rectangle {
    type Output = Rectangle;

    fn add(self, other:Rectangle) -> Rectangle {
        Rectangle {
           width: self.width+other.width,
           height:  self.height+other.height,
        }
    }
}



// Exercise: Fully Qualified Syntax
// Create two traits:
// trait Email {
//     fn send(&self);
// }

// trait SMS {
//     fn send(&self);
// }


// Now complete these requirements:
// 1. Create a struct named Notification.
// 2. Implement Email for Notification. Print "Sending Email".
// 3. Implement SMS for Notification. Print "Sending SMS".
// 4. Create an instance of Notification.

// fully-Qualified Syntax
trait Email {
    fn send(&self);
}

trait SMS {
    fn send (&self);
}

struct Notification ;

impl Email for Notification {
    fn send(&self) {
        println!("Email Notification");
    }
}

impl  SMS for Notification {
    fn send (&self) {
        println!("SMS Notification");
    }
}

pub fn testing_sms_Email() {
    let email_notfctn = Notification;
    let sms_notifctn = Notification;

    Email::send(&email_notfctn);
    SMS::send(&sms_notifctn);
}

// // Supertraits

// Your exercise
// Create:
// 1. A trait Details with a method display_details().
// 2. A trait Employee that requires Details.
// 3. A method calculate_salary() inside Employee.
// 4. A struct Developer with name and salary.
// 5. Implement both traits for Developer.
// 6. Call both methods.

trait Detail {
    fn display_details(&self);
}

trait Employees:Detail {
    fn calculate_salary(&self);
}

struct Developer {
    name:String,
    salary:f64,
}

impl Detail for Developer {
    fn display_details(&self) {
        println!("Name: {}",self.name);
        self.calculate_salary();
    }
}

impl Employees for Developer {
    fn calculate_salary(&self) {
        println!("Salary: {}",self.salary);
    }
}
pub fn test_super_trait() {
    let employee01 = Developer {
        name:String::from("Rahul"),
        salary:20000.00,
    };
    
    employee01.display_details();

    
}


struct UserId(u32);

struct OrderId(u32);

fn display_userId(id:UserId){
    println!("User Id: {}",id.0);
}

fn display_orderId(id:OrderId) {
    println!("Order Id: {}",id.0);
}

pub fn test_user_and_orderid() {
    let userid = UserId(101);
    let orderid = OrderId(101);

    display_orderId(orderid);
    display_userId(userid);

}

type EmployeeId = u32;
type Salary = f64;


fn accept_empId_salary(empId:EmployeeId,sal:Salary) {
    println!("Employee Id : {} and Salary: {}",empId,sal);
}

pub fn checking_type_aliases() {
    accept_empId_salary(101, 10000.00);

}



// Your exercise
// Create a function named stop_program() that:
// 1. Returns the Never type !.
// 2. Uses panic!() with the message "Program stopped".
// 3. Call it from another function.

fn infinite_loop() -> ! {
    loop{
        println!("Running!");
    }
}
pub fn stop_program()-> ! {
    panic!("Program Stopped !");
}

pub fn calling_stop_program() {
    // infinite_loop();
    stop_program();
}

fn display_slice(num: &[i32]) {
    println!("Slice length: {}",num.len());
    for i in 0..num.len() {
        println!("value at {} = {}",i,num[i]);
    }
}

pub fn test_dynamic_size_type() {
    let numbers = [1,2,3,4,5];

    display_slice(&numbers);
}


// Your exercise
// Create two functions:
// - multiply(a: i32, b: i32) -> i32
// - subtract(a: i32, b: i32) -> i32

//Function Pointer

fn multiply(a:i32,b:i32)->i32 {
    a*b
}

fn subtract(a:i32,b:i32)->i32 {
    a-b
}

pub fn perform_operation(operation:fn(i32,i32)->i32) {
    let result= operation(10,20);
    println!("Result: {}",result);
}
pub fn test_function_pointer() {
    perform_operation(multiply);
    perform_operation(subtract);

}


// Returning CLosure 


// Your exercise
// Create a function named create_adder() that:
// 1. Accepts an integer x.
// 2. Returns a closure that accepts another integer y.
// 3. The closure returns x + y.
// 4. Test it with create_adder(10) and call the returned closure with 20 and 30.

fn create_adder(a:i32)->impl Fn(i32)->i32 {
    move |y|a + y
}

pub fn adder() {
    
    let result = create_adder(10);
    println!("{:?}",result(20));
}

macro_rules! display_sum {
    ($a:expr,$b:expr) => {
        println!("Sum = {}",$a+$b);
    };
}

pub fn test_macro() {
    display_sum!(10,20);
    display_sum!(50,30);

}

// Your exercise
// Create a macro named multiply_values! that:
// 1. Accepts multiple expressions.
// 2. Multiplies each expression by 2.
// 3. Prints each result.
// Expected usage:
// multiply_values!(10, 20, 30);


macro_rules! multiply_values {
    ($($x:expr),+) => {
        $(
            println!("{}",$x*$x);
        )+
    };
}

pub fn multiplying_value() {
    multiply_values!(10,20,30);
}

// Your exercise
// Create a macro named calculator! with three patterns:
// 1. add – addition
// 2. subtract – subtraction
// 3. multiply – multiplication
// Use this syntax:
// calculator!(add, 20, 10);
// calculator!(subtract, 20, 10);
// calculator!(multiply, 20, 10);

//Multiple Patterns in One macro : 

macro_rules! calculator {
    (add,($a:expr,$b:expr)) => {
        println!("SUM = {}",$a+$b);
    };

    (subtract,($a:expr,$b:expr)) => {
        println!("DIFF = {}",$a-$b);
    };

    (multiply,($a:expr,$b:expr)) => {
        println!("PROD = {}",$a*$b);
    };
}

pub fn multiple_pttrns_in_one_macro() {
    calculator!(add,(20,10));
    calculator!(subtract,(20,10));
    calculator!(multiply,(20,10));
}

// Returning values from macros

// Your exercise
// Create a macro named find_max! that:
// - Accepts two expressions.
// - Returns the larger value.
// - Stores the result in a variable and prints it.

macro_rules! find_max {
    ($a:expr,$b:expr) => {
        if $a>$b {
            $a
        }
        else {
            $b
        }
            
    };
}

pub fn test_find_max() {

    let result = find_max!(10,20);
    println!("Max_num: {}",result);

}

//  Procedural Macros

