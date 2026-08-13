//! Todo model. A quest in the user's adventurer log.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::project::ProjectId;

/// Todo identifier. Type alias for readability.
pub type TodoId = String;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum TodoStatus {
    #[default]
    Open,
    Done,
}

impl TodoStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TodoStatus::Open => "open",
            TodoStatus::Done => "done",
        }
    }
}

/// Quest priority. 1 = Urgent, 4 = Low (default).
/// Default = 4 (capture-first: don't force priority decisions at capture time).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(into = "u8", from = "u8")]
pub enum Priority {
    Urgent = 1,
    High = 2,
    Medium = 3,
    Low = 4,
}

impl Default for Priority {
    fn default() -> Self {
        Priority::Low
    }
}

impl From<u8> for Priority {
    fn from(v: u8) -> Self {
        match v {
            1 => Priority::Urgent,
            2 => Priority::High,
            3 => Priority::Medium,
            _ => Priority::Low,
        }
    }
}

impl From<Priority> for u8 {
    fn from(p: Priority) -> u8 {
        p as u8
    }
}

impl Priority {
    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn name(self) -> &'static str {
        match self {
            Priority::Urgent => "Urgent",
            Priority::High => "High",
            Priority::Medium => "Medium",
            Priority::Low => "Low",
        }
    }

    pub fn is_sidequest(self) -> bool {
        // Priority::Low == side quest, per RPG UI vocabulary.
        matches!(self, Priority::Low)
    }
}

/// A quest in the user's log.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Todo {
    pub id: TodoId,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub priority: u8,
    pub status: TodoStatus,
    pub project_id: ProjectId,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_rank: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<TodoId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub is_archived: bool,
}

impl Todo {
    /// Convenience: get the priority as a typed enum.
    pub fn priority_enum(&self) -> Priority {
        Priority::from(self.priority)
    }
}

/// Payload for creating a new todo. Server assigns id, created_at, updated_at, completed_at.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewTodo {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub priority: Option<u8>,
    #[serde(default)]
    pub project_id: Option<ProjectId>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub due_date: Option<DateTime<Utc>>,
    #[serde(default)]
    pub parent_id: Option<TodoId>,
    #[serde(default)]
    pub order_rank: Option<f64>,
}

impl NewTodo {
    pub fn validate(&self) -> crate::CoreResult<()> {
        if self.title.trim().is_empty() {
            return Err(crate::CoreError::Validation(
                "title cannot be empty".to_string(),
            ));
        }
        if let Some(p) = self.priority {
            if !(1..=4).contains(&p) {
                return Err(crate::CoreError::Validation(format!(
                    "priority must be 1..=4, got {}",
                    p
                )));
            }
        }
        Ok(())
    }
}

/// Payload for PATCH /todos/{id}. All fields optional; only set fields are updated.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateTodo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<TodoStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<ProjectId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<Option<DateTime<Utc>>>, // double Option: None=no change, Some(None)=clear
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_rank: Option<Option<f64>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_roundtrip() {
        for p in [Priority::Urgent, Priority::High, Priority::Medium, Priority::Low] {
            let v: u8 = p.into();
            let back: Priority = v.into();
            assert_eq!(p, back);
        }
    }

    #[test]
    fn test_priority_default_is_low() {
        assert_eq!(Priority::default(), Priority::Low);
        assert!(Priority::default().is_sidequest());
    }

    #[test]
    fn test_new_todo_rejects_empty_title() {
        let new = NewTodo {
            title: "".to_string(),
            description: None,
            priority: None,
            project_id: None,
            tags: vec![],
            due_date: None,
            parent_id: None,
            order_rank: None,
        };
        assert!(new.validate().is_err());
    }

    #[test]
    fn test_new_todo_rejects_bad_priority() {
        let new = NewTodo {
            title: "Valid".to_string(),
            description: None,
            priority: Some(7),
            project_id: None,
            tags: vec![],
            due_date: None,
            parent_id: None,
            order_rank: None,
        };
        assert!(new.validate().is_err());
    }

    #[test]
    fn test_new_todo_accepts_valid() {
        let new = NewTodo {
            title: "Buy milk".to_string(),
            description: None,
            priority: Some(2),
            project_id: None,
            tags: vec!["groceries".to_string()],
            due_date: None,
            parent_id: None,
            order_rank: None,
        };
        assert!(new.validate().is_ok());
    }
}
