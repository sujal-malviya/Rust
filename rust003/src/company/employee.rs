

pub fn get_name() -> String {
    String::from("Rahul")
}


pub fn get_salary(x:i32) -> i32 {
    x
}

pub fn get_info() {
    let result = get_name();
    let result1 = get_salary(60000);

    println!("Name: {}",result); 
    println!("Salary: {}",result1); 
}