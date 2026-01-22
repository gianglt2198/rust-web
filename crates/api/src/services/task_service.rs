use uuid::Uuid;
use chrono::Utc;
use std::{
    collections::HashMap, sync::Mutex
};
use once_cell::sync::Lazy;

use crate::{
    error::ApiError,
    models::task::{CreateTaskRequest, Task, TaskStatus},
};

// In-memory storage
static TASKS: Lazy<Mutex<HashMap<Uuid, Task>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});

pub fn create_task(request: CreateTaskRequest) -> Result<Task, ApiError> {
    let now = Utc::now();
    let task = Task {
        id: Uuid::new_v4(),
        name: request.name,
        payload: request.payload,
        priority: request.priority,
        status: TaskStatus::Pending,
        created_at: now,
        updated_at: now,
        completed_at: None,
    };

    let mut tasks = TASKS.lock().unwrap();
    tasks.insert(task.id, task.clone());

    Ok(task)
}

pub fn get_task(id: Uuid) -> Result<Task, ApiError> {
    let tasks = TASKS.lock().unwrap();
    tasks.get(&id).cloned().ok_or_else(|| ApiError::NotFound(format!("Task {} not found", id)))
}

pub fn delete_task(id: Uuid) -> Result<(), ApiError> {
    let mut tasks = TASKS.lock().unwrap();
    tasks.remove(&id);
    Ok(())
}


pub fn list_task() -> Result<Vec<Task>, ApiError> {
    let tasks = TASKS.lock().unwrap();
    let ts = tasks.values().cloned().collect();
    Ok(ts)
}
