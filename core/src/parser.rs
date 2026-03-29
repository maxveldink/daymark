use crate::error::Result;
use crate::task::{Task, TaskStatus};
use chrono::NaiveDate;
use regex::Regex;
use std::sync::OnceLock;

pub trait TaskParser {
    fn parse(&self, text: &str) -> Result<Task>;
}

pub struct SimpleParser;

impl TaskParser for SimpleParser {
    fn parse(&self, text: &str) -> Result<Task> {
        static TAG_REGEX: OnceLock<Regex> = OnceLock::new();
        static DUE_REGEX: OnceLock<Regex> = OnceLock::new();
        static CLEAN_DESC_REGEX: OnceLock<Regex> = OnceLock::new();

        let tag_re = TAG_REGEX.get_or_init(|| Regex::new(r"#([a-zA-Z0-9_-]+)").unwrap());
        let due_re = DUE_REGEX.get_or_init(|| Regex::new(r"@due\(([^)]+)\)").unwrap());
        let clean_desc_re = CLEAN_DESC_REGEX.get_or_init(|| Regex::new(r"#[a-zA-Z0-9_-]+|@due\([^)]+\)").unwrap());

        let trimmed = text.trim();
        
        let (status, mut description) = if trimmed.starts_with("- [ ] ") {
            (TaskStatus::Todo, trimmed[6..].to_string())
        } else if trimmed.starts_with("- [x] ") {
            (TaskStatus::Done, trimmed[6..].to_string())
        } else if trimmed.starts_with("- [/] ") {
            (TaskStatus::InProgress, trimmed[6..].to_string())
        } else if trimmed.starts_with("- [-] ") {
            (TaskStatus::Canceled, trimmed[6..].to_string())
        } else {
            // Not explicitly a markdown task, treat everything as content
            let content = if trimmed.starts_with("- ") {
                trimmed[2..].to_string()
            } else {
                trimmed.to_string()
            };
            (TaskStatus::Todo, content)
        };

        let mut tags = Vec::new();
        for cap in tag_re.captures_iter(&description) {
            tags.push(cap[1].to_string());
        }

        let mut due_date = None;
        if let Some(cap) = due_re.captures(&description) {
            let date_str = &cap[1];
            if let Ok(date) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
                due_date = Some(date);
            }
        }

        description = clean_desc_re.replace_all(&description, "").trim().to_string();

        Ok(Task {
            original_text: text.to_string(),
            description,
            status,
            project: None, // Can be assigned later
            due_date,
            tags,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_task() {
        let parser = SimpleParser;
        let task = parser.parse("- [ ] Buy milk #groceries @due(2026-03-30)").unwrap();
        
        assert_eq!(task.status, TaskStatus::Todo);
        assert_eq!(task.description, "Buy milk");
        assert_eq!(task.tags, vec!["groceries"]);
        assert_eq!(task.due_date, Some(NaiveDate::from_ymd_opt(2026, 3, 30).unwrap()));
    }

    #[test]
    fn test_parse_done_task() {
        let parser = SimpleParser;
        let task = parser.parse("- [x] Read chapter 1").unwrap();
        
        assert_eq!(task.status, TaskStatus::Done);
        assert_eq!(task.description, "Read chapter 1");
        assert!(task.tags.is_empty());
        assert_eq!(task.due_date, None);
    }
}
