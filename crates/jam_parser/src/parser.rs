use jam_ast::{Document, JamVersion};
use jam_lexer::{Lexer, Token, TokenKind};

use crate::ParseResult;

pub struct Parser<'a> {
    source: &'a str,
    lexer: Lexer<'a>,
    current: Token,
    errors: Vec<String>,
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut lexer = Lexer::new(source);
        let current = lexer.next_token();

        Self {
            source,
            lexer,
            current,
            errors: Vec::new(),
        }
    }

    pub fn parse(mut self) -> ParseResult {
        while self.current.kind == TokenKind::Newline {
            self.advance();
        }

        let version = self.parse_version();

        ParseResult {
            document: Document {
                version,
                imports: Vec::new(),
            },
            errors: self.errors,
        }
    }

    fn parse_version(&mut self) -> Option<JamVersion> {
        if self.current.kind != TokenKind::At {
            return None;
        }

        self.advance();

        if self.current.kind != TokenKind::Word || self.current_text() != "jam" {
            return None;
        }

        self.advance();

        if self.current.kind != TokenKind::Word {
            self.errors
                .push("@jam needs a version, like `@jam 1` or `@jam 2.1`".to_string());
            return None;
        }

        let text = self.current_text();
        let version = parse_version_number(text);

        if version.is_none() {
            self.errors.push(format!(
                "`{text}` is not a valid version, expected something like `1` or `2.1`"
            ));
        }

        self.advance();

        if !matches!(self.current.kind, TokenKind::Newline | TokenKind::Eof) {
            self.errors.push(format!(
                "unexpected `{}` after the @jam version",
                self.current_text()
            ));
        }

        version
    }

    fn current_text(&self) -> &'a str {
        self.current.text(self.source)
    }

    fn advance(&mut self) {
        self.current = self.lexer.next_token();
    }
}

fn parse_version_number(text: &str) -> Option<JamVersion> {
    let (major, minor) = match text.split_once('.') {
        Some((major, minor)) => (major, minor),
        None => (text, "0"),
    };

    Some(JamVersion {
        major: parse_version_part(major)?,
        minor: parse_version_part(minor)?,
    })
}

fn parse_version_part(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}
