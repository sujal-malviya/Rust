// Practice Exercise 4
// Create two tuple structs:
// struct Color(u8, u8, u8);
// struct Coordinates(f64, f64);

// Your tasks:
// 1. Create a Color instance with RGB values (255, 0, 0).
// 2. Create a Coordinates instance with values (10.5, 20.5).
// 3. Print all five values using tuple indexing.

struct Color(u8, u8, u8);
struct Coordinates(f64, f64);

fn print_tuple_value(color: &Color, coordinate: &Coordinates) {
    println!("color 1: {}", color.0);
    println!("color 2: {}", color.1);
    println!("color 3: {}", color.2);
    println!("coordinate 1st: {}", coordinate.0);
    println!("coordinate 2nd: {}", coordinate.1);
}
pub fn tuple_structs() {
    let color = Color(255, 0, 0);
    let coordinate = Coordinates(10.5, 20.5);

    print_tuple_value(&color, &coordinate);
}
