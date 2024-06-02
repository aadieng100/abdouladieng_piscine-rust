
fn main() {
    let args: Vec<String> = std::env::args().collect();

    rpn(&args[1]);
}

fn rpn(s: &String) {
    let tab_str: Vec<&str> = s.split_ascii_whitespace().collect();
    let mut tab_num: Vec<i32> = Vec::new();
    for word in tab_str {
        if is_num(word) {
            tab_num.push(word.parse::<i32>().unwrap());
            continue;
        }
        if tab_num.len() < 2 {
            print_error();
        }
        let b = tab_num.pop().unwrap();
        let a = tab_num.pop().unwrap();
        let res =  match word {
            "+" => a + b,
            "-" => a - b,
            "*" => a * b,
            "/" =>{ if b == 0 {print_error();} a / b},
            "%" => a % b,
            _ => {
                print_error();
                return;
            }
        };
        tab_num.push(res);
    }
    if tab_num.len() != 1 {
        print_error();
    }
    println!("{}", tab_num[0]);
}

fn is_num(ch: &str) -> bool {
    ch.parse::<i32>().is_ok()
}

fn print_error() {
    println!("Error");
    std::process::exit(0);
}