use std::io;
use std::cmp::Ordering;
use rand::prelude::*;

pub fn run() {

    println!("Guessing Number Game");

    let random_number =  rand::rng().random_range(1..=100);

    let mut attempts = 10;

    while  attempts>0 {
        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("Enter a Valid number");

        let guess:u32 = match guess.trim().parse() {
            Ok(num)=>num,
            Err(_)=>continue,
        };

        match guess.cmp(&random_number){
            Ordering::Less => println!("TOO LOW"),
            Ordering::Greater => print!("TOO HIGH"),
            Ordering::Equal => {print!("You WIN");
            break;
            }
        }

        attempts -= 1;
    }


}