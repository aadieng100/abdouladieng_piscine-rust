#[derive(Debug, PartialEq, Eq)]
pub struct Outfit {
    pub jacket: Jacket,
    pub hat: Hat,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Jacket {
    Black,
    White,
    Flowers,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Hat {
    Snapback,
    Baseball,
    Fedora,
}

pub fn choose_outfit(formality_level: Option<u32>, invitation_message: Result<&str, &str>) -> Outfit {
    let jacket = match formality_level {
        None => Jacket::Flowers,
        Some(level) => {
            if level > 0 {
                Jacket::White
            }else{
                Jacket::Black
            }
        } 
    };

    let hat = match invitation_message {
        Ok(_) => Hat::Fedora,
        Err(_) => match formality_level {
            None => Hat::Baseball,
            Some(_) => Hat::Snapback,
        }
    };

    Outfit { jacket, hat }
}