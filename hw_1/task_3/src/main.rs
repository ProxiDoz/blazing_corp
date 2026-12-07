use std::io;

fn main() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let count = count_string_byte(&input);
    println!("{}", count);

    Ok(())
}

fn count_string_byte(str: &str) -> usize {
    str.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_hello_byte_test() {
        let str = String::from("hello");
        let result = count_string_byte(&str);

        assert_eq!(result, 5);
    }

    #[test]
    fn count_echo_str_foo_byte_test() {
        let str = String::from("foo\n");
        let result = count_string_byte(&str);

        assert_eq!(result, 4);
    }

    #[test]
    fn count_zero_str_byte_test() {
        let str = String::from("");
        let result = count_string_byte(&str);

        assert_eq!(result, 0);
    }

    #[test]
    fn count_echo_rust_name_str_byte_test() {
        let str = String::from("🦀\n");
        let result = count_string_byte(&str);

        assert_eq!(result, 5);
    }
}
