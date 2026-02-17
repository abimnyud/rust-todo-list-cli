use super::todo::Todo;

pub struct TodoList {
    todos: Vec<Todo>,
}

impl TodoList {
    pub fn new() -> Self {
        Self { todos: Vec::new() }
    }

    pub fn add(&mut self, description: String) {
        let todo = Todo::new(description);
        self.todos.push(todo);
    }

    pub fn remove(&mut self, index: usize) -> Option<String> {
        if index < self.todos.len() {
            let description = self.todos[index].description.clone();
            self.todos.remove(index);
            Some(description)
        } else {
            None
        }
    }

    pub fn complete(&mut self, index: usize) {
        if index < self.todos.len() {
            self.todos[index].mark_completed();
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, &Todo)> {
        self.todos.iter().enumerate()
    }

    pub fn is_empty(&self) -> bool {
        self.todos.is_empty()
    }

    pub fn len(&self) -> usize {
        self.todos.len()
    }
}

impl Default for TodoList {
    fn default() -> Self {
        Self::new()
    }
}
