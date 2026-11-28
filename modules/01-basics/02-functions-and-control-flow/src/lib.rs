#![allow(unused_variables)]

/// Возвращает "negative", "zero" или "positive".
pub fn classify_number(number: i32) -> &'static str {
    if number > 0 {
        "positive"
    } else if number < 0 {
        "negative"
    } else {
        "zero"
    }
}

/// Возвращает Fizz, Buzz, FizzBuzz или десятичное представление числа.
pub fn fizz_buzz(number: u32) -> String {
    if number.is_multiple_of(15) {
        return "FizzBuzz".to_string();
    }
    if number.is_multiple_of(3) {
        return "Fizz".to_string();
    }
    if number.is_multiple_of(5) {
        return "Buzz".to_string();
    }

    number.to_string()
}

/// Складывает чётные числа от 0 до limit, не включая limit.
pub fn sum_even_below(limit: u32) -> u32 {
    let mut sum = 0;

    for i in 1..limit {
        if i % 2 == 0 {
            sum += i;
        }
    }

    sum
}

/// Возвращает число шагов Collatz до единицы. Вход гарантированно не меньше 1.
pub fn collatz_steps(number: u64) -> u32 {
    let mut sum = 0;
    let mut num = number;

    while num > 1 {
        if num.is_multiple_of(2) {
            num /= 2;
        } else {
            num = num * 3 + 1;
        }

        sum += 1;
    }

    sum
}
