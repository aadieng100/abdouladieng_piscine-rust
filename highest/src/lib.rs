#[derive(Debug)]
pub struct Numbers<'a> {
    numbers: &'a [u32],
}

impl<'a> Numbers<'a> {
    pub fn new(numbers: &'a [u32]) -> Self {
        Numbers{numbers}
    }

    pub fn list(&self) -> &[u32] {
        &self.numbers[..]
    }

    pub fn latest(&self) -> Option<u32> {
        self.numbers.iter().last().copied()
    }

    pub fn highest(&self) -> Option<u32> {
        self.numbers.iter().max().copied()
    }

    pub fn highest_three(&self) -> Vec<u32> {
        let mut sorted_vec = self.numbers.to_owned();
        sorted_vec.sort_unstable();
        sorted_vec.reverse();
        sorted_vec.into_iter().take(3).collect()
    }
}