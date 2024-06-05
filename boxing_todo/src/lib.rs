mod err;
use err::{ ParseErr, ReadErr };

pub use json::{parse, stringify};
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

        let parsed = parse(&content).map_err(|e| Box::new(ParseErr::Malformed(Box::new(e) as Box<dyn Error>)))?;

        let todo_list = TodoList::from_json(parsed)?;

        Ok(todo_list)
    }


    fn from_json(parsed: json::JsonValue) -> Result<TodoList, Box<dyn Error>> {
        let title = parsed["title"].as_str().ok_or_else(|| Box::new(ParseErr::Malformed(Box::new(std::fmt::Error))))?.to_string();
        let tasks_json = parsed["tasks"].members().collect::<Vec<_>>();

        let mut tasks = Vec::new();
        for task_json in tasks_json {
            let id = task_json["id"].as_u32().ok_or_else(|| Box::new(ParseErr::Malformed(Box::new(std::fmt::Error))))?;
            let description = task_json["description"].as_str().ok_or_else(|| Box::new(ParseErr::Malformed(Box::new(std::fmt::Error))))?.to_string();
            let level = task_json["level"].as_u32().ok_or_else(|| Box::new(ParseErr::Malformed(Box::new(std::fmt::Error))))?;
            tasks.push(Task { id, description, level });
        }

        Ok(TodoList { title, tasks })
    }

}