#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
pub enum Antigen {
	A,
	AB,
	B,
	O,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum RhFactor {
	Positive,
	Negative,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BloodType {
	pub antigen: Antigen,
	pub rh_factor: RhFactor,
}

use std::str::FromStr;

impl FromStr for Antigen {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "A" => Ok(Antigen::A),
            "B" => Ok(Antigen::B),
            "AB" => Ok(Antigen::AB),
            "O" => Ok(Antigen::O),
            _=> Err(())
        }
    }
}

impl FromStr for RhFactor {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "+" => Ok(RhFactor::Positive),
            "-" => Ok(RhFactor::Negative),
            _=> Err(())
        }
    }
}

impl FromStr for BloodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let len = s.len();
        if len < 2 || len > 3 {
            return Err(());
        }

        let antigen_str = &s[..len-1];
        let rhfactor_str = &s[len-1..];

        let antigen = antigen_str.parse::<Antigen>()?;
        let rh_factor = rhfactor_str.parse::<RhFactor>()?;

        Ok(BloodType{antigen, rh_factor})
    }
}

// use std::fmt::{self, Debug, Formatter};

// impl Debug for BloodType {
//     fn fmt(&self, f: &mut Formatter) -> fmt::Result {
//         let antigen = match &self.antigen {
//             Antigen::A => "A",
//             Antigen::B => "B",
//             Antigen::AB => "AB",
//             Antigen::O => "O",
//         };

//         let rh_factor = match &self.rh_factor {
//             RhFactor::Positive => "+",
//             RhFactor::Negative => "-",
//         };

//         write!(f, "{}{}", antigen, rh_factor)
//     }
// }

impl BloodType {
	pub fn can_receive_from(&self, other: &Self) -> bool {
        let is_good_antigen = match (&self.antigen, &other.antigen) {
            (Antigen::O, Antigen::O) => true,
            (Antigen::A, Antigen::O) | (Antigen::A, Antigen::A) => true,
            (Antigen::B, Antigen::O) | (Antigen::B, Antigen::B) => true,
            (Antigen::AB, _) => true,
            _=> false,
        };
        let is_good_rhfactor = match (&self.rh_factor, &other.rh_factor) {
            (RhFactor::Positive, RhFactor::Positive) => true,
            (RhFactor::Positive, RhFactor::Negative) => true,
            (RhFactor::Negative, RhFactor::Negative) => true,
            _=> false,
        };
        is_good_antigen && is_good_rhfactor
	}

	pub fn donors(&self) -> Vec<Self> {
        let all_blood_types = vec!["A+", "B+", "AB+", "O+", "A-", "B-", "AB-", "O-"];
        all_blood_types.into_iter()
        .filter_map(|bt| bt.parse::<BloodType>().ok())
        .filter(|bt| self.can_receive_from(bt))
        .collect()
	}

	pub fn recipients(&self) -> Vec<BloodType> {
        let all_blood_types = vec!["A+", "B+", "AB+", "O+", "A-", "B-", "AB-", "O-"];
        all_blood_types.into_iter()
        .filter_map(|bt| bt.parse::<BloodType>().ok())
        .filter(|bt| bt.can_receive_from(self))
        .collect()
    }
}
