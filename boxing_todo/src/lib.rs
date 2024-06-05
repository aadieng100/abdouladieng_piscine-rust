mod err;
use err::{ ParseErr, ReadErr };

// pub use json::{parse, stringify};
// use serde::{Deserialize, Serialize};
use serde_json;
pub use std::error::Error;
use std::fs;

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        let content = fs::read_to_string(path).map_err(|e| Box::new(ReadErr {child_err: Box::new(e)}) as Box<dyn Error>)?;

        if content.trim().is_empty() {
            return Err(Box::new(ParseErr::Empty));
        }

        let todo_list = serde_json::from_str::<TodoList>(&content)
            .map_err(|e| Box::new(ParseErr::Malformed(Box::new(e))))?;

        Ok(todo_list)
    }

}