use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
    Canceled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub original_text: String,
    pub description: String,
    pub status: TaskStatus,
    pub project: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub tags: Vec<String>,
}

impl Task {
    pub fn new(description: String) -> Self {
        Self {
            original_text: format!("- [ ] {}", description),
            description,
            status: TaskStatus::Todo,
            project: None,
            due_date: None,
            tags: Vec::new(),
        }
    }

    pub fn to_markdown(&self) -> String {
        let status_char = match self.status {
            TaskStatus::Todo => ' ',
            TaskStatus::InProgress => '/',
            TaskStatus::Done => 'x',
            TaskStatus::Canceled => '-',
        };
        
        let mut text = format!("- [{}] {}", status_char, self.description);
        
        if let Some(ref proj) = self.project {
            text.push_str(&format!(" #{}", proj));
        }

        for tag in &self.tags {
            text.push_str(&format!(" #{}", tag));
        }

        if let Some(date) = self.due_date {
            text.push_str(&format!(" @due({})", date.format("%Y-%m-%d")));
        }

        text
    }
}
