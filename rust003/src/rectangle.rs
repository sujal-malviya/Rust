// Your exercise
// Create a Rectangle struct with width and height.

// Implement these two methods:
// 1. area(&self) -> u32 — returns width × height.
// 2. perimeter(&self) -> u32 — returns 2 × (width + height).
// In main():
// - Create a rectangle with width 10 and height 5.
// - Print its area.
// - Print its perimeter.
// Write the code yourself and share it. I'll review it before we move to the next concept.
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }

    fn is_square(&self) -> bool {
        self.width == self.height
    }
}

pub fn rectangle_info() {
    let rectangle = Rectangle {
        width: 10,
        height: 5,
    };
    let rectangle1 = Rectangle {
        width: 10,
        height: 10,
    };

    let area_of_rectangle = rectangle.area();
    let perimeter_of_rectangle = rectangle.perimeter();

    println!("Area of Rectangle: {}", area_of_rectangle);
    println!("perimeter of Rectangle: {}", perimeter_of_rectangle);
    println!("{:?}", rectangle);
    println!("{:#?}", rectangle);

    let result = rectangle.is_square();
    let result1 = rectangle1.is_square();

    println!("Is Rectangle 1 Square :{}", result);
    println!("Is Rectangle 2 Square :{}", result1);
}

// Your exercise
// Create a Rectangle struct and implement this method:
// fn is_square(&self) -> bool

// The method should return true if the width and height are equal; otherwise, return false.

// Create two rectangles:
// - Rectangle 1: width = 10, height = 10
// - Rectangle 2: width = 10, height = 5
// Print whether each rectangle is a square.
