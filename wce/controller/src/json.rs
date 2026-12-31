//! Sous-ensemble JSON strict et autonome (objets, tableaux, chaînes, entiers,
//! booléens, null). Les flottants sont refusés : les manifestes et l'état WCE
//! n'en utilisent pas.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    pub fn obj<const N: usize>(entries: [(&str, Json); N]) -> Json {
        let mut map = BTreeMap::new();
        for (key, value) in entries {
            map.insert(key.to_string(), value);
        }
        Json::Object(map)
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(map) => map.get(key),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Int(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(values) => Some(values),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Json::Object(map) => Some(map),
            _ => None,
        }
    }

    pub fn parse(input: &str) -> Result<Json, JsonError> {
        let input = input.strip_prefix('\u{feff}').unwrap_or(input);
        let mut parser = Parser {
            input: input.as_bytes(),
            pos: 0,
            depth: 0,
        };
        let value = parser.parse_value()?;
        parser.skip_whitespace();
        if parser.pos != parser.input.len() {
            return parser.error("contenu après la valeur JSON");
        }
        Ok(value)
    }

    pub fn to_string_compact(&self) -> String {
        let mut output = String::new();
        self.write_compact(&mut output);
        output
    }

    pub fn to_string_pretty(&self) -> String {
        let mut output = String::new();
        self.write_pretty(&mut output, 0);
        output
    }

    fn write_compact(&self, output: &mut String) {
        match self {
            Json::Null => output.push_str("null"),
            Json::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
            Json::Int(value) => output.push_str(&value.to_string()),
            Json::Str(value) => write_string(output, value),
            Json::Array(values) => {
                output.push('[');
                for (index, value) in values.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    value.write_compact(output);
                }
                output.push(']');
            }
            Json::Object(map) => {
                output.push('{');
                for (index, (key, value)) in map.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    write_string(output, key);
                    output.push(':');
                    value.write_compact(output);
                }
                output.push('}');
            }
        }
    }

    fn write_pretty(&self, output: &mut String, indent: usize) {
        match self {
            Json::Array(values) if !values.is_empty() => {
                output.push_str("[\n");
                let inner = "  ".repeat(indent + 1);
                for (index, value) in values.iter().enumerate() {
                    output.push_str(&inner);
                    value.write_pretty(output, indent + 1);
                    if index + 1 < values.len() {
                        output.push(',');
                    }
                    output.push('\n');
                }
                output.push_str(&"  ".repeat(indent));
                output.push(']');
            }
            Json::Object(map) if !map.is_empty() => {
                output.push_str("{\n");
                let inner = "  ".repeat(indent + 1);
                for (index, (key, value)) in map.iter().enumerate() {
                    output.push_str(&inner);
                    write_string(output, key);
                    output.push_str(": ");
                    value.write_pretty(output, indent + 1);
                    if index + 1 < map.len() {
                        output.push(',');
                    }
                    output.push('\n');
                }
                output.push_str(&"  ".repeat(indent));
                output.push('}');
            }
            _ => self.write_compact(output),
        }
    }
}

fn write_string(output: &mut String, value: &str) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            character if character < '\u{20}' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize,
    pub message: String,
}

impl fmt::Display for JsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} (octet {})", self.message, self.offset)
    }
}

impl std::error::Error for JsonError {}

struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
    depth: usize,
}

impl Parser<'_> {
    fn error<T>(&self, message: impl Into<String>) -> Result<T, JsonError> {
        Err(JsonError {
            offset: self.pos,
            message: message.into(),
        })
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.input.get(self.pos), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self) -> Result<Json, JsonError> {
        self.skip_whitespace();
        if self.depth >= 64 {
            return self.error("profondeur JSON excessive");
        }
        let byte = match self.input.get(self.pos) {
            Some(byte) => *byte,
            None => return self.error("valeur JSON attendue"),
        };
        match byte {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => self.parse_string().map(Json::Str),
            b't' => {
                self.literal(b"true")?;
                Ok(Json::Bool(true))
            }
            b'f' => {
                self.literal(b"false")?;
                Ok(Json::Bool(false))
            }
            b'n' => {
                self.literal(b"null")?;
                Ok(Json::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_int(),
            _ => self.error("caractère inattendu dans le JSON"),
        }
    }

    fn literal(&mut self, word: &[u8]) -> Result<(), JsonError> {
        if self.input.get(self.pos..self.pos + word.len()) == Some(word) {
            self.pos += word.len();
            Ok(())
        } else {
            self.error("littéral JSON invalide")
        }
    }

    fn parse_int(&mut self) -> Result<Json, JsonError> {
        let start = self.pos;
        if self.input.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        let digits_start = self.pos;
        while matches!(self.input.get(self.pos), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.pos == digits_start {
            return self.error("nombre invalide");
        }
        let digits = &self.input[digits_start..self.pos];
        if digits.len() > 1 && digits[0] == b'0' {
            return self.error("zéro initial interdit");
        }
        if matches!(self.input.get(self.pos), Some(b'.' | b'e' | b'E')) {
            return self.error("seuls les entiers sont acceptés");
        }
        let text = std::str::from_utf8(&self.input[start..self.pos]).map_err(|_| JsonError {
            offset: start,
            message: "entier non UTF-8".to_string(),
        })?;
        match text.parse::<i64>() {
            Ok(value) => Ok(Json::Int(value)),
            Err(_) => self.error("entier hors limites"),
        }
    }

    fn parse_hex4(&mut self) -> Result<u16, JsonError> {
        if self.pos + 4 > self.input.len() {
            return self.error("séquence \\u incomplète");
        }
        let mut value = 0u16;
        for offset in 0..4 {
            let digit = match self.input[self.pos + offset] {
                b'0'..=b'9' => self.input[self.pos + offset] - b'0',
                b'a'..=b'f' => self.input[self.pos + offset] - b'a' + 10,
                b'A'..=b'F' => self.input[self.pos + offset] - b'A' + 10,
                _ => return self.error("chiffre hexadécimal attendu"),
            };
            value = (value << 4) | u16::from(digit);
        }
        self.pos += 4;
        Ok(value)
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        if self.input.get(self.pos) != Some(&b'"') {
            return self.error("chaîne attendue");
        }
        self.pos += 1;
        let mut output = String::new();
        loop {
            let start = self.pos;
            while self.pos < self.input.len() {
                let byte = self.input[self.pos];
                if byte == b'"' || byte == b'\\' {
                    break;
                }
                if byte < 0x20 {
                    return self.error("caractère de contrôle interdit dans une chaîne");
                }
                self.pos += 1;
            }
            if start < self.pos {
                let chunk =
                    std::str::from_utf8(&self.input[start..self.pos]).map_err(|_| JsonError {
                        offset: start,
                        message: "UTF-8 invalide dans une chaîne".to_string(),
                    })?;
                output.push_str(chunk);
            }
            let byte = match self.input.get(self.pos) {
                Some(byte) => *byte,
                None => return self.error("chaîne non fermée"),
            };
            if byte == b'"' {
                self.pos += 1;
                return Ok(output);
            }
            self.pos += 1;
            let escape = match self.input.get(self.pos) {
                Some(escape) => *escape,
                None => return self.error("échappement incomplet"),
            };
            self.pos += 1;
            match escape {
                b'"' => output.push('"'),
                b'\\' => output.push('\\'),
                b'/' => output.push('/'),
                b'b' => output.push('\u{08}'),
                b'f' => output.push('\u{0c}'),
                b'n' => output.push('\n'),
                b'r' => output.push('\r'),
                b't' => output.push('\t'),
                b'u' => {
                    let unit = self.parse_hex4()?;
                    if (0xD800..=0xDBFF).contains(&unit) {
                        if self.input.get(self.pos) != Some(&b'\\')
                            || self.input.get(self.pos + 1) != Some(&b'u')
                        {
                            return self.error("demi-séquence UTF-16 haute isolée");
                        }
                        self.pos += 2;
                        let low = self.parse_hex4()?;
                        if !(0xDC00..=0xDFFF).contains(&low) {
                            return self.error("demi-séquence UTF-16 basse attendue");
                        }
                        let code = 0x10000
                            + ((u32::from(unit) - 0xD800) << 10)
                            + (u32::from(low) - 0xDC00);
                        let character = char::from_u32(code).ok_or_else(|| JsonError {
                            offset: self.pos,
                            message: "caractère Unicode invalide".to_string(),
                        })?;
                        output.push(character);
                    } else if (0xDC00..=0xDFFF).contains(&unit) {
                        return self.error("demi-séquence UTF-16 basse isolée");
                    } else {
                        let character =
                            char::from_u32(u32::from(unit)).ok_or_else(|| JsonError {
                                offset: self.pos,
                                message: "caractère Unicode invalide".to_string(),
                            })?;
                        output.push(character);
                    }
                }
                _ => return self.error("échappement JSON inconnu"),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, JsonError> {
        self.pos += 1;
        self.depth += 1;
        let mut map = BTreeMap::new();
        self.skip_whitespace();
        if self.input.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(Json::Object(map));
        }
        loop {
            self.skip_whitespace();
            let key = self.parse_string()?;
            self.skip_whitespace();
            if self.input.get(self.pos) != Some(&b':') {
                return self.error("':' attendu");
            }
            self.pos += 1;
            let value = self.parse_value()?;
            if map.insert(key.clone(), value).is_some() {
                return self.error(format!("clé JSON dupliquée '{}'", key));
            }
            self.skip_whitespace();
            match self.input.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(Json::Object(map));
                }
                _ => return self.error("',' ou '}' attendu"),
            }
        }
    }

    fn parse_array(&mut self) -> Result<Json, JsonError> {
        self.pos += 1;
        self.depth += 1;
        let mut values = Vec::new();
        self.skip_whitespace();
        if self.input.get(self.pos) == Some(&b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(Json::Array(values));
        }
        loop {
            let value = self.parse_value()?;
            values.push(value);
            self.skip_whitespace();
            match self.input.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(Json::Array(values));
                }
                _ => return self.error("',' ou ']' attendu"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_nested() {
        let value = Json::obj([
            ("a", Json::Int(-42)),
            ("b", Json::Str("héllo\n\"monde\"".to_string())),
            (
                "c",
                Json::Array(vec![Json::Bool(true), Json::Null, Json::Int(0)]),
            ),
            ("d", Json::obj([("e", Json::Str("x".to_string()))])),
        ]);
        let text = value.to_string_pretty();
        assert_eq!(Json::parse(&text).unwrap(), value);
        assert_eq!(Json::parse(&value.to_string_compact()).unwrap(), value);
    }

    #[test]
    fn unicode_escapes_and_surrogates() {
        assert_eq!(
            Json::parse(r#""\u00e9\ud83d\ude00""#).unwrap(),
            Json::Str("é😀".to_string())
        );
        assert!(Json::parse(r#""\ud83d""#).is_err());
        assert!(Json::parse(r#""\ude00""#).is_err());
    }

    #[test]
    fn rejects_malformed_input() {
        for input in [
            "",
            "{",
            "{\"a\":}",
            "{\"a\":1,}",
            "[1,]",
            "{\"a\":1} x",
            "{\"a\":1,\"a\":2}",
            "01",
            "1.5",
            "\"a\nb\"",
            "nul",
        ] {
            assert!(Json::parse(input).is_err(), "accepté à tort : {input:?}");
        }
    }

    #[test]
    fn depth_limit() {
        let deep = format!("{}1{}", "[".repeat(70), "]".repeat(70));
        assert!(Json::parse(&deep).is_err());
    }

    #[test]
    fn control_characters_are_escaped() {
        let value = Json::Str("a\u{01}b".to_string());
        let text = value.to_string_compact();
        assert_eq!(text, "\"a\\u0001b\"");
        assert_eq!(Json::parse(&text).unwrap(), value);
    }
}
