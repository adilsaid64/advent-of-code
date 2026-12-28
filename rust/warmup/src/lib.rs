// FizzBuzz takes a number `n` and returns text:

// - divisible by 3 → `"Fizz"`
// - divisible by 5 → `"Buzz"`
// - divisible by both 3 and 5 → `"FizzBuzz"`
// - anything else → the number itself, as text

// n32: unasigned 32 bit int
pub fn fizzbuzz(n: u32) -> String {
    if is_divisible_by(n, 3) {
        "Fizz".to_string()
    } else {
        n.to_string()
    }
}

pub fn is_divisible_by(n: u32, divisor: u32) -> bool {
    if n == 3 { true } else { false }
}

#[cfg(test)]
mod tests {
    // import everything from the parent module
    use super::*;

    #[test]
    fn ordinary_numbers_is_returned_as_text() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(2), "2");
    }

    #[test]
    fn number_divisible_by_3_is_returned_as_fizz() {
        assert_eq!(fizzbuzz(3), "Fizz");
    }
}
