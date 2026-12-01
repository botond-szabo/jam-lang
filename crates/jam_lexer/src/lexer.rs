use crate::token::{Token, TokenKind};

pub struct Lexer<'a> {
  source: &'a str,
  position: usize,
}

impl<'a> Lexer<'a> {
  pub fn new(source: &'a str) -> Self {
    Self {
      source,
      position: 0,
    }
  }

  pub fn next_token(&mut self) -> Token {
    self.skip_spaces();

    let start: usize = self.position;
    let kind: TokenKind = match self.peek() {
      None => TokenKind::Eof,
      Some('\n') => {
        self.advance();
        TokenKind::Newline
      }
      Some('\u{40}') => {
        self.advance();
        TokenKind::At
      }
      Some('\u{3A}') => {
        self.advance();
        TokenKind::Colon
      }
      Some('\u{23}') => {
        while let Some(c) = self.peek() {
          if c == '\n' {
            break;
          }

          self.advance();
        }

        TokenKind::Comment
      }
      Some(quote @ ('\u{22}' | '\u{27}')) => {
        self.advance();

        while let Some(c) = self.peek() {
          if c == quote || c == '\n' {
            break;
          }

          self.advance();
        }

        if self.peek() == Some(quote) {
          self.advance();
        }

        TokenKind::String
      }
      Some(_) => {
        self.skip_word();
        let text: &str = &self.source[start..self.position];

        match text {
          "true" | "false" => TokenKind::Boolean,
          _ if text.bytes().all(|b: u8| b.is_ascii_digit()) => TokenKind::Integer,
          _ => TokenKind::Word,
        }
      }
    };

    Token {
      kind,
      start,
      end: self.position,
    }
  }

  fn skip_spaces(&mut self) {
    while matches!(self.peek(), Some(' ' | '\t' | '\r')) {
      self.advance();
    }
  }

  fn skip_word(&mut self) {
    while let Some(c) = self.peek() {
      if c.is_whitespace() || c == '\u{40}' || c == '\u{22}' {
        break;
      }

      self.advance();
    }
  }

  fn peek(&self) -> Option<char> {
    self.source[self.position..].chars().next()
  }

  fn advance(&mut self) {
    if let Some(c) = self.peek() {
      self.position += c.len_utf8();
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn lex(source: &str) -> Vec<(TokenKind, &str)> {
    let mut lexer = Lexer::new(source);
    let mut tokens = Vec::new();

    loop {
      let token = lexer.next_token();
      tokens.push((token.kind, token.text(source)));

      if token.kind == TokenKind::Eof {
        return tokens;
      }

      assert!(tokens.len() <= source.len() + 1, "lexer never reached Eof");
    }
  }

  #[test]
  fn empty_source_is_just_eof() {
    assert_eq!(lex(""), vec![(TokenKind::Eof, "")]);
  }

  #[test]
  fn lexes_a_version_line() {
    assert_eq!(
      lex("@jam 2.1"),
      vec![
        (TokenKind::At, "@"),
        (TokenKind::Word, "jam"),
        (TokenKind::Word, "2.1"),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn lexes_an_import_line() {
    assert_eq!(
      lex(r#"@import "orb:circleci/node.v5.2.1""#),
      vec![
        (TokenKind::At, "@"),
        (TokenKind::Word, "import"),
        (TokenKind::String, r#""orb:circleci/node.v5.2.1""#),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn lexes_single_quoted_strings() {
    assert_eq!(
      lex("@import 'gh:actions/checkout.v4'"),
      vec![
        (TokenKind::At, "@"),
        (TokenKind::Word, "import"),
        (TokenKind::String, "'gh:actions/checkout.v4'"),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn a_string_only_closes_with_the_quote_that_opened_it() {
    assert_eq!(
      lex(r#"'say "hi"' "it's""#),
      vec![
        (TokenKind::String, r#"'say "hi"'"#),
        (TokenKind::String, r#""it's""#),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn an_unclosed_string_ends_at_the_line_break() {
    assert_eq!(
      lex("@import \"gh:actions\n@jam 1"),
      vec![
        (TokenKind::At, "@"),
        (TokenKind::Word, "import"),
        (TokenKind::String, "\"gh:actions"),
        (TokenKind::Newline, "\n"),
        (TokenKind::At, "@"),
        (TokenKind::Word, "jam"),
        (TokenKind::Integer, "1"),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn an_apostrophe_inside_a_word_is_not_a_string() {
    assert_eq!(
      lex("don't"),
      vec![(TokenKind::Word, "don't"), (TokenKind::Eof, "")]
    );
  }

  #[test]
  fn lexes_booleans() {
    assert_eq!(
      lex("true false"),
      vec![
        (TokenKind::Boolean, "true"),
        (TokenKind::Boolean, "false"),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn only_lowercase_true_and_false_are_booleans() {
    assert_eq!(
      lex("True FALSE yes no on off truely"),
      vec![
        (TokenKind::Word, "True"),
        (TokenKind::Word, "FALSE"),
        (TokenKind::Word, "yes"),
        (TokenKind::Word, "no"),
        (TokenKind::Word, "on"),
        (TokenKind::Word, "off"),
        (TokenKind::Word, "truely"),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn lexes_integers() {
    assert_eq!(
      lex("0 20 007"),
      vec![
        (TokenKind::Integer, "0"),
        (TokenKind::Integer, "20"),
        (TokenKind::Integer, "007"),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn digits_mixed_with_other_characters_are_words() {
    assert_eq!(
      lex("2.1 -5 v4 20px 1_000"),
      vec![
        (TokenKind::Word, "2.1"),
        (TokenKind::Word, "-5"),
        (TokenKind::Word, "v4"),
        (TokenKind::Word, "20px"),
        (TokenKind::Word, "1_000"),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn quoted_booleans_and_integers_stay_strings() {
    assert_eq!(
      lex(r#""true" '20'"#),
      vec![
        (TokenKind::String, r#""true""#),
        (TokenKind::String, "'20'"),
        (TokenKind::Eof, ""),
      ]
    );
  }

  #[test]
  fn lexes_newlines_between_lines() {
    assert_eq!(
      lex("@jam 1\r\n\nname"),
      vec![
        (TokenKind::At, "@"),
        (TokenKind::Word, "jam"),
        (TokenKind::Integer, "1"),
        (TokenKind::Newline, "\n"),
        (TokenKind::Newline, "\n"),
        (TokenKind::Word, "name"),
        (TokenKind::Eof, ""),
      ]
    );
  }
}
