use crate::task::Task;
use chrono::NaiveDate;

pub fn tasks_due_on(tasks: &[Task], date: NaiveDate) -> Vec<Task> {
    tasks.iter()
        .filter(|t| t.due_date == Some(date))
        .cloned()
        .collect()
}

pub fn tasks_due_before(tasks: &[Task], date: NaiveDate) -> Vec<Task> {
    tasks.iter()
        .filter(|t| t.due_date.is_some() && t.due_date.unwrap() < date)
        .cloned()
        .collect()
}

pub fn tasks_without_date(tasks: &[Task]) -> Vec<Task> {
    tasks.iter()
        .filter(|t| t.due_date.is_none())
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::TaskStatus;

    fn test_task(desc: &str, due_date: Option<NaiveDate>) -> Task {
        Task {
            original_text: desc.to_string(),
            description: desc.to_string(),
            status: TaskStatus::Todo,
            project: None,
            due_date,
            tags: vec![],
        }
    }

    #[test]
    fn test_filters() {
        let dth = NaiveDate::from_ymd_opt(2026, 3, 29).unwrap();
        let tomorrow = NaiveDate::from_ymd_opt(2026, 3, 30).unwrap();
        
        let t1 = test_task("Task 1", Some(dth));
        let t2 = test_task("Task 2", Some(tomorrow));
        let t3 = test_task("Task 3", None);

        let tasks = vec![t1, t2, t3];

        let due_today = tasks_due_on(&tasks, dth);
        assert_eq!(due_today.len(), 1);
        assert_eq!(due_today[0].description, "Task 1");

        let past_due = tasks_due_before(&tasks, tomorrow);
        assert_eq!(past_due.len(), 1);
        
        let no_date = tasks_without_date(&tasks);
        assert_eq!(no_date.len(), 1);
    }
}
