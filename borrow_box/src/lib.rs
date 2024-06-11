#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GameSession {
    pub id: u32,
    pub p1: (String, u16),
    pub p2: (String, u16),
    pub nb_games: u16,
}

impl GameSession {
    pub fn new(id: u32, p1_name: String, p2_name: String, nb_games: u16) -> Box<GameSession> {
        Box::new(GameSession {
            id,
            p1: (p1_name, 0),
            p2: (p2_name, 0),
            nb_games,
        })
    }
    pub fn read_winner(&self) -> (String, u16) {
        if self.p1.1 == self.p2.1 {
            ("Same score! tied".to_string(), self.p1.1)
        } else if self.p1.1 > self.p2.1 {
            (self.p1.0.clone(), self.p1.1)
        } else {
            (self.p2.0.clone(), self.p2.1)
        }
    }
    pub fn update_score(&mut self, user_name: String) {
        let total_games_played = self.p1.1 + self.p2.1;
        if total_games_played >= self.nb_games || self.p1.1 >= 3 || self.p2.1 >= 3 {
            return; // Do nothing if the game is already finished
        }

        if self.p1.0 == user_name {
            self.p1.1 += 1;
        } else if self.p2.0 == user_name {
            self.p2.1 += 1;
        }

    }
    pub fn delete(self: Box<Self>) -> String {
        format!("game deleted: id -> {}", self.id)
    }
}
