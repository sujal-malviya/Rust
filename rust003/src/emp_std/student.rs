use crate::company::employee;
use crate::emp_std::student;

// use crate::{company::employee, emp_std::{employee::Employee, student}};
use super::traits::{Details, print_details};
use super::employee::Employee;
 struct Student {
     name :String,
    course: String,
}

impl Details for Student {
    fn display_details(&self) {
        println!("Name: {}",self.name);
        println!("Course: {}",self.course);
    }
}

pub fn display() {
    let student: Student = Student {
        name:String::from("Sujal"),
        course:String::from("PCM"),
    };

    let employee = Employee {
        name:String::from("Rahul"),
        salary:3000.00,
    };

    let detail:Vec<&dyn Details> = vec![&employee,&student];

    // for d in detail {
    //     d.display_details();
    // }
    // print_details(&student);
    // print_details(&employee);
    static_details(&student);
    static_details(&employee);

    let emp_detail:&dyn Details = &employee;
    let stud_detail:&dyn Details = &student;

    dynamic_details(stud_detail);
    dynamic_details(emp_detail);

}

pub fn static_details<T: Details>(item: &T) {
    // print_details(item);
    item.display_details();
}

pub fn dynamic_details(item: &dyn Details) {
    item.display_details();
}