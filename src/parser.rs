use crate::tokenizer;

#[derive(Debug)]
pub enum BinaryOperation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug)]
pub enum UnaryOperation {
    Negative,
}

#[derive(Debug)]
pub enum Expression {
    BinaryOperation(BinaryOperation, Box<Expression>, Box<Expression>),
    UnaryOperation(UnaryOperation, Box<Expression>),
    Number(f64),
}

#[derive(Debug)]
pub enum ParseError {
    UnparsedTokens(Vec<tokenizer::Token>),
    UnexpectedEnd,
    UnexpectedToken(tokenizer::Token),
    UnclosedParenthesis,
}

struct ParseResult { expr: Expression, rest: Vec<tokenizer::Token> }

pub fn parse(tokens: &[tokenizer::Token]) -> Result<Expression, ParseError> {
    let ParseResult { expr, rest } = parse_level0(tokens)?;

    if !rest.is_empty() {
        return Err(ParseError::UnparsedTokens(rest));
    }

    Ok(expr)
}

fn parse_level0(tokens: &[tokenizer::Token]) -> Result<ParseResult, ParseError> {
    let parsed = parse_level1(tokens)?;
    parse_level0_rest(parsed.expr, &parsed.rest);
}

fn parse_level0_rest(expr: Expression, remaining_tokens: &[tokenizer::Token]) -> ParseResult {
    match (expr, remaining_tokens) {
        (left, [tokenizer::Operator::Plus, tokens]) => {
            let (expr, rest) = parse_level1(tokens);
            parse_level0_rest(Expression::BinaryOperation(BinaryOperation::Add, left, expr), rest);
        },
        (left, [tokenizer::Operator::Minus, tokens]) => {
            let (expr, rest) = parse_level1(tokens);
            parse_level0_rest(Expression::BinaryOperation(BinaryOperation::Subtract, left, expr), rest);
        },
        _ => Ok(expr, remaining_tokens),
    }
}
