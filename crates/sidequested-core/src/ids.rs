//! ID generation. nanoid with type prefix.
//!
//! Format: `<kind>_<8 chars>`, e.g. `todo_a8B3xQ2k`, `prj_inbox`, `note_a8B3xQ`.
//! ~8 chars of nanoid entropy is plenty for solo scale (trillions of combinations).
//!
//! The virtual `prj_inbox` is a fixed string — not nanoid-generated.

use nanoid::nanoid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdKind {
    Todo,
    Project,
    Note,
}

impl IdKind {
    pub fn prefix(&self) -> &'static str {
        match self {
            IdKind::Todo => "todo",
            IdKind::Project => "prj",
            IdKind::Note => "note",
        }
    }
}

pub const INBOX_PROJECT_ID: &str = "prj_inbox";

/// Generate a new prefixed ID.
pub fn generate_id(kind: IdKind) -> String {
    let id: String = nanoid!(8);
    format!("{}_{}", kind.prefix(), id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id_format() {
        let id = generate_id(IdKind::Todo);
        assert!(id.starts_with("todo_"));
        assert_eq!(id.len(), "todo_".len() + 8);

        let id = generate_id(IdKind::Project);
        assert!(id.starts_with("prj_"));
        assert_eq!(id.len(), "prj_".len() + 8);
    }

    #[test]
    fn test_inbox_id_is_fixed() {
        assert_eq!(INBOX_PROJECT_ID, "prj_inbox");
    }
}
