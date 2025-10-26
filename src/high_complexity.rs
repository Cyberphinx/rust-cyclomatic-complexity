#![warn(clippy::cognitive_complexity)]

pub fn high_complexity(x: i32) -> i32 {
    let mut result = x;
    for i in 0..5 {
        if result % 2 == 0 {
            result += i;
        } else {
            result -= i;
        }
        match result {
            1 => result *= 2,
            2 => result /= 2,
            3 => result += 10,
            4 => result -= 10,
            _ => result += i,
        }
        if result > 100 {
            for j in 0..3 {
                result -= j;
            }
        }
        if result < 0 {
            result = -result;
        }
        if result % 3 == 0 {
            result += 1;
        }
    }
    if result % 5 == 0 {
        result /= 5;
    }
    if result % 7 == 0 {
        result /= 7;
    }
    if result % 11 == 0 {
        result /= 11;
    }
    result
}
