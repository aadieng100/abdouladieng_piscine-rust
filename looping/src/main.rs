use std::io;

fn main() {
    let riddle = "I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
    let answer = "The letter e";
    let mut number = 0;
    
    loop {
        let mut input = String::new();
        println!("{}", riddle);
        number += 1;
        // input.clear();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                if input.trim()==(answer){
                    break;
                }
            }
            Err(error) => {
                println!("Error with input : {}", error);
                break;
            }
        }
    }
    println!("Number of trials: {}", number);

}
