pub fn add(a:i32,b:i32)->i32 {
    a+b
}

pub fn subtract(a:i32,b:i32)->i32 {
    a-b
}

pub fn multiply(a:i32,b:i32)->i32 {
    a*b
}

pub fn divide(a:i32,b:i32)->Option<i32> {
    if b == 0 {
        return None
    }
    Some(a/b)
}

pub fn check_age(age:u32) {
    if age < 18 || age > 70 {
        println!("Invalid Age");
    }
    
}


pub fn get_username(id:u32) -> Result<String,String> {
    if id == 1 {
        return Ok(String::from("Rahul"))
    }
    else if id == 2 {
       return Ok(String::from("Amit"))
    }
    Err(String::from("User not found"))
}

/// Adds two numbers.
///
/// # Examples
///
/// ```
/// let result = rust004::add(10, 20);
/// assert_eq!(result, 30);
/// ```
pub fn square(a: i32) -> i32 {
    a*a
}
