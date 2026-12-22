// pub fn calculate() {
//     println!("{}",25*7)
// }

use std::ffi::os_str::Display;


struct Employee {
    name:String,
    salary:f64,
}

struct Student {
    name:String,
    course:String,
}


trait Details {
    fn display_details(&self);
}

impl Details for Student {
    fn display_details(&self) {
        println!("Student name: {}",self.name);
        println!("Student course: {}",self.course);
    }
}

impl Details for Employee {
    fn display_details(&self) {
        println!("Employee name: {}",self.name);
        println!("Employee salary: {}",self.salary);
    }
}

pub fn display_details_all(detail:Vec<Box<&dyn Details>>) {
    for i in detail {
        i.display_details();
    }
}
pub fn static_poly_impl() {
    println!("This is Static Poly...");
    let student = Student {
        name:String::from("Shyam"),
        course:String::from("PCM"),
    };

    student.display_details();

    let employee = Employee {
        name:String::from("Rahul"),
        salary:30000.00,
    };

    employee.display_details();
    println!();
    println!("This one is dynamic Poly...");
    let detail: Vec<Box<&dyn Details>> = vec![
        Box::new(&student),
        Box::new(&employee)
    ];
    
    display_details_all(detail);


}


// Your practical exercise
// Create a trait named Payment with a method:
// fn pay(&self, amount: f64);


// Create two structs:
// - CreditCard
// - UPI
// Implement Payment for both:
// - CreditCard should print "Paid using Credit Card".
// - UPI should print "Paid using UPI".

trait Payment {
    fn pay(&self,amount:f64);
}

struct CreditCard {
    cardnumber:String,
}

struct UPI {
    upi_id:String,
}

impl Payment for CreditCard {
    fn pay(&self,amount:f64) {
        println!("{} rupee Paid by Credit Card",amount);
    }
}

impl Payment for UPI {
    fn pay(&self,amount:f64) {
        println!("{} rupee Paid by UPI",amount);
    }
}


fn display_for_all(payments:Vec<Box<dyn Payment>>,amount:f64) {

    for i in payments {
        i.pay(amount);
    }
}

pub fn credit_card_and_upi_payments() {
    let creditcard_payment = CreditCard {
        cardnumber:String::from("024190948XXXX"),
    };

    let upi_payment = UPI {
        upi_id:String::from("sjlkna@axl"),
    };

    
    creditcard_payment.pay(2000.00);

    upi_payment.pay(1000.00);

    let payments: Vec<Box<dyn Payment>> = vec![
        Box::new(creditcard_payment),
        Box::new(upi_payment)
        ];
    display_for_all(payments,500.00);
}


// Create these structs:
// 1. Engine with horsepower: u32.
// 2. Car with brand: String and engine: Engine.


struct Engine {
    horsepower:u32,
}

struct Car {
    brand:String,
    engine:Engine,
}


pub fn car_impl() {

    let toyota_engine = Engine {
        horsepower:200,
    };

    let car = Car {
        brand:String::from("Toyota"),
        engine:toyota_engine,
    };

    println!("Car's brand: {} and its horsepower: {}",car.brand,car.engine.horsepower);
}
