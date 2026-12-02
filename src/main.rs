use rand::RngExt;
use std::io;
use std::cmp::Ordering;

fn main() {
    println!("Guess the number!");

    let secrect_number: u32 = rand::rng().random_range(1..=100);
    // print!("The secret number is: {}", secrect_number);

    loop {
        println!("Input your guess:");
        let mut guess: String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Faild to read line.");

        let guess: u32 = guess.trim().parse().expect("Please type valid numbers!");
        println!("You guessed: {}", guess);

        match guess.cmp(&secrect_number) {
            Ordering::Less => println!("Too small!!"),
            Ordering::Greater => println!("Too big!!"),
            Ordering::Equal => {
                println!("Your guessed correctly");
                break;
            }
        }

    }
}
