#[derive(Copy, Clone)]
pub struct Collatz {
    pub v: u64,
}

impl Iterator for Collatz {
    type Item = Self; 

    fn next(&mut self) -> Option<Self::Item> {
        if self.v <= 1 {
            None
        } else {
            let current = self.clone();
            self.v = if self.v % 2 == 0 { self.v / 2 } else {3 * self.v + 1};
            Some(current)
        }
    }
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Collatz { v: n }
    }
}

pub fn collatz(n: u64) -> usize {
    Collatz::new(n).count()
    // let mut new = Collatz::new(n);
    // let mut tour = 0;
    // while new.next().is_some() {
    //     tour += 1
    // }
    // tour
}
