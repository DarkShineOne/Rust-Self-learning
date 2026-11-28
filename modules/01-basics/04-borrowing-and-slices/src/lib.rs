#![allow(unused_variables)]

/// Возвращает первое whitespace-separated слово или пустую строку.
pub fn first_word(text: &str) -> &str {
    let s = text.split_whitespace().next();
    s.unwrap_or("")
}

/// Складывает элементы среза. Пустой срез имеет сумму 0.
pub fn sum_slice(values: &[i32]) -> i64 {
    let mut total: i64 = 0;
    for v in values {
        total += i64::from(*v);
    }

    total
}

/// Ограничивает каждый элемент диапазоном min..=max. Вход min <= max.
pub fn clamp_all(values: &mut [i32], min: i32, max: i32) {
    for i in values {
        if *i < min {
            *i = min;
        }
        if *i > max {
            *i = max;
        }
    }
}
