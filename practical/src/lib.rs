// Exercise 1 – Advanced traits and associated types
// Create a trait named EmployeeDetails with:
// - An associated type named Salary.
// - A method get_salary() that returns Self::Salary.
// - A method display_details().
// Then implement this trait for an Employee struct containing:

struct Employee {
    name:String,
    salary:u32,
}

trait EmployeeDetails {
    type Salary ;

    fn get_salary(&self) -> Self::Salary;
    fn display_details(&self);
}

// impl EmployeeDetails for Employee {
//     type Salary = u32;
//     fn get_salary(&self) -> Self::Salary {
//         self.salary
//     }

//     fn display_details(&self) {
//         println!("Name: {}",self.name);
//         println!("Salary: {}",self.salary);
//     }
// }

// pub fn testing_func() {
//     let emp =  Employee {
//         name:String::from("Rahul"),
//         salary:20000,
//     };
//     let emp_sal = emp.get_salary();
//     println!("Employee Sal: {}",emp_sal);

//     emp.display_details();

// }


struct Student {
    name:String,
    course:String,
}

trait Detail {
    fn display_details(&self);
}

impl Detail for Employee {
    fn display_details(&self) {
        println!("Name: {}",self.name);
        println!("Salary: {}",self.salary);
    }
}

impl Detail for Student {
    fn display_details(&self) {
        println!("Name: {}",self.name);
        println!("Course: {}",self.course);
    }
}

pub fn dynamic_method(item:Vec<&dyn Detail>) {
    for it in item {
        it.display_details();
    }
}

pub fn test_dynamic_dispatch() {

    let employee = Employee {
        name:String::from("Rahul"),
        salary:20000,
    };

    let student = Student {
        name:String::from("Ram"),
        course:String::from("PCM"),
    };

    let items:Vec<&dyn Detail> = vec![&employee,&student];

    dynamic_method(items);
}


// Exercise 3 – Unsafe Rust
// Create a function named get_second_element that:
// 1. Accepts a slice of i32.
// 2. Returns Option<i32>.
// 3. Uses as_ptr() to obtain a raw pointer.
// 4. Uses pointer arithmetic to access the second element.
// 5. Handles an array with fewer than two elements safely.

fn get_second_element(numbers: &[i32]) -> Option<i32> {

    if numbers.len() < 2 {
        return None;
    }

    let base_ptr = numbers.as_ptr();

    unsafe {
        let second_ptr = base_ptr.add(1);
        Some(*second_ptr)
    }
}

pub fn test_raw_pointer() {

    let numbers = [1, 2, 3, 4, 5];

    let result = get_second_element(&numbers);

    println!("Result: {:?}", result);
}


// Exercise 4 – One more unsafe challenge
// Now implement:
// fn get_element(numbers: &[i32], index: usize) -> Option<i32>


// Requirements:
// - Accept any index.
// - Use as_ptr() and .add(index).
// - Return None if the index is out of bounds.
// - Dereference only inside unsafe.


fn get_element(numbers: &[i32],index:usize)->Option<i32>{
    if index >=     numbers.len() {
        return None
    }

    let base_ptr = numbers.as_ptr();

    unsafe{
        let index_ptr = base_ptr.add(index);
        Some(*index_ptr)
    }
    
}

pub fn test_raw_pointer_case() {
    let number = [1,2,3,4,5];

    let result = get_element(&number,3);
    println!("Result: {:?}",result);
}


// Your task:
// 1. Call the received function with 10 and 20.
// 2. Print the result.
// 3. Call calculate with both add and multiply.


// fn add(a:i32,b:i32) -> i32 {
//     a+b
//     }

//     fn multiply(a:i32,b:i32) -> i32 {
//     a*b
//     }

// fn calculate(opr: fn(i32,i32) -> i32,x:i32,y:i32) {
//     println!("Result : {}",opr(x,y))
// }

// pub fn test_calculate() {
//     calculate(add,10 ,5);
//     calculate(multiply,10 ,5);


// }

fn create_multiplier(factor:i32) -> impl Fn(i32) ->i32 {
   move |num|num*factor
}


pub fn test_create_multiplier() {
    let result = create_multiplier(2);
    let double = result(10);
    println!("double: {}",double);

}


// Macros
// Let's test your declarative macro knowledge.

// Create a macro named calculate! that:
// - Accepts two numbers.
// - Accepts an operation (add or multiply).
// - Returns the calculated result.

macro_rules! calculator {
    (addition,($a:expr,$b:expr)) => {
        $a+$b
    };

    (subtract,($a:expr,$b:expr)) => {
        println!("DIFF = {}",$a-$b);
    };

    (multiply,($a:expr,$b:expr)) => {
        println!("PROD = {}",$a*$b);
    };
}

pub fn test_macro() {
    let sum = calculator!(addition,(10,20));
    println!("SUM = {}",sum);
}