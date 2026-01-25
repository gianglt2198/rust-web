use async_trait::async_trait;
use chrono::Utc;
use sqlx::{PgPool, Postgres, QueryBuilder, Row};
use uuid::Uuid;

use crate::{
    error::ApiError,
    models::{
        query::{SortField, TaskQuery},
        task::{CreateTaskRequest, Task, TaskPriority, TaskStatus},
        PaginatedResponse, PaginationMeta, SortOrder,
    },
    repositories::TaskRepository,
};

/// PostgreSQL implemetation of TaskRepository
#[derive(Debug, Clone)]
pub struct PgTaskRepository {
    pool: PgPool,
}

impl PgTaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TaskRepository for PgTaskRepository {
    async fn create(&self, request: CreateTaskRequest) -> Result<Task, ApiError> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        let task = sqlx::query_as!(
            Task,
            r#"
            INSERT INTO tasks (id, name, payload, priority, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING 
                id,
                name,
                payload,
                priority as "priority: TaskPriority",
                status as "status: TaskStatus",
                created_at,
                updated_at,
                completed_at
            "#,
            id,
            request.name,
            request.payload,
            request.priority as TaskPriority,
            TaskStatus::Pending as TaskStatus,
            now,
            now,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error creating task: {:?}", e);
            ApiError::InternalError
        })?;

        tracing::info!(task_id = %task.id, "Task created in database");
        Ok(task)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Task>, ApiError> {
        let task = sqlx::query_as!(
            Task,
            r#"
            SELECT 
                id,
                name,
                payload,
                priority as "priority: TaskPriority",
                status as "status: TaskStatus",
                created_at,
                updated_at,
                completed_at
            FROM tasks
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error fetching task {}: {:?}", id, e);
            ApiError::InternalError
        })?;

        Ok(task)
    }

    // async fn find_all(&self) -> Result<Vec<Task>, ApiError> {
    //     let tasks = sqlx::query_as!(
    //         Task,
    //         r#"
    //         SELECT
    //             id,
    //             name,
    //             payload,
    //             priority as "priority: TaskPriority",
    //             status as "status: TaskStatus",
    //             created_at,
    //             updated_at,
    //             completed_at
    //         FROM tasks
    //         ORDER BY created_at DESC
    //         "#
    //     )
    //     .fetch_all(&self.pool)
    //     .await
    //     .map_err(|e| {
    //         tracing::error!("Database error fetching all tasks: {:?}", e);
    //         ApiError::InternalError
    //     })?;

    //     Ok(tasks)
    // }

    async fn find_with_query(&self, query: TaskQuery) -> Result<PaginatedResponse<Task>, ApiError> {
        let limit = query.limit.unwrap_or(20);
        let offset = query.offset.unwrap_or(0);

        let total = self.count(&query).await?;

        let mut query_builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"
            SELECT 
                id,
                name,
                payload,
                priority,
                status,
                created_at,
                updated_at,
                completed_at
            FROM tasks
            WHERE 1=1
            "#,
        );

        if let Some(status) = &query.status {
            query_builder.push(" AND status = ");
            query_builder.push_bind(status);
        }

        if let Some(priority) = &query.priority {
            query_builder.push(" AND priority = ");
            query_builder.push_bind(priority);
        }

        // Full-text search on name
        if let Some(search) = &query.search {
            query_builder.push(" AND name ILIKE ");
            query_builder.push_bind(format!("%{}%", search));
        }

        // Cursor-based pagination (if cursor provided)
        if let Some(cursor_id) = &query.cursor {
            query_builder.push(" AND created_at < (SELECT created_at FROM tasks WHERE id = ");
            query_builder.push_bind(cursor_id);
            query_builder.push(")");
        }

        // Sorting
        let sort_field = query.sort_by.unwrap_or(SortField::CreatedAt);
        let sort_order = query.sort_order.unwrap_or(SortOrder::Desc);

        query_builder.push(" ORDER BY ");
        match sort_field {
            SortField::CreatedAt => query_builder.push("created_at"),
            SortField::UpdatedAt => query_builder.push("updated_at"),
            SortField::Priority => query_builder.push("priority"),
            SortField::Name => query_builder.push("name"),
        };

        match sort_order {
            SortOrder::Asc => query_builder.push(" ASC"),
            SortOrder::Desc => query_builder.push(" DESC"),
        };

        // Pagination
        query_builder.push(" LIMIT ");
        query_builder.push_bind(limit);
        query_builder.push(" OFFSET ");
        query_builder.push_bind(offset);

        let rows = query_builder
            .build()
            .fetch_all(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Database error in find_with_query: {:?}", e);
                ApiError::InternalError
            })?;

        let tasks: Vec<Task> = rows
            .iter()
            .map(|row| {
                use Row;

                Task {
                    id: row.get("id"),
                    name: row.get("name"),
                    payload: row.get("payload"),
                    priority: row.get("priority"),
                    status: row.get("status"),
                    created_at: row.get("created_at"),
                    updated_at: row.get("updated_at"),
                    completed_at: row.get("completed_at"),
                }
            })
            .collect();

        let meta = PaginationMeta {
            total,
            limit,
            offset,
            has_more: offset + limit < total,
        };

        Ok(PaginatedResponse { data: tasks, meta })
    }

    async fn count(&self, query: &TaskQuery) -> Result<i64, ApiError> {
        let mut query_builder: QueryBuilder<Postgres> =
            QueryBuilder::new("SELECT COUNT(*) FROM tasks WHERE 1=1");

        // Apply same filters as find_with_query
        if let Some(status) = &query.status {
            query_builder.push(" AND status = ");
            query_builder.push_bind(status);
        }

        if let Some(priority) = &query.priority {
            query_builder.push(" AND priority = ");
            query_builder.push_bind(priority);
        }

        if let Some(search) = &query.search {
            query_builder.push(" AND name ILIKE ");
            query_builder.push_bind(format!("%{}%", search));
        }

        let count: (i64,) = query_builder
            .build_query_as()
            .fetch_one(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Database error in count: {:?}", e);
                ApiError::InternalError
            })?;
        Ok(count.0)
    }

    async fn update(&self, task: Task) -> Result<Task, ApiError> {
        let updated_task = sqlx::query_as!(
            Task,
            r#"
            UPDATE tasks
            SET 
                name = $2,
                payload = $3,
                priority = $4,
                status = $5,
                updated_at = $6,
                completed_at = $7
            WHERE id = $1
            RETURNING 
                id,
                name,
                payload,
                priority as "priority: TaskPriority",
                status as "status: TaskStatus",
                created_at,
                updated_at,
                completed_at
            "#,
            task.id,
            task.name,
            task.payload,
            task.priority as TaskPriority,
            task.status as TaskStatus,
            Utc::now(),
            task.completed_at,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error updating task {}: {:?}", task.id, e);
            ApiError::InternalError
        })?;

        tracing::info!(task_id = %updated_task.id, "Task updated in database");
        Ok(updated_task)
    }

    async fn delete(&self, id: Uuid) -> Result<bool, ApiError> {
        let result = sqlx::query!(
            r#"
            DELETE FROM tasks
            WHERE id = $1
            "#,
            id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| {
            tracing::error!("Database error deleting task {}: {:?}", id, e);
            ApiError::InternalError
        })?;

        let deleted = result.rows_affected() > 0;

        if deleted {
            tracing::info!(task_id = %id, "Task deleted from database");
        }

        Ok(deleted)
    }

    async fn health_check(&self) -> Result<(), ApiError> {
        sqlx::query!("SELECT 1 as health")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Database health check failed: {:?}", e);
                ApiError::InternalError
            })?;

        Ok(())
    }
}
