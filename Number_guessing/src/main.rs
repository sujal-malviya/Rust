
use std::io;
use rand::Rng;

fn main() {
    println!("Guess a Number!");

    let random_number  = rand::thread_rng().gen_range(1..=100);

    let mut attempts = 10;

    while attempts > 0 {

        println!("Enter a Number:");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read input");

        let guess: u32 = guess
            .trim()
            .parse()
            .expect("Please enter a valid number");

        if guess < random_number {
            println!("Too Low!");
        }
        else if guess > random_number {
            println!("Too High!");
        }
        else {
            println!("Congratulations! You guessed the number!");
            break;
        }

        attempts -= 1;

        println!("Attempts remaining: {}", attempts);
    }
    println!("Random Number was {}",random_number);
    println!("The Game is Over!");
}
