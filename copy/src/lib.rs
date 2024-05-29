pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    (c, (c as f64).exp(), (c.abs() as f64).ln())
}

pub fn str_function(a: String) -> (String, String) {
    let tab_str: Vec<String> = a.split_whitespace()

        .map(|v|{
            let to_number = v.parse::<i32>().unwrap_or_default();
            let to_exp = (to_number as f64).exp();
            to_exp.to_string()
        })
        .collect();

        let exp_string = tab_str.join(" ");

    (a, exp_string)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut tab_ln: Vec<f64> = Vec::new();

    for number in b.iter() {
        tab_ln.push((number.abs() as f64).ln());
    }

    (b, tab_ln)
}