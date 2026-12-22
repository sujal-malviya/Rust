use rust004::{add,subtract,divide,multiply,check_age,get_username};

// #[test]
// fn test_add() {
//     assert_eq!(add(5,4),9);
//     assert_eq!(add(10,20),30);
// }

// #[test]
// fn test_subtract() {
//     assert_eq!(subtract(5,4),1);
//     assert_eq!(subtract(10,20),-10);
// }


// #[test]
// fn test_multiply() {
//     assert_eq!(multiply(5,4),20);
//     assert_eq!(multiply(10,20),200);
// }

// #[test]
// fn test_div() {
//     assert_eq!(divide(5,4),Some(1));
//     assert_eq!(divide(10,20),Some(0));
// }

// #[test]
// #[should_panic(expected = "Invalid Age")]
// fn test_age() {
//     check_age(19);
//     check_age(15);
// }

// #[test]
// fn test_user() -> Result<(),String> {
    

//     assert_eq!(get_username(1)?,"Rahul");
//     assert_eq!(get_username(2)?,"Amit");
//     assert_eq!(get_username(3),Err(String::from("User not found")));

//     Ok(())
// }