/// Adds two numbers and returns their sum.
///
/// # Examples
///
/// ```
/// let result = math_utils::add(10, 20);
/// assert_eq!(result, 30);
/// ```
 pub fn add(left: i32, right: i32) -> i32 {
     left + right
 }

 

/// Subtracts the second number from the first.
///
/// # Examples
///
/// ```
/// let result = math_utils::subtract(20, 10);
/// assert_eq!(result, 10);
/// ```
pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}
pub fn multiply(left: i32, right: i32) -> i32 {
    left * right
}


pub fn divide(left: i32, right: i32) -> Option<i32> {
    if right == 0 {
        return None
    }
    Some(left/right)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
