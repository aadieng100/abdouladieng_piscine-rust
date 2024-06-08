#[derive(Debug)]
pub struct ChessPosition {
    pub rank: i32,
    pub file: i32,
}

#[derive(Debug)]
pub struct Queen {
    pub position: ChessPosition,
}

impl ChessPosition {
    pub fn new(rank: i32, file: i32) -> Option<Self> {
        if rank >= 0 && rank < 8 && file >= 0 && file < 8 {
            Some(ChessPosition{rank, file})
        }else{
            None
        }
    }
}

impl Queen {
    pub fn new(position: ChessPosition) -> Self {
        Queen{position}
    }

    pub fn can_attack(&self, other: &Queen) -> bool {
        let self_pos = &self.position;
        let other_pos = &other.position;

        if self_pos.rank == other_pos.rank {
            return true;
        }

        if self_pos.file == other_pos.file {
            return true;
        }

        if (self_pos.rank - other_pos.rank).abs() == (self_pos.file - other_pos.file).abs() {
            return true;
        }
        false
    }
}