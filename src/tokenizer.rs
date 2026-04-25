#[derive(Debug, PartialEq)]
pub enum Operator {
    Plus,
    Minus,
    Asterisk,
    Slash,
}

#[derive(Debug, PartialEq)]
pub enum Token {
    Number(f64),
    Operator(Operator),
    ParenthesisStart,
    ParenthesisEnd,
}

#[derive(Debug, PartialEq)]
pub enum TokenizeError {
    EmptyInput,
    InvalidToken(String),
    NumberParseError,
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, TokenizeError> {
    let mut result = Vec::<Token>::new();

    let mut i = 0;
    while i < input.len() {
        let c = input.chars().nth(i).unwrap();
        /* When adding peeking in future, just match on tuple of n-depth. */
        match c {
            ' ' => {},
            '(' => result.push(Token::ParenthesisStart),
            ')' => result.push(Token::ParenthesisEnd),
            '+' => result.push(Token::Operator(Operator::Plus)),
            '-' => result.push(Token::Operator(Operator::Minus)),
            '*' => result.push(Token::Operator(Operator::Asterisk)),
            '/' => result.push(Token::Operator(Operator::Slash)),
            _   => {
                if c.is_ascii_digit() {
                    if let Some(res) = f64_from_string(&input[i..]) {
                        result.push(Token::Number(res.num));
                        i += res.len;
                        continue;
                    } else {
                        return Err(TokenizeError::NumberParseError);
                    }
                } else {
                    return Err(TokenizeError::InvalidToken(c.to_string()));
                }
            }
        }

        i += 1;
    }

    if result.len() == 0 {
        return Err(TokenizeError::EmptyInput);
    }


    Ok(result)
}

struct F64FromStringResult { num: f64, len: usize }

fn f64_from_string(s: &str) -> Option<F64FromStringResult> {
    let len = s.find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(s.len());
    let num = s[..len].parse::<f64>().ok()?;

    Some(F64FromStringResult{ num, len })
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_empty_input() {
        assert_eq!(
            tokenize(""),
            Err(TokenizeError::EmptyInput)
        );
    }

    #[test]
    fn test_whitespace() {
        assert_eq!(
            tokenize("              "),
            Err(TokenizeError::EmptyInput)
        );
    }

    #[test]
    fn test_letters() {
        assert_eq!(
            tokenize("x + 3"),
            Err(TokenizeError::InvalidToken(String::from("x")))
        );
    }

    #[test]
    fn test_float() {
        assert_eq!(
            tokenize("123450.6789"),
            Ok(vec![Token::Number(123450.6789)])
        )
    }

    #[test]
    fn test_operations() {
        assert_eq!(
            tokenize("3.2 + 4 - (8 * 7) / 6"),
            Ok(vec![
                Token::Number(3.2),
                Token::Operator(Operator::Plus),
                Token::Number(4.0),
                Token::Operator(Operator::Minus),
                Token::ParenthesisStart,
                Token::Number(8.0),
                Token::Operator(Operator::Asterisk),
                Token::Number(7.0),
                Token::ParenthesisEnd,
                Token::Operator(Operator::Slash),
                Token::Number(6.0)
            ])
        )
    }

    #[test]
    fn test_invalid_number() {
        assert_eq!(
            tokenize("123.45.67"),
            Err(TokenizeError::NumberParseError)
        )
    }
}
