#[derive(Debug, Clone)]
pub struct Person<'xander>{
	pub name: &'xander str,
	pub age: u8,
}

impl<'xander> Person <'xander> {
	pub fn new(name: &'xander str) -> Person {
        Self { name, age: 0 }
	}
}