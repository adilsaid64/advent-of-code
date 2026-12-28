// FizzBuzz takes a number `n` and returns text:

// - divisible by 3 → `"Fizz"`
// - divisible by 5 → `"Buzz"`
// - divisible by both 3 and 5 → `"FizzBuzz"`
// - anything else → the number itself, as text

// n32: unasigned 32 bit int
pub fn fizzbuzz(n: u32) -> String {
    if is_divisible_by(n, 3) && is_divisible_by(n, 5) {
        "FizzBuzz".to_string()
    } else if is_divisible_by(n, 3) {
        "Fizz".to_string()
    } else if is_divisible_by(n, 5) {
        "Buzz".to_string()
    } else {
        n.to_string()
    }
}

// I know i could have just used `n % divisor == 0`
// but felt like i'd get more out of this exercise if i tried to write
// the function my self.
pub fn is_divisible_by(n: u32, divisor: u32) -> bool {
    let mut remaining = n;

    // 6 - 3 = 3
    // 3 - 3 = 0 -> return true
    while remaining >= divisor {
        remaining -= divisor;
        if remaining == 0 {
            return true;
        } else if remaining < divisor {
            return false;
        }
    }
    false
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
        assert_eq!(fizzbuzz(6), "Fizz");
        assert_eq!(fizzbuzz(9), "Fizz");
    }

    #[test]
    fn number_divisible_by_5_is_returned_as_buzz() {
        assert_eq!(fizzbuzz(5), "Buzz");
    }

    #[test]
    fn number_divisible_by_5_and_3_is_returned_as_fizzbuzz() {
        assert_eq!(fizzbuzz(15), "FizzBuzz");
    }
}
