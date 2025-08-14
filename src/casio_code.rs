use std::io;
pub fn casio_code() {
    println!("Welcome To Casio Code");

    println!("Num 1? ");
    let mut num_one = String::new();
    io::stdin()
        .read_line(&mut num_one)
        .expect("Failed to read line");

    let num_one: u32 = num_one.trim().parse().expect("Please type a number");

    println!("Num 2? ");
    let mut num_two = String::new();
    io::stdin()
        .read_line(&mut num_two)
        .expect("Failed to read line");

    let num_two: u32 = num_two.trim().parse().expect("Please type a number");

    println!("Math Operator? ");
    let mut math_command = String::new();
    io::stdin()
        .read_line(&mut math_command)
        .expect("Failed to read line");

    match math_command.trim() {
        "+" => {
            let addition = num_one + num_two;
            println!("Addition: {}", addition);
        }
        "-" => {
            let subtraction = num_one - num_two;
            println!("Subtraction: {}", subtraction);
        }
        "*" => {
            let multiplication = num_one * num_two;
            println!("Multiplication: {}", multiplication);
        }
        "/" => {
            let division = num_one / num_two;
            println!("Division: {}", division);
        }
        _ => println!("No operation. Aborting....."),
    }
}
