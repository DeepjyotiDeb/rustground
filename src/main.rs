use rand::RngExt;
use std::{cmp::Ordering, io};

fn main() {
    'o1: loop {
        println!("Guess a number between 1 to 10 and i will try to guess it!");

        let mut rng = rand::rng();
        let random_number: i32 = rng.random_range(0..=10);

        println!("Please input your guess");

        let mut system_guess = String::new();

        io::stdin()
            .read_line(&mut system_guess)
            .expect("Failed to read line");

        let num: i32 = system_guess
            .trim()
            .parse()
            .expect("we are playing a game of numbers");

        if num != random_number {
            println!("I guessed wrong! - i guessed {random_number} and yours was {system_guess}");
        } else {
            println!("I guessed right! - i guessed {random_number} and yours was {system_guess}");
        }

        println!("Now my turn, guess what i am thinking (hint: 1 to 10) you get 3 guesses?");

        let system_number = rng.random_range(1..=10);
        let mut try_count = 0;
        'o2: loop {
            let mut user_guess_string = String::new();
            io::stdin()
                .read_line(&mut user_guess_string)
                .expect("failed to read line");

            let user_guess: i32 = match user_guess_string.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("I can only guess nums");
                    continue;
                }
            };
            try_count += 1;
            match user_guess.cmp(&system_number) {
                Ordering::Less => println!("Too small, {try_count} try"),
                Ordering::Greater => println!("Too big, {try_count} try"),
                Ordering::Equal => {
                    println!("Correct, this means farewell!");
                    break 'o1;
                }
            }
            if try_count > 2 {
                break 'o2;
            }
        }
        println!("Wanna play again?");
        let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .expect("Press anything and we will keep going!");

        if choice.trim().eq_ignore_ascii_case("yes") {
            continue;
        } else {
            break;
        }
    }
}
