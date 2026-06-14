#[derive(PartialEq, Debug, Clone)]
pub enum TokenKind {
    Identifier(String),
    Let,
    Print,
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    LParen,
    RParen,
    Semicolon,
    Eof                  // End-of-file marker
}

#[derive(PartialEq, Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,  // token kind  let
    pub lexeme: String,   // source code let a = 5;
    pub pos: usize,       // position
}
