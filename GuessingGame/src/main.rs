use std::io;
use rand::Rng;

fn main() {
    println!("Guessing Game! Pick a number between 1 and 100.");

    let mut chances = 10;
    let random_number: u32 = 0;// here later i will use random function .

    while chances > 0 {
        println!("Enter your guess ({chances} chances left):");

        // Create a fresh String on every loop iteration so old input doesn't append
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");

        // Parse the string into a number safely without crashing on typos
        let guess: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };

        if guess < random_number {
            println!("Number is too Low");
        } else if guess > random_number {
            println!("Number is High");
        } else {
            println!("Got the Number: {guess}");
            break; // Exit the loop immediately when the player wins
        }

        chances -= 1;
    }

    if chances == 0 {
        println!("Out of chances! The number was {random_number}.");
    }
}