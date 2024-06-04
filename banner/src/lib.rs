use core::f32;
use std::{collections::HashMap, num::ParseFloatError};

pub struct Flag {
   pub short_hand: String,
   pub long_hand: String,
   pub desc: String
}

impl Flag {
    pub fn opt_flag(l_h: &str, d: &str) -> Flag {
        Flag{
            short_hand: format!("-{}", &l_h[0..1]), 
            long_hand: format!("--{}", l_h), 
            desc: d.to_string(),
        }
    }
}

pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

pub struct FlagsHandler {
    pub flags: HashMap<(String, String), Callback>,
}

impl FlagsHandler {
    pub fn add_flag(&mut self, flag: (String, String), func: Callback) {
        self.flags.insert(flag, func);
    }
    pub fn exec_func(&mut self, flag: (String, String), argv: &[&str]) -> String {
        if let Some(func) = self.flags.get(&flag) {
            if argv.len() == 2 {
                match func(argv[0], argv[1]) {
                    Ok(result) => result,
                    Err(e) => format!("{}", e),
                }
            } else {
                "Error: Invalid number of arguments".to_string()
            }
        } else {
            "Error: Flag not found".to_string()
        }
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    // let num1 = a.parse::<f32>()?;
    // let num2 = a.parse::<f32>()?;

    // let res = num1 / num2;

    // Ok(res.to_string())
    let a: f32 = a.parse()?;
    let b: f32 = b.parse()?;
    Ok((a / b).to_string())
}
pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    // let num1 = a.parse::<f32>()?;
    // let num2 = a.parse::<f32>()?;

    // let res = num1 % num2;

    // Ok(res.to_string())
    let a: f32 = a.parse()?;
    let b: f32 = b.parse()?;
    Ok((a % b).to_string())
}