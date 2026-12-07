use std::io::{self, Read};

fn main() -> io::Result<()> {
    let count = count_string_byte(io::stdin())?;
    println!("{}", count);
    Ok(())
}

fn count_string_byte(mut input: impl Read) -> io::Result<usize> {
    let mut input_buffer = Vec::new();
    input.read_to_end(&mut input_buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn counts_hello_bytes() {
        let input = "hello";
        let result = count_string_byte(Cursor::new(input.as_bytes())).unwrap();

        assert_eq!(result, 5);
    }

    #[test]
    fn counts_text_with_newline_bytes() {
        let input = "foo\n";
        let result = count_string_byte(Cursor::new(input.as_bytes())).unwrap();

        assert_eq!(result, 4);
    }

    #[test]
    fn counts_empty_input() {
        let input = "";
        let result = count_string_byte(Cursor::new(input.as_bytes())).unwrap();

        assert_eq!(result, 0);
    }

    #[test]
    fn counts_rust_emoji_and_newline_bytes() {
        let input = "🦀\n";
        let result = count_string_byte(Cursor::new(input.as_bytes())).unwrap();

        assert_eq!(result, 5);
    }

    #[test]
    fn counts_multiple_lines_bytes() {
        let input = "first line\nsecond line\nthird line";
        let result = count_string_byte(Cursor::new(input.as_bytes())).unwrap();

        assert_eq!(result, 33);
    }
}
