// Your first exercise
// Create an enum called Direction with four variants:
// - North
// - South
// - East
// - West
// Then create four variables, one for each direction.

enum Direction {
    North,
    South,
    East,
    West,
}

pub fn display_directions() {
    // let direction = display_direction(Direction::North);
    // println!("Direction: {}",direction);

    // let direction1 = direction_check(Direction::East);
    // println!("Direction: {}",direction1);

    // let direction = choose_direction(Direction::East);
    // println!("MY DIRECTION : {}",direction);

    enumcheck();
}

// fn display_direction(direction:Direction) {
//     match direction {
//         Direction::North => println!("Moving North"),
//         Direction::South => println!("Moving South"),
//         Direction::East => println!("Moving East"),
//         Direction::West => println!("Moving West"),
//     }
// }

fn display_direction(direction: Direction) -> String {
    match direction {
        Direction::North => "North".to_string(),
        Direction::South => "South".to_string(),
        Direction::East => "East".to_string(),
        Direction::West => "West".to_string(),
    }
}

// Your exercise
// Create a function:
// fn check_direction(direction: Direction)

// Use match with combined patterns to print:
// - North or South → "Moving vertically"
// - East or West → "Moving horizontally"
// Call the function with two different directions.

fn direction_check(direction: Direction) -> String {
    match direction {
        Direction::North | Direction::South => String::from("vertically"),
        Direction::East | Direction::West => String::from("horizontally"),
    }
}

// Your exercise
// Using the Direction enum, write a function that:
// - Prints "Going North" for North.
// - Prints "Going South" for South.
// - Uses _ to print "Going East or West" for the remaining directions.

fn choose_direction(direction: Direction) -> String {
    match direction {
        Direction::North => String::from("North"),
        Direction::South => String::from("South"),
        _ => String::from("Direction can be East or West"),
    }
}

// Your exercise
// Create an enum called Message with these variants:
// 1. Quit — no data.
// 2. Move — contains two i32 values (x and y).
// 3. Write — contains a String.
// 4. ChangeColor — contains three u8 values (red, green, blue).
// Then create one variable for each variant.

enum Message {
    Quit,
    Move(u32, u32),
    Write(String),
    ChangeColor(u8, u8, u8),
}

fn enumcheck() {
    // let message = Message::Quit;
    // let message1 = Message::Move(10,20);
    // let message2 = Message::Write(String::from("Hello I am Sam."));
    // let message3 = Message::ChangeColor(255, 0, 0);

    // enumcheckmatch(message);
    // enumcheckmatch(message1);
    // enumcheckmatch(message2);
    // enumcheckmatch(message3);

    let message = Message::Quit;
    let message1 = Message::Move(10, 20);
    let message2 = Message::Write(String::from("Hello"));
    let message3 = Message::ChangeColor(10, 20, 30);

    message.display();
    message1.display();
    message2.display();
    message3.display();
}

fn enumcheckmatch(message: Message) {
    match message {
        Message::Quit => {
            println!("Quit Message");
        }
        Message::Move(x, y) => {
            println!("Move Message{} {}", x, y);
        }
        Message::ChangeColor(r, g, b) => {
            println!("{} {} {}", r, g, b);
        }
        Message::Write(text) => {
            println!("{}", text);
        }
    }
}

// Your exercise
// Using your existing Message enum:
// 1. Create an impl Message block.
// 2. Add a method called display(&self).
// 3. Print "Quit message" when the variant is Quit.
// 4. Print "Move message" when the variant is Move.
// 5. Handle the remaining variants as well.

impl Message {
    fn display(&self) {
        match self {
            Message::Quit => println!("Quit Message"),
            Message::Move(x, y) => println!("Move Message"),
            Message::Write(text) => println!("Write Message"),
            Message::ChangeColor(x, y, z) => println!("Change the Color"),
            _ => println!("Provide a Valid variant"),
        }
    }
}
