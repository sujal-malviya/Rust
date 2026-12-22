// mod b;
// mod d;

// fn main() {
//     println!("Hello, world!");
//     println!("{}", b::name());
//     d::name2();
// }

// mod e;
// mod f;


// #[derive(Debug)]
// struct Response {
//     status_code: u16,
//     message: String,
// }

// #[derive(Debug)]
// enum RespError {
//     NoInternet,
//     InvalidUrl,
//     ServerDown,
// }

use rust002::rust002;

// fn main() {
    // match api_call() {
    //     Ok(val) => {
    //         println!("{:?}", val)
    //     }
    //     Err(e) => {
    //         println!("I will handle this error later {:?}", e);
    //     }
    // }
    // rust002();

    // println!("{:?}",get_user());

    // let user = get_user();

    // match user.dept {
    //     Dept::CS => todo!(),
    //     Dept::EC => todo!(),
    //     Dept::Mech => todo!(),
    //     Dept::Civil => todo!(),
    // }

    // let s = true;

    // match s{
    //     true => todo!(),
    //     false => todo!(),
    // }
    // e::run();
    // f::var();

// }

// fn api_call() -> Result<Response, RespError> {
//     //http call
//     // response parse
//     // Ok(Response {
//     //     status_code: 200,
//     //     message: "OK".to_string(),
//     // })
//     Err(RespError::NoInternet)
// }

// #[derive(Debug)]
// enum Dept{
//     CS,
//     EC,
//     Mech,
//     Civil
// }
// #[derive(Debug)]
// struct User{
//     name:String,
//     age:u16,
//     dept:Dept
// }

// fn get_user() -> User{
//     User { name: "Sujal".to_string(), age: 25, dept: Dept::CS }
// }
fn main() {
    let s = String::from("hello");  // s comes into scope

    takes_ownership(s.clone());             // s's value moves into the function...
            
    println!("{s}");                        // ... and so is no longer valid here

    let x = 5;                      // x comes into scope

    makes_copy(x);                  // Because i32 implements the Copy trait,
                                    // x does NOT move into the function,
                                    // so it's okay to use x afterward.

} // Here, x goes out of scope, then s. However, because s's value was moved,
  // nothing special happens.

fn takes_ownership(some_string: String) { // some_string comes into scope
    println!("{some_string}");
} // Here, some_string goes out of scope and `drop` is called. The backing
  // memory is freed.

fn makes_copy(some_integer: i32) { // some_integer comes into scope
    println!("{some_integer}");
} // Here, some_integer goes out of scope. Nothing special happens.