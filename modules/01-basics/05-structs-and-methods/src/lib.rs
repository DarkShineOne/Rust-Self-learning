#![allow(unused_variables)]

/// Учебная модель обращения. Инварианты проверяются конструктором.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feedback {
    pub id: u64,
    pub title: String,
    pub rating: u8,
}

impl Feedback {
    /// Создаёт обращение с ненулевым id, непустым title и rating 1..=5.
    /// Title сохраняется без пробелов по краям.
    pub fn new(id: u64, title: String, rating: u8) -> Result<Self, String> {
        if id == 0 {
            return Err("id must be greater than zero".into());
        }

        let trimmed_title = String::from(title.trim());
        if trimmed_title.is_empty() {
            return Err("title must not be empty".into());
        }

        if !(1..=5).contains(&rating) {
            return Err("rating must be between 1 and 5".into());
        }

        Ok(Feedback {
            id,
            title: trimmed_title,
            rating,
        })
    }

    /// Возвращает true для оценки 4 или 5.
    pub fn is_positive(&self) -> bool {
        matches!(self.rating, 4 | 5)
    }

    /// Обновляет оценку или оставляет self неизменным и возвращает Err.
    pub fn update_rating(&mut self, rating: u8) -> Result<(), String> {
        if !(1..=5).contains(&rating) {
            return Err("rating must be between 1 and 5".into());
        }

        self.rating = rating;

        Ok(())
    }

    /// Потребляет обращение и возвращает его заголовок.
    pub fn into_title(self) -> String {
        self.title
    }
}
