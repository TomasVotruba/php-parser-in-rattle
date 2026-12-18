use crate::token::{Kind, ParseError, Position, Token, Tokens};

/// Splits a whole file into tokens, with whitespace and comments kept apart as trivia.
pub fn lex(source: &[u8]) -> Result<Tokens, ParseError> {
    let mut lexer = Lexer {
        source,
        offset: 0,
        line: 1,
        tokens: Tokens {
            list: Vec::new(),
            trivia: Vec::new(),
        },
        trivia_start: 0,
    };

    lexer.open_tag()?;
    let mut in_php = true;
    while lexer.offset < source.len() {
        if !in_php {
            return Err(lexer.error("inline HTML is not supported yet"));
        }
        let (kind, end) = lexer.scan()?;
        // only a closing tag gives a `;` that ends with something else
        let closes_php = kind == Kind::Char(b';') && end - lexer.offset > 1;
        lexer.push(kind, end);
        in_php = !closes_php;
    }
    lexer.push(Kind::EndOfFile, source.len());
    Ok(lexer.tokens)
}

struct Lexer<'a> {
    source: &'a [u8],
    offset: usize,
    /// The line at `offset`.
    line: i32,
    tokens: Tokens,
    trivia_start: usize,
}

impl<'a> Lexer<'a> {
    /// The byte at `index`, or 0 past the end.
    fn at(&self, index: usize) -> u8 {
        if index < self.source.len() {
            self.source[index]
        } else {
            0
        }
    }

    fn error(&self, message: &str) -> ParseError {
        ParseError {
            line: self.line,
            message: message.to_string(),
        }
    }

    fn is_line_break(&self, index: usize) -> bool {
        let byte = self.at(index);
        byte == b'\n' || (byte == b'\r' && self.at(index + 1) != b'\n')
    }

    /// Adds the token from `offset` to `end`, and moves there.
    fn push(&mut self, kind: Kind, end: usize) {
        let start_line = self.line;
        let mut end_line = start_line;
        for index in self.offset..end {
            end_line = self.line;
            if self.is_line_break(index) {
                self.line += 1;
            }
        }
        let is_trivia = matches!(
            kind,
            Kind::OpenTag | Kind::Whitespace | Kind::Comment | Kind::DocComment
        );
        let token = Token {
            kind,
            position: Position {
                start_line,
                end_line,
                start: self.offset as i32,
                end: end as i32,
            },
            trivia_start: if is_trivia { 0 } else { self.trivia_start },
            trivia_end: if is_trivia { 0 } else { self.tokens.trivia.len() },
        };
        self.offset = end;
        if is_trivia {
            self.tokens.trivia.push(token);
        } else {
            self.tokens.list.push(token);
            self.trivia_start = self.tokens.trivia.len();
        }
    }

    fn open_tag(&mut self) -> Result<(), ParseError> {
        if self.source.is_empty() {
            return Ok(());
        }
        let is_open_tag = self.source.len() >= 5
            && self.source[..5].eq_ignore_ascii_case(b"<?php")
            && (self.source.len() == 5 || matches!(self.source[5], b' ' | b'\t' | b'\r' | b'\n'));
        if !is_open_tag {
            return Err(self.error("a file has to start with <?php, inline HTML is not supported yet"));
        }
        self.push(Kind::OpenTag, 5);
        Ok(())
    }

    /// The kind and the end of the token at `offset`, the longest one that fits.
    fn scan(&self) -> Result<(Kind, usize), ParseError> {
        let start = self.offset;
        let first = self.at(start);
        let second = self.at(start + 1);
        let third = self.at(start + 2);

        if is_whitespace(first) {
            return Ok((Kind::Whitespace, self.skip_whitespace(start)));
        }
        if first.is_ascii_digit() || (first == b'.' && second.is_ascii_digit()) {
            return Ok(self.number(start));
        }
        if first == b'$' && is_name_start(second) {
            return Ok((Kind::Variable, self.skip_name(start + 1)));
        }
        if first == b'/' && second == b'*' {
            return self.block_comment(start);
        }
        if (first == b'/' && second == b'/') || (first == b'#' && second != b'[') {
            return Ok((Kind::Comment, self.line_comment(start + 1)));
        }
        if first == b'?' && second == b'>' {
            return Ok((Kind::Char(b';'), self.skip_line_break(start + 2)));
        }
        if first == b';' {
            let next = self.skip_whitespace(start + 1);
            if self.at(next) == b'?' && self.at(next + 1) == b'>' {
                return Ok((Kind::Char(b';'), self.skip_line_break(next + 2)));
            }
            return Ok((Kind::Char(b';'), start + 1));
        }
        if first == b'\'' {
            return self.single_quoted(start);
        }
        if first == b'"' {
            return self.double_quoted(start);
        }
        if (first == b'b' || first == b'B') && second == b'"' {
            return self.double_quoted(start + 1);
        }
        if first == b'(' && self.is_cast(start) {
            return Ok((Kind::Unsupported, start + 1));
        }
        if is_name_start(first) {
            return Ok(self.name(start));
        }
        if let Some((kind, length)) = operator(first, second, third) {
            return Ok((kind, start + length));
        }
        if b"=<>!&|+-*/%^.,()[]{}?:~@".contains(&first) {
            return Ok((Kind::Char(first), start + 1));
        }
        if matches!(first, b'$' | b'\\' | b'`' | b'#') {
            return Ok((Kind::Unsupported, start + 1));
        }
        Err(self.error(&format!("unexpected character with code {first}")))
    }

    fn skip_whitespace(&self, mut index: usize) -> usize {
        while is_whitespace(self.at(index)) {
            index += 1;
        }
        index
    }

    fn skip_line_break(&self, index: usize) -> usize {
        if self.at(index) == b'\r' && self.at(index + 1) == b'\n' {
            index + 2
        } else if self.at(index) == b'\r' || self.at(index) == b'\n' {
            index + 1
        } else {
            index
        }
    }

    fn skip_name(&self, mut index: usize) -> usize {
        while is_name_start(self.at(index)) || self.at(index).is_ascii_digit() {
            index += 1;
        }
        index
    }

    fn name(&self, start: usize) -> (Kind, usize) {
        let end = self.skip_name(start);
        if self.at(end) == b'\\' && is_name_start(self.at(end + 1)) {
            return (Kind::Unsupported, end);
        }
        let kind = match std::str::from_utf8(&self.source[start..end]) {
            Ok(word) => keyword(&word.to_ascii_lowercase()),
            Err(_) => Kind::Name,
        };
        (kind, end)
    }

    /// The end of digits that single underscores may separate.
    fn skip_digits(&self, mut index: usize, base: u64) -> usize {
        loop {
            while digit(self.at(index), base).is_some() {
                index += 1;
            }
            if self.at(index) == b'_' && digit(self.at(index + 1), base).is_some() {
                index += 1;
            } else {
                return index;
            }
        }
    }

    fn number(&self, start: usize) -> (Kind, usize) {
        if self.at(start) == b'0' {
            let base = match self.at(start + 1) {
                b'x' => 16,
                b'b' => 2,
                b'o' | b'O' => 8,
                _ => 0,
            };
            if base != 0 && digit(self.at(start + 2), base).is_some() {
                let end = self.skip_digits(start + 2, base);
                return (self.integer_kind(start + 2, end, base), end);
            }
        }

        let mut end = self.skip_digits(start, 10);
        let mut is_float = false;
        if self.at(end) == b'.' {
            is_float = true;
            end += 1;
            if self.at(end).is_ascii_digit() {
                end = self.skip_digits(end, 10);
            }
        }
        if matches!(self.at(end), b'e' | b'E') {
            let mut exponent = end + 1;
            if matches!(self.at(exponent), b'+' | b'-') {
                exponent += 1;
            }
            if self.at(exponent).is_ascii_digit() {
                is_float = true;
                end = self.skip_digits(exponent, 10);
            }
        }
        if is_float {
            return (Kind::Float, end);
        }
        let base = if self.at(start) == b'0' { 8 } else { 10 };
        (self.integer_kind(start, end, base), end)
    }

    /// An integer that doesn't fit 64 bits is a float in PHP.
    fn integer_kind(&self, start: usize, end: usize, base: u64) -> Kind {
        let mut value: u64 = 0;
        for index in start..end {
            if self.at(index) == b'_' {
                continue;
            }
            let Some(digit) = digit(self.at(index), base) else {
                return Kind::Float;
            };
            if value > (i64::MAX as u64 - digit) / base {
                return Kind::Float;
            }
            value = value * base + digit;
        }
        Kind::Integer
    }

    fn line_comment(&self, mut index: usize) -> usize {
        while index < self.source.len() {
            let byte = self.at(index);
            if byte == b'\n' || byte == b'\r' {
                return self.skip_line_break(index);
            }
            if byte == b'?' && self.at(index + 1) == b'>' {
                return index;
            }
            index += 1;
        }
        index
    }

    fn block_comment(&self, start: usize) -> Result<(Kind, usize), ParseError> {
        let mut index = start + 2;
        while index + 1 < self.source.len() {
            if self.at(index) == b'*' && self.at(index + 1) == b'/' {
                let end = index + 2;
                let is_doc = self.at(start + 2) == b'*' && end - start > 4;
                let kind = if is_doc { Kind::DocComment } else { Kind::Comment };
                return Ok((kind, end));
            }
            index += 1;
        }
        Err(self.error("unclosed comment"))
    }

    fn single_quoted(&self, start: usize) -> Result<(Kind, usize), ParseError> {
        let mut index = start + 1;
        while index < self.source.len() {
            match self.at(index) {
                b'\'' => return Ok((Kind::QuotedString, index + 1)),
                b'\\' => index += 2,
                _ => index += 1,
            }
        }
        Err(self.error("unclosed string"))
    }

    fn double_quoted(&self, quote: usize) -> Result<(Kind, usize), ParseError> {
        let mut index = quote + 1;
        while index < self.source.len() {
            let byte = self.at(index);
            let next = self.at(index + 1);
            if byte == b'"' {
                return Ok((Kind::QuotedString, index + 1));
            }
            if (byte == b'$' && (next == b'{' || is_name_start(next)))
                || (byte == b'{' && next == b'$')
            {
                return Err(self.error("variables in strings are not supported yet"));
            }
            index += if byte == b'\\' { 2 } else { 1 };
        }
        Err(self.error("unclosed string"))
    }

    /// Whether `(` starts a cast such as `(int)`.
    fn is_cast(&self, start: usize) -> bool {
        let word_start = self.skip_blanks(start + 1);
        let mut end = word_start;
        while self.at(end).is_ascii_alphabetic() {
            end += 1;
        }
        if self.at(self.skip_blanks(end)) != b')' {
            return false;
        }
        let Ok(word) = std::str::from_utf8(&self.source[word_start..end]) else {
            return false;
        };
        matches!(
            word.to_ascii_lowercase().as_str(),
            "array" | "bool" | "boolean" | "double" | "float" | "int" | "integer" | "object"
                | "string" | "binary" | "unset" | "void"
        )
    }

    fn skip_blanks(&self, mut index: usize) -> usize {
        while matches!(self.at(index), b' ' | b'\t' | 0x0b | 0x0c) {
            index += 1;
        }
        index
    }
}

fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | 0x0b | 0x0c | b'\r' | b'\n')
}

fn is_name_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte >= 0x80
}

fn digit(byte: u8, base: u64) -> Option<u64> {
    let value = match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => return None,
    };
    let value = value as u64;
    if value < base { Some(value) } else { None }
}

/// Operators of two or three characters, longest first.
fn operator(first: u8, second: u8, third: u8) -> Option<(Kind, usize)> {
    let kind = match (first, second, third) {
        (b'?', b'?', b'=') => Kind::CoalesceEqual,
        (b'*', b'*', b'=') => Kind::PowEqual,
        (b'<', b'<', b'=') => Kind::ShiftLeftEqual,
        (b'>', b'>', b'=') => Kind::ShiftRightEqual,
        (b'<', b'=', b'>') => Kind::Spaceship,
        (b'=', b'=', b'=') => Kind::IsIdentical,
        (b'!', b'=', b'=') => Kind::IsNotIdentical,
        (b'.', b'.', b'.') | (b'<', b'<', b'<') | (b'?', b'-', b'>') => Kind::Unsupported,
        _ => Kind::EndOfFile,
    };
    if kind != Kind::EndOfFile {
        return Some((kind, 3));
    }
    let kind = match (first, second) {
        (b'?', b'?') => Kind::Coalesce,
        (b'*', b'*') => Kind::Pow,
        (b'<', b'<') => Kind::ShiftLeft,
        (b'>', b'>') => Kind::ShiftRight,
        (b'<', b'=') => Kind::IsSmallerOrEqual,
        (b'>', b'=') => Kind::IsGreaterOrEqual,
        (b'=', b'=') => Kind::IsEqual,
        (b'!', b'=') | (b'<', b'>') => Kind::IsNotEqual,
        (b'&', b'&') => Kind::BooleanAnd,
        (b'|', b'|') => Kind::BooleanOr,
        (b'+', b'=') => Kind::PlusEqual,
        (b'-', b'=') => Kind::MinusEqual,
        (b'*', b'=') => Kind::MulEqual,
        (b'/', b'=') => Kind::DivEqual,
        (b'.', b'=') => Kind::ConcatEqual,
        (b'%', b'=') => Kind::ModEqual,
        (b'&', b'=') => Kind::AndEqual,
        (b'|', b'=') => Kind::OrEqual,
        (b'^', b'=') => Kind::XorEqual,
        (b'=', b'>') | (b'|', b'>') | (b'+', b'+') | (b'-', b'-') | (b'-', b'>') | (b':', b':') => {
            Kind::Unsupported
        }
        _ => return None,
    };
    Some((kind, 2))
}

/// The kind of a lowercase word.
fn keyword(word: &str) -> Kind {
    match word {
        "echo" => Kind::Echo,
        "if" => Kind::If,
        "elseif" => Kind::ElseIf,
        "else" => Kind::Else,
        "while" => Kind::While,
        "function" => Kind::Function,
        "return" => Kind::Return,
        "or" => Kind::LogicalOr,
        "xor" => Kind::LogicalXor,
        "and" => Kind::LogicalAnd,
        "abstract" | "array" | "as" | "break" | "callable" | "case" | "catch" | "cfunction"
        | "class" | "clone" | "const" | "continue" | "declare" | "default" | "die" | "do"
        | "empty" | "enddeclare" | "endfor" | "endforeach" | "endif" | "endswitch" | "endwhile"
        | "eval" | "exit" | "extends" | "final" | "finally" | "fn" | "for" | "foreach" | "global"
        | "goto" | "implements" | "include" | "include_once" | "instanceof" | "insteadof"
        | "interface" | "isset" | "list" | "match" | "namespace" | "new" | "print" | "private"
        | "protected" | "public" | "readonly" | "require" | "require_once" | "static" | "switch"
        | "throw" | "trait" | "try" | "unset" | "use" | "var" | "yield" | "__class__" | "__dir__"
        | "__file__" | "__function__" | "__halt_compiler" | "__line__" | "__method__"
        | "__namespace__" | "__trait__" => Kind::Unsupported,
        _ => Kind::Name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<Kind> {
        let tokens = lex(source.as_bytes()).unwrap();
        tokens.list.iter().map(|token| token.kind).collect()
    }

    #[test]
    fn empty_file() {
        assert_eq!(kinds(""), vec![Kind::EndOfFile]);
    }

    #[test]
    fn longest_operator_wins() {
        assert_eq!(
            kinds("<?php === == = ** **="),
            vec![
                Kind::IsIdentical,
                Kind::IsEqual,
                Kind::Char(b'='),
                Kind::Pow,
                Kind::PowEqual,
                Kind::EndOfFile,
            ]
        );
    }

    #[test]
    fn numbers() {
        assert_eq!(
            kinds("<?php 1 0x1F 1_000 1.5 .5 1e3 9223372036854775807 9223372036854775808"),
            vec![
                Kind::Integer,
                Kind::Integer,
                Kind::Integer,
                Kind::Float,
                Kind::Float,
                Kind::Float,
                Kind::Integer,
                Kind::Float,
                Kind::EndOfFile,
            ]
        );
    }

    #[test]
    fn lines_and_trivia() {
        let tokens = lex(b"<?php\r\n// one\n/* two\n */ $a").unwrap();
        assert_eq!(tokens.list[0].position.start_line, 4);
        assert_eq!(tokens.list[0].trivia_start, 0);
        assert_eq!(tokens.list[0].trivia_end, 5);
        assert_eq!(tokens.trivia[3].position.start_line, 3);
        assert_eq!(tokens.trivia[3].position.end_line, 4);
    }

    #[test]
    fn errors() {
        assert_eq!(lex(b"<?php\n'open").unwrap_err().line, 2);
        assert!(lex(b"<?php \"$a\";").is_err());
        assert!(lex(b"<p>").is_err());
    }
}
