fn main() {
   let sum =  math_utils::add(10,20);
   println!("SUM = {}",sum);

   let diff = math_utils::subtract(10,20);
   println!("DIFF = {}",diff);

   let product = math_utils::multiply(10,20);
   println!("PRODUCT = {}",product);

   let quotient = math_utils::divide(10,0);
   println!("QUOTIENT = {:?}",quotient);

    let random_number:i32 = rand::random();
    println!("Random number: {}",random_number);
}
