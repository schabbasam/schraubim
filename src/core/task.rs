
use std::sync::atomic::{AtomicU64, Ordering};

use crate::core::time::*;
use crate::core::color::Color;

#[derive(Debug, Clone)]
pub struct Task {
    // the essential attributes
    id:             u64,
    title:          String,
    // optional attributes
    date:           Option<Date>,
    description:    Option<String>,
    start_time:     Option<Time>,
    duration:       Option<Duration>,
    recurrence:     Option<Recurrence>,
    category:       Option<u64>,
    color:          Option<Color>,
    // completion status
    completed:      bool,
}

pub const MAX_TITLE: usize = 16;
pub const MAX_DESCRIPTION: usize = 100;
pub const MAX_CATEGORY_NAME: usize = 20;

// static means this variable can only exist once for the entire program
// AtomicU64 is able to be changed safely and simultaneously
static NEXT_TASK_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_CATEGORY_ID: AtomicU64 = AtomicU64::new(1);

pub fn allocate_task_id() -> u64 {
    // reminder: this function works on Atomics and returns the current value
    // while also adding to the next value
    NEXT_TASK_ID.fetch_add(1, Ordering::Relaxed)
}

// make sure frehsly allocated ids never collide with loaded ones
pub fn reserve_task_ids(highest_used: u64) {
    NEXT_TASK_ID.fetch_max(highest_used + 1, Ordering::Relaxed);
}

impl Task {

    pub fn validate_title(title: &str) -> Result<(), String> {
        if title.trim().is_empty() {
            return Err("title cannot be empty".to_string());
        }

        if title.chars().count() > MAX_TITLE {
            return Err("title too long".to_string());
        }

        Ok(())
    }

    pub fn validate_description(description: &str) -> Result<(), String> {
        if description.chars().count() > MAX_DESCRIPTION {
            return Err("description too long".to_string());
        }

        Ok(())
    }
    
    pub fn new(title: impl Into<String>) -> Result<Self, String> {
        let title = title.into();

        Self::validate_title(&title)?;

        let id = allocate_task_id();

        Ok(Self {
            id, title, 
            date: None,
            description: None,
            start_time: None,
            duration: None,
            recurrence: None,
            category: None,
            color: None,
            completed: false,
        })
    }

    // ---- all getters ----
    pub fn id(&self) -> u64 { self.id }
    pub fn title(&self) -> &str { &self.title }
    
    // as_ref() converts from &Option<Type> to Option<&Type>, meaning it's perfect for this
    // as_deref() does the same from Option<&String> to Option<&str> (string slices better)
    pub fn date(&self) -> Option<Date> { self.date }
    pub fn description(&self) -> Option<&str> { self.description.as_deref() }
    pub fn start_time(&self) -> Option<Time> { self.start_time }
    pub fn duration(&self) -> Option<Duration> { self.duration }
    pub fn recurrence(&self) -> Option<&Recurrence> { self.recurrence.as_ref() }
    pub fn category(&self) -> Option<u64> { self.category }
    pub fn color(&self) -> Option<Color> { self.color }

    pub fn completed(&self) -> bool { self.completed }

    // ---- all setters ----
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), String> {
        // using impl Into<String> and .into() to accept anything convertible to a String
        let title = title.into();
        Self::validate_title(&title)?;
        self.title = title;
        Ok(())
    }

    pub fn set_description(&mut self, desc: Option<String>) -> Result<(), String> {
        if let Some(ref d) = desc {
            Self::validate_description(d)?;
        }

        self.description = desc;
        Ok(())
    }

    pub fn set_date(&mut self, date: Option<Date>) {
        self.date = date;
    }

    pub fn set_start_time(&mut self, time: Option<Time>) {
        self.start_time = time;
    }

    pub fn set_duration(&mut self, duration: Option<Duration>) {
        self.duration = duration;
    }

    pub fn set_recurrence(&mut self, recurrence: Option<Recurrence>) {
        self.recurrence = recurrence;
    }
    
    pub fn set_completed(&mut self, done: bool) {
        self.completed = done;
    }

    pub fn set_category(&mut self, id: Option<u64>) {
        self.category = id;
    }

    pub fn set_color(&mut self, color: Option<Color>) {
        self.color = color;
    }
}

#[derive(Debug, Clone)]
pub struct Category {
    id:     u64,
    name:   String,
    color:  Color,
}
impl Category {
    pub fn new(name: impl Into<String>, color: Color) -> Result<Self, String> {
        let name = name.into();
        
        if name.trim().is_empty() {
            return Err("category name cannot be empty".to_string());
        }

        if name.chars().count() > MAX_CATEGORY_NAME {
            return Err("category name too long".to_string());
        }

        let id = NEXT_CATEGORY_ID.fetch_add(1, Ordering::Relaxed);

        Ok(Self {id, name, color})
    }
    
    // rebuilds a saved cateory with its old id
    pub fn restore(id: u64, name: impl Into<String>, color: Color) -> Result<Self, String> {
        let name = name.into();

        if id == 0 {
            return Err("invalid category id".to_string());
        }
        if name.trim().is_empty() {
            return Err("category name cannot be empty".to_string());
        }
        if name.chars().count() > MAX_CATEGORY_NAME {
            return Err("category name too long".to_string());
        }

        NEXT_CATEGORY_ID.fetch_max(id + 1, Ordering::Relaxed);
        Ok(Self {id, name, color})
    }

    // ---- getters ----
    pub fn id(&self) -> u64 { self.id }
    pub fn name(&self) -> &str { &self.name }
    pub fn color(&self) -> Color { self.color }

    // ---- setters ----
    pub fn set_name(&mut self, name: impl Into<String>) -> Result<(), String> {
        let name = name.into();

        if name.trim().is_empty() {
            return Err("category name cannot be empty".to_string());
        }

        if name.chars().count() > MAX_CATEGORY_NAME {
            return Err("category name too long".to_string());
        }

        self.name = name;
        Ok(())
    }

    pub fn set_color(&mut self, color: Color) {
        // no validation necessary here 
        self.color = color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    
    #[test]
    fn test_task() {
        let other_date = Date::new(24, 11, 2020).unwrap();
        let random_time = Time::new(11, 55).unwrap();
        let random_duration = Duration::new(20).unwrap();
        let random_recurrence = Recurrence::daily(3).unwrap();
        let random_color = Color::new(200, 211, 23);
        let random_category = Category::new("cat", random_color).unwrap();

        let mut t = Task::new("something").unwrap();
        let other_task = Task::new("second task").unwrap();

        // ---- constructor and default values ----
        assert_ne!(t.id(), 0);
        assert_ne!(other_task.id(), 0);
        assert_ne!(t.id(), other_task.id());

        assert_eq!(t.title(), "something");
        assert_eq!(t.date(), None);
        assert_eq!(t.description(), None);
        assert_eq!(t.start_time(), None);
        assert_eq!(t.duration(), None);
        assert_eq!(t.recurrence(), None);
        assert_eq!(t.category(), None);
        assert_eq!(t.color(), None);
        assert!(!t.completed());

        // ---- constructor validation ----
        assert!(Task::new("").is_err());
        assert!(Task::new("   ").is_err());
        assert!(Task::new("a".repeat(MAX_TITLE + 1)).is_err());
        assert!(Task::new("a".repeat(MAX_TITLE)).is_ok());

        // ---- title validation ----
        assert!(Task::validate_title("").is_err());
        assert!(Task::validate_title("   ").is_err());
        assert!(Task::validate_title("a".repeat(MAX_TITLE + 1).as_str()).is_err());
        assert!(Task::validate_title("a".repeat(MAX_TITLE).as_str()).is_ok());

        // ---- description validation ----
        assert!(Task::validate_description("a".repeat(MAX_DESCRIPTION + 1).as_str()).is_err());
        assert!(Task::validate_description("a".repeat(MAX_DESCRIPTION).as_str()).is_ok());
        assert!(Task::validate_description("").is_ok());

        // ---- valid setters ----
        assert!(t.set_title("new title").is_ok());
        assert!(t.set_description(Some("description".to_string())).is_ok());
        t.set_date(Some(other_date));
        t.set_start_time(Some(random_time));
        t.set_duration(Some(random_duration));
        // for some reason the Recurrence can't implement Copy
        // i guess it is because of the Vec<> in it
        // if we don't want to move it to somewhere, we need to clone it
        t.set_recurrence(Some(random_recurrence.clone()));
        t.set_category(Some(random_category.id()));
        t.set_color(Some(random_color));
        t.set_completed(true);

        // ---- getters after setting values ----
        assert_eq!(t.title(), "new title");
        assert_eq!(t.date(), Some(other_date));
        assert_eq!(t.description(), Some("description"));
        assert_eq!(t.start_time(), Some(random_time));
        assert_eq!(t.duration(), Some(random_duration));
        assert_eq!(t.recurrence(), Some(&random_recurrence.clone()));
        assert_eq!(t.category(), Some(random_category.id()));
        assert_eq!(t.color(), Some(random_color));
        assert!(t.completed());

        // ---- invalid setters ----
        assert!(t.set_title("").is_err());
        assert!(t.set_title("   ").is_err());
        assert!(t.set_title("a".repeat(MAX_TITLE + 1)).is_err());

        assert!(t.set_description(Some("a".repeat(MAX_DESCRIPTION + 1))).is_err());

        // Failed setters must not modify existing values
        assert_eq!(t.title(), "new title");
        assert_eq!(t.description(), Some("description"));

        // ---- reset optional values ----
        assert!(t.set_description(None).is_ok());
        t.set_start_time(None);
        t.set_duration(None);
        t.set_recurrence(None);
        t.set_category(None);
        t.set_color(None);

        assert_eq!(t.description(), None);
        assert_eq!(t.start_time(), None);
        assert_eq!(t.duration(), None);
        assert_eq!(t.recurrence(), None);
        assert_eq!(t.category(), None);
        assert_eq!(t.color(), None);

        // ---- completion status ----
        t.set_completed(false);
        assert!(!t.completed());
    }

    #[test]
    fn test_category() {
        let random_color = Color::new(200, 211, 23);
        let other_color = Color::new(23, 122, 188);

        let mut c = Category::new("idk random stuff", random_color).unwrap();
        let c2 = Category::new("something else", other_color).unwrap();

        // ---- constructor and defaults ----
        // IDs must be nonzero and unique
        assert_ne!(c.id(), 0);
        assert_ne!(c2.id(), 0);
        assert_ne!(c.id(), c2.id());

        assert_eq!(c.name(), "idk random stuff");
        assert_eq!(c.color(), random_color);
        
        // check if empty names throw an error
        assert!(Category::new("", random_color).is_err());
        assert!(Category::new("     ", random_color).is_err());
        
        // the symbol im using for the name has no meaning at all
        assert!(Category::new("x".repeat(MAX_CATEGORY_NAME + 1), random_color).is_err());
        assert!(Category::new("7".repeat(MAX_CATEGORY_NAME), random_color).is_ok());

        // ---- setters ----
        assert!(c.set_name("smthing").is_ok());
        c.set_color(other_color);

        // ---- getters ----
        assert_eq!(c.name(), "smthing");
        assert_eq!(c.color(), other_color);

    }
}
