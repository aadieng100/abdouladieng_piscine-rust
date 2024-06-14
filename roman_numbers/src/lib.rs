use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
	Nulla,
	I,
	V,
	X,
	L,
	C,
	D,
	M,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanDigit {
    fn from(num: u32) -> Self {
        match num {
            0 => RomanDigit::Nulla,
            1 => RomanDigit::I,
            5 => RomanDigit::V,
            10 => RomanDigit::X,
            50 => RomanDigit::L,
            100 => RomanDigit::C,
            500 => RomanDigit::D,
            1000 => RomanDigit::M,
            _ => RomanDigit::Nulla,
        }
    }
}

impl From<u32> for RomanNumber {
    fn from(num: u32) -> Self {
        let mut num = num;
        let mut res = Vec::new();

        let values = [
            (1000, RomanDigit::M, RomanDigit::Nulla),
            (900, RomanDigit::C, RomanDigit::M),
            (500, RomanDigit::D, RomanDigit::Nulla),
            (400, RomanDigit::C, RomanDigit::D),
            (100, RomanDigit::C, RomanDigit::Nulla),
            (90, RomanDigit::X, RomanDigit::C),
            (50, RomanDigit::L, RomanDigit::Nulla),
            (40, RomanDigit::X, RomanDigit::L),
            (10, RomanDigit::X, RomanDigit::Nulla),
            (9, RomanDigit::I, RomanDigit::X),
            (5, RomanDigit::V, RomanDigit::Nulla),
            (4, RomanDigit::I, RomanDigit::V),
            (1, RomanDigit::I, RomanDigit::Nulla),
        ];

        for (value, digit1, digit2) in values {
            while num >= value {
                res.push(digit1);
                if digit2 != RomanDigit::Nulla {
                    res.push(digit2)
                }
                num-=value;
            }
        }

        if res.is_empty(){
            res.push(RomanDigit::Nulla);
        }

        RomanNumber(res)

    }
}