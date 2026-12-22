use std::rc::{Rc, Weak};
use std::cell::{Ref, RefCell};
fn create_number() ->Box<i32> {
    Box::new(500)
}


pub fn  create_number_call() {
    // let result = create_number();

    // let actual_number = *result;
    // println!("Result: {}",result);
    // println!("Result: {}",actual_number);

    
    let name = Box::new(String::from("Rust"));

    let another_name = *name;

    // println!("Name: {}", name);
    println!("Another Name: {}", another_name);
}

trait Details {
    fn display(&self);
}

struct Student {
    name: String,
}

struct Employee {
    name: String,
}
struct Manager {
    name:String,
}

impl Details for Manager {
    fn display(&self) {
        println!("Manager: {}",&self.name);
    }
}

impl Details for Student {
    fn display(&self) {
        println!("Student: {}", self.name);
    }
}

impl Details for Employee {
    fn display(&self) {
        println!("Employee: {}", self.name);
    }
}

pub fn dispay_info() {
    let people: Vec<Box<dyn Details>> = vec![
    Box::new(Student { name: String::from("Rahul") }),
    Box::new(Employee { name: String::from("Amit") }),
    Box::new(Manager{ name: String::from("Solanki") }),
    ];

    for person in people {
      person.display();
    }
}

// Rc - Refrence Counting .(Shared Ownership)

pub fn rc_impl() {

    let company = Rc::new(String::from("Cachatto India Privat LTD"));

    let employee1 = Rc::clone(&company);
    let employee2 = Rc::clone(&company);

    let employee3 = Rc::downgrade(&company);
    let employee4 = Rc::downgrade(&company);

    // println!("Reference count: {}",Rc::weak_count(&company));
    
    // println!("Company name: {}",company);
    // println!("Employee1 Company name: {}",employee1);
    // println!("Employee2 Company name: {}",employee2);

    println!("Reference Count for the strong_count: {}",Rc::strong_count(&company));
    println!("Reference Count for the weak_count: {}",Rc::weak_count(&company));

    match employee3.upgrade() {
        Some(value)=>println!("Company: {}",value),
        None => println!("Company no longer exists"),
    };

}

pub fn rc_impl_update() {

    let mut name = Rc::new(String::from("RamDas"));

    // name.push_str("Bro");
    // this line gets fail because the R<T> is immutable and its work is only to share the ownership and we cannot do the manipulation inside the varibales;

}

// For Manipulation a new concept or smart pointer came into role which is RefCell<T> for interior mutability .
// RefCell Implementation
// Implement this yourself:
// 1. Create an Rc<RefCell<i32>> with an initial value of 100.
// 2. Create two additional owners using Rc::clone().
// 3. Use the first additional owner to increase the value by 50.
// 4. Use the second additional owner to multiply the value by 2.
// 5. Print the final value through the original variable.
// 6. Print the strong reference count.
// Expected final value: 300
pub fn refcell_impl() {
    let value = Rc::new(RefCell::new(100));

    let v1 = Rc::clone(&value);
    let v2 = Rc::clone(&value);

    
    *v1.borrow_mut() += 50;


    *v2.borrow_mut() *= 2 ;
    

    println!("Strong ref count: {}",Rc::strong_count(&value));

    println!("Value: {:?}",value);
    



}

fn deref_impl(value:&i32) {
    println!("Value: {}",value);
}

pub fn practise_deref() {
    let number = Box::new(100);

    let result = deref_impl(&number);

}



use std::ops::Deref;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(value: T) -> MyBox<T> {
        MyBox(value)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub fn deref_trait_impl() {
    let value = MyBox::new(String::from("Learning Rust"));

    println!("Value: {}", *value);
}



struct FileHandler {
    filename:String,
}

impl Drop for FileHandler {
    fn drop(&mut self) {
        println!("Removeing file {}",&self.filename);
    }
}

pub fn file_handler_impl() {
    let file_01 = FileHandler {
        filename:String::from("hello.txt"),
    };

    
    let file_02 = FileHandler {
        filename:String::from("hii.txt"),
    };

    println!("File are accesible");
}

struct Parent {
    child:RefCell<Option<Rc<Child>>>,
}

struct Child {
    parent:RefCell<Weak<Parent>>,
}

pub fn reference_cycle_check() {
    //my implementation has minor syntax issues.
    // let childobj = RefCell::new(Rc::new(String::from("Child")));

    // let childobj2 = Rc::downgrade(&childobj);
    // let parentdemo = Child{ parent:childobj2};
    
    // Now this is what ai has given me and it is right one .
    
    let parent = Rc::new(Parent {
        child: RefCell::new(None),
    });

    let child = Rc::new(Child {
        parent: RefCell::new(Weak::new()),
    });


    *parent.child.borrow_mut() = Some(Rc::clone(&child));

    *child.parent.borrow_mut() = Rc::downgrade(&parent);

    println!("Strong count: {}", Rc::strong_count(&parent));
    println!("Weak count: {}", Rc::weak_count(&parent));

    println!("Parent strong count: {}", Rc::strong_count(&parent));
    println!("Parent weak count: {}", Rc::weak_count(&parent));


    drop(parent);

    match child.parent.borrow().upgrade() {
    Some(_) => println!("Parent still exists"),
    None => println!("Parent no longer exists"),
    }
    
    
}
