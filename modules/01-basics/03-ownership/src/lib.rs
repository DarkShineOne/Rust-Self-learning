#![allow(unused_variables)]

/// Потребляет строку, возвращает её без пробелов по краям в верхнем регистре.
pub fn normalize_title(title: String) -> String {
    title.trim().to_uppercase()
}

/// Возвращает исходную строку и её длину в байтах.
pub fn take_and_return(text: String) -> (String, usize) {
    let size = text.len();
    (text, size)
}

/// Создаёт две независимые копии заголовка.
pub fn duplicate_title(title: String) -> (String, String) {
    let copy = title.clone();

    (title, copy)
}
