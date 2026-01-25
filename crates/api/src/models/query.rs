use serde::Deserialize;
use validator::Validate;

use super::task::{TaskPriority, TaskStatus};

use crate::{
    models::{SortOrder},
};

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum SortField {
    CreatedAt,
    UpdatedAt,
    Priority,
    Name,
}

#[derive(Debug, Deserialize, Validate)]
pub struct TaskQuery {
    // Pagination
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<i64>,
    
    pub offset: Option<i64>,
    
    // Cursor-based pagination (alternative to offset)
    pub cursor: Option<uuid::Uuid>,
    
    // Filtering
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    
    // Search
    pub search: Option<String>,
    
    // Sorting
    pub sort_by: Option<SortField>,
    pub sort_order: Option<SortOrder>,
}

impl Default for TaskQuery {
    fn default() -> Self {
        Self {
            limit: Some(20),
            offset: None,
            cursor: None,
            status: None,
            priority: None,
            search: None,
            sort_by: Some(SortField::CreatedAt),
            sort_order: Some(SortOrder::Desc),
        }
    }
}
