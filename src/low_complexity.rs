#![warn(clippy::cognitive_complexity)]

pub fn low_complexity(x: i32) -> i32 {
    let mut result = x;

    for i in 0..5 {
        result = apply_parity_adjustment(result, i);
        result = apply_match_transformation(result, i);
        result = handle_threshold_checks(result);
    }

    result = apply_divisibility_reductions(result);
    result
}

fn apply_parity_adjustment(result: i32, i: i32) -> i32 {
    if result % 2 == 0 {
        result + i
    } else {
        result - i
    }
}

fn apply_match_transformation(result: i32, i: i32) -> i32 {
    match result {
        1 => result * 2,
        2 => result / 2,
        3 => result + 10,
        4 => result - 10,
        _ => result + i,
    }
}

fn handle_threshold_checks(mut result: i32) -> i32 {
    if result > 100 {
        result = reduce_high_value(result);
    }

    if result < 0 {
        result = -result;
    }

    if result % 3 == 0 {
        result += 1;
    }

    result
}

fn reduce_high_value(mut result: i32) -> i32 {
    for j in 0..3 {
        result -= j;
    }
    result
}

fn apply_divisibility_reductions(mut result: i32) -> i32 {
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
