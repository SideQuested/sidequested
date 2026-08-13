//! Project model. First-class entity. Every todo has a `project_id`; the virtual
//! `prj_inbox` is the default for todos created without a project.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::INBOX_PROJECT_ID;

/// Project identifier. Type alias for readability — underlying type is `String`.
pub type ProjectId = String;

/// A questline (project) in the user's adventurer log.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: ProjectId,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default)]
    pub sort_order: f64,
    #[serde(default)]
    pub is_archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Project {
    /// The virtual inbox project. Auto-created on first boot.
    pub fn inbox() -> Self {
        let now = Utc::now();
        Self {
            id: INBOX_PROJECT_ID.to_string(),
            title: "Inbox".to_string(),
            description: Some("Your incoming quest log.".to_string()),
            color: None,
            sort_order: -1.0, // Always first.
            is_archived: false,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn is_inbox(&self) -> bool {
        self.id == INBOX_PROJECT_ID
    }
}

/// Payload for creating a new project. Server assigns id, created_at, updated_at.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewProject {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub sort_order: f64,
}

impl NewProject {
    /// Validate user input. Returns CoreError::Validation on failure.
    pub fn validate(&self) -> crate::CoreResult<()> {
        if self.title.trim().is_empty() {
            return Err(crate::CoreError::Validation(
                "title cannot be empty".to_string(),
            ));
        }
        Ok(())
    }
}

/// Payload for PATCH /projects/{id}. All fields optional; only set fields are updated.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateProject {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inbox_has_fixed_id() {
        let inbox = Project::inbox();
        assert_eq!(inbox.id, "prj_inbox");
        assert!(inbox.is_inbox());
        assert_eq!(inbox.title, "Inbox");
    }

    #[test]
    fn test_new_project_rejects_empty_title() {
        let new = NewProject {
            title: "  ".to_string(),
            description: None,
            color: None,
            sort_order: 0.0,
        };
        assert!(new.validate().is_err());
    }

    #[test]
    fn test_new_project_accepts_valid_title() {
        let new = NewProject {
            title: "Build a raft".to_string(),
            description: None,
            color: None,
            sort_order: 0.0,
        };
        assert!(new.validate().is_ok());
    }
}
