pub fn multiply(a:i32 , b:i32)->i32 {
    a*b
}

pub fn is_even(a:i32)-> bool {
    if a%2==0 {
        return true
    }
    false
}

pub fn divide(a:i32,b:i32)->Option<i32> {
    if b==0 {
        return None
    }
    Some(a/b)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    pub fn multiply_tests() {
        assert_eq!(multiply(5,4),20);
        assert_eq!(multiply(10,0),0);
    }
    #[test]
    pub fn test_even() {
        assert!(is_even(10));
        assert!(!is_even(7));
        assert!(is_even(0));
    }

    #[test]
    fn test_divide() {
        assert_eq!(divide(10,2),Some(5));
        assert_eq!(divide(10,3),Some(3));
        assert_eq!(divide(10,0),None);

    }
}

