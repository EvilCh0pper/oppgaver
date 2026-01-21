use std::io;

fn main() {
    

    loop {
        let mut user_input = String::new();
        
        println!("Choose\n1) Quit\n2) Games\n3) Say moo");

        io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read line");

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
    let mut user_input = String::new();

    loop {
        println!("1) Guessing game\n2) Return");

        io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read line");

        let user_input: u32 = match user_input.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        
        if user_input == 1{
            guessing_game();
        }

        if user_input == 2{
            return;
        }
    }
}

fn guessing_game() {
    println!("to be made :)");
}
