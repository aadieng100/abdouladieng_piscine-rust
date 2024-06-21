#[derive(Debug, Clone)]
pub struct Queue {
    pub node: Link,
}

pub type Link = Option<Box<Person>>;

#[derive(Debug, Clone)]
pub struct Person {
    pub discount: i32,
    pub name: String,
    pub next: Link,
}

impl Queue {
    pub fn new() -> Queue {
        Self { node: None }
    }
    pub fn add(&mut self, name: String, discount: i32) {
        let new_queue = Box::new(Person {
            discount,
            name,
            next: if let Some(elem) = self.node.take() {
                Some(elem)
            } else {
                None
            },
        });
        self.node = Some(new_queue)
    }
    pub fn invert_queue(&mut self) {
        let mut new_queue = Queue::new();
        let mut next = self.node.clone();

        while let Some(elem) = &next {
            new_queue.add(elem.name.clone(), elem.discount.clone());
            next = elem.next.clone();
        }

        self.node = new_queue.node
    }
    pub fn rm(&mut self) -> Option<(String, i32)> {
        self.invert_queue();

        if let Some(elem) = self.node.take() {
            self.node = elem.next.clone();
            self.invert_queue();
            return Some((elem.name.clone(), elem.discount.clone()));
        }
        None
        // match self.node.take() {
        //     Some(elem) =>  {
        //         self.node = elem.next.clone();
        //         self.invert_queue();
        //         Some((elem.name, elem.discount))
        //     }
        //     _=> None
        // }
    }
    pub fn search(&self, name: &str) -> Option<(String, i32)> {
        let mut next = self.node.clone();

        while let Some(elem) = &next {
            if elem.name == name {
                return Some((elem.name.clone(), elem.discount.clone()));
            }
            next = elem.next.clone()
        }
        None
    }
}
