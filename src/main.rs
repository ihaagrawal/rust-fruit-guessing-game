use rand::RngExt;
use std::io;

fn main() {
    let arr:[&str;5] = ["banana", "apple", "mango", "strawberry", "grapes"];
    let random_index = generate_random_index(&arr);
    let correct:&str = arr[random_index];
    println!("{}", correct);

    println!("Guess the fruit: ");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    if input.trim() == correct {
        println!("Correct.");
    }else{
        println!("Wrong");
        println!("Correct answer is: {}", correct);
    }
}

fn generate_random_index(arr:&[&str;5])->usize{
    let n = arr.len();
    let mut rng = rand::rng();

    let num = rng.random_range(0..n);
    return num;
}

