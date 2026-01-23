use std::io; 
use rand::seq::SliceRandom;
use rand::thread_rng;

fn main() {
    
    loop {
        let mut user_input = String::new();
        
        println!("Choose\n1) Quit\n2) Games\n3) Say moo");

        io::stdin().read_line(&mut user_input).expect("Failed to read line");

        let user_input: u32 = match user_input.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        if user_input == 1{
            return;
        }

        if user_input == 2{
            game_menu();
        }

        if user_input == 3{
            println!("moo moo");
        }
    }
}

fn game_menu() {

    loop {
        let mut choice = String::new();
        
        
        println!("1) Guessing game\n2) Return");

        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read line");

        let choice: u32 = match choice.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        
        if choice == 1{
            guessing_game();
        }

        if choice == 2{
            return;
        }
    }
}

fn guessing_game() {

    let shame= vec!["Read again", "Do you even know the meaning of life?",
    "Do you even guess?",];

    let mut rng = thread_rng();

    loop{
        println!("Pick a number from 1-100.");
                
        let mut user_guess = String::new();

        let the_right_answer = 42;
        
        io::stdin().read_line(&mut user_guess).expect("Failed to read line");

        let user_guess: u32 = match user_guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        if user_guess > 100 || user_guess != the_right_answer {
            if let Some(random_shame) = shame.choose(&mut rng) {
                println!("{}", random_shame);
            }
        } else if user_guess == the_right_answer  {
            println!("Correct guess!")
        }

        println!("Try again? (y || else)");

        let mut replay_choice = String::new();

        io::stdin().read_line(&mut replay_choice).expect("Failed to read line");

        if replay_choice.trim() == "y" {
            continue;
        } else {
            return;
        }

    }
}
