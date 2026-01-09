pub fn add(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

pub fn subtract(a: i32, b: i32) -> i32 {
    a.wrapping_sub(b)
}

pub fn multiply(a: i32, b: i32) -> i32 {
    a.wrapping_mul(b)
}

pub fn mul_2_add(a: i32, b: i32) -> i32 {
    (a.wrapping_mul(2)).wrapping_add(b.wrapping_mul(2))
}

pub fn average(a: i32, b: i32) -> i32 {
    (a.wrapping_add(b)) / 2
}

pub fn max(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn min(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}

pub fn abs_diff(a: i32, b: i32) -> i32 {
    if a > b {
        a.wrapping_sub(b)
    } else {
        b.wrapping_sub(a)
    }
}

pub fn weird_addition(a: i32, b: i32) -> i32 {
    a.wrapping_add(b).wrapping_add(42)
}

pub fn f(x: i32) -> i32 {
    x
}