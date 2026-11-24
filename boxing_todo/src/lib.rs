pub mod err;

pub use err::{ParseErr, ReadErr};

use std::error::Error;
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
        let content = fs::read_to_string(path)
            .map_err(|e| ReadErr {
                child_err: Box::new(e),
            })?;

        let data = json::parse(&content)
            .map_err(|e| ParseErr::Malformed(Box::new(e)))?;

        let invalid = || ParseErr::Malformed("Invalid todo structure".into());

        let title = data["title"]
            .as_str()
            .ok_or_else(invalid)?
            .to_string();

        if !data["tasks"].is_array() {
            return Err(Box::new(invalid()));
        }

        let mut tasks = Vec::new();

        for task in data["tasks"].members() {
            let id = task["id"]
                .as_u32()
                .ok_or_else(invalid)?;

            let description = task["description"]
                .as_str()
                .ok_or_else(invalid)?
                .to_string();

            let level = task["level"]
                .as_u32()
                .ok_or_else(invalid)?;

            tasks.push(Task {
                id,
                description,
                level,
            });
        }

        if tasks.is_empty() {
            return Err(Box::new(ParseErr::Empty));
        }

        Ok(TodoList { title, tasks })
    }
}