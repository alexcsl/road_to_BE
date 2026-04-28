use std::io; // Standard Input Output Library

use rand::Rng; // Random number generator

use std::cmp::Ordering; // enumz

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    // println!("The secret number: {secret_number}");

    loop {
        println!("Input your number:");
        let mut guess = String::new();
        let apples = 5; // immutable
        let mut bananas = 5; // mutable

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line!");

        let guess: u32 = guess.trim().parse(){
            Ok(num) => num,
            Err(_) => continue,
        }; // guess can show up at two different places because of Rust's "Shadowing" feature. .trim to remove front and back whitespaces making sure to remove \n, .parse converts string to another type 

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number){ // Variable "guess" gets compared with "secret_number"
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!!"),
            Ordering::Equal => {
                println!("You Win!!!")
                break;
            },
        }
    }
}
