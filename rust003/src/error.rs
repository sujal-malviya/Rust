pub fn panic_impl(){
    let a = 10;
    let b = 0;
    let div = divide(a,b);
    println!("Div: {:?}",div);
    let cal = calculate();
    println!("{:?}",cal);
}

fn divide(a:i32,b:i32) -> Result<i32,String> {
    if b==0 {
        Err(String::from("cannot divide by 0."))
    }
    else {
        Ok(a/b)
    }
}

// fn calculate() -> Result<i32, String> {
//     let result = divide(100, 0)?;
//     Ok(result)
// }

// fn calculate() -> Result<i32, String> {
//     let result: Result<i32, String> = Ok(50);
//     let value = result?;

//     println!("Value is: {}", value);

//     let result2: Result<i32, String> = Ok(100);
//     let value2 = result2?;

//     println!("Value 2 is: {}", value2);

//     Ok(value + value2)
// }


fn calculate() -> Result<i32, String> {
    let result = Err(String::from("Something went wrong"));
    let value = result?;

    println!("This line will execute");
    Ok(value)
}