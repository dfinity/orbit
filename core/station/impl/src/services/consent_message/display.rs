//! Rendering of consent messages for the displays defined by ICRC-21.
//!
//! A consent message is built as an intent followed by a list of labeled fields, and is then
//! rendered either as Markdown for a generic display or as a list of fields for a fields display
//! (e.g. hardware wallets). Values can contain text chosen by the caller (e.g. a request title),
//! so they are escaped to make sure they cannot change how the rest of the message is displayed.
use crate::errors::ConsentMessageError;
use candid::Nat;
use num_bigint::BigUint;
use station_api::{
    Icrc21ConsentMessage, Icrc21DeviceSpec, Icrc21FieldsDisplay, Icrc21TextValue,
    Icrc21TokenAmount, Icrc21Value,
};

/// The maximum number of fields that a fields display can show.
pub const MAX_FIELDS_DISPLAY_FIELDS: usize = u8::MAX as usize;

/// The maximum number of decimals for which token amounts are formatted as decimal numbers.
const MAX_FORMATTED_DECIMALS: u32 = u8::MAX as u32;

/// The value of a consent message field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    Text(String),
    TokenAmount {
        amount: Nat,
        decimals: u32,
        symbol: String,
    },
}

/// A consent message made of an intent and a list of labeled fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentMessage {
    intent: String,
    fields: Vec<(String, FieldValue)>,
}

impl ConsentMessage {
    pub fn new(intent: impl Into<String>) -> Self {
        Self {
            intent: intent.into(),
            fields: Vec::new(),
        }
    }

    pub fn intent(&self) -> &str {
        &self.intent
    }

    pub fn fields(&self) -> &[(String, FieldValue)] {
        &self.fields
    }

    /// Returns the text of the first field with the given label, if any.
    pub fn text(&self, label: &str) -> Option<&str> {
        self.fields
            .iter()
            .find_map(|(field_label, value)| match value {
                FieldValue::Text(text) if field_label == label => Some(text.as_str()),
                _ => None,
            })
    }

    pub fn add_text(&mut self, label: &str, value: impl Into<String>) {
        self.fields
            .push((label.to_string(), FieldValue::Text(value.into())));
    }

    pub fn add_token_amount(&mut self, label: &str, amount: &Nat, decimals: u32, symbol: &str) {
        self.fields.push((
            label.to_string(),
            FieldValue::TokenAmount {
                amount: amount.clone(),
                decimals,
                symbol: symbol.to_string(),
            },
        ));
    }

    /// Renders the message for the requested display, defaulting to a generic display.
    pub fn render(
        &self,
        device_spec: Option<&Icrc21DeviceSpec>,
    ) -> Result<Icrc21ConsentMessage, ConsentMessageError> {
        match device_spec {
            None | Some(Icrc21DeviceSpec::GenericDisplay) => Ok(
                Icrc21ConsentMessage::GenericDisplayMessage(self.to_generic_display()),
            ),
            Some(Icrc21DeviceSpec::FieldsDisplay) => Ok(
                Icrc21ConsentMessage::FieldsDisplayMessage(self.to_fields_display()?),
            ),
        }
    }

    fn to_generic_display(&self) -> String {
        let mut message = format!("# {}", markdown_escape(&self.intent));

        for (label, value) in &self.fields {
            let value = match value {
                FieldValue::Text(text) => markdown_value(text),
                FieldValue::TokenAmount {
                    amount,
                    decimals,
                    symbol,
                } => markdown_value(&format!(
                    "{} {}",
                    format_token_amount(amount, *decimals),
                    symbol
                )),
            };

            message.push_str(&format!("\n\n**{}:** {}", markdown_escape(label), value));
        }

        message
    }

    fn to_fields_display(&self) -> Result<Icrc21FieldsDisplay, ConsentMessageError> {
        if self.fields.len() > MAX_FIELDS_DISPLAY_FIELDS {
            return Err(ConsentMessageError::ConsentMessageUnavailable {
                reason: format!(
                    "The consent message has {} fields, more than the {} fields a fields display can show.",
                    self.fields.len(),
                    MAX_FIELDS_DISPLAY_FIELDS
                ),
            });
        }

        let fields = self
            .fields
            .iter()
            .map(|(label, value)| {
                let value = match value {
                    FieldValue::Text(text) => text_value(text),
                    FieldValue::TokenAmount {
                        amount,
                        decimals,
                        symbol,
                    } => match (u64::try_from(&amount.0), u8::try_from(*decimals)) {
                        (Ok(amount), Ok(decimals)) => Icrc21Value::TokenAmount(Icrc21TokenAmount {
                            decimals,
                            amount,
                            symbol: plain_text(symbol),
                        }),
                        // The amount does not fit the token amount value of the standard.
                        _ => text_value(&format!(
                            "{} {}",
                            format_token_amount(amount, *decimals),
                            symbol
                        )),
                    },
                };

                (plain_text(label), value)
            })
            .collect();

        Ok(Icrc21FieldsDisplay {
            intent: plain_text(&self.intent),
            fields,
        })
    }
}

fn text_value(text: &str) -> Icrc21Value {
    Icrc21Value::Text(Icrc21TextValue {
        content: plain_text(text),
    })
}

/// Formats a token amount given in its smallest unit as a decimal number, without rounding.
///
/// e.g. `150_000_000` with `8` decimals is formatted as `1.5`.
pub fn format_token_amount(amount: &Nat, decimals: u32) -> String {
    let digits = amount.0.to_string();

    if decimals == 0 {
        return digits;
    }

    if decimals > MAX_FORMATTED_DECIMALS {
        return format!("{digits} (smallest unit, {decimals} decimals)");
    }

    let decimals = decimals as usize;
    let digits = if digits.len() <= decimals {
        format!("{}{}", "0".repeat(decimals - digits.len() + 1), digits)
    } else {
        digits
    };

    let (integer, fraction) = digits.split_at(digits.len() - decimals);
    let fraction = fraction.trim_end_matches('0');

    if fraction.is_empty() {
        integer.to_string()
    } else {
        format!("{integer}.{fraction}")
    }
}

/// Formats an amount of cycles, e.g. `1_500_000_000_000` is formatted as `1.5 TC`.
pub fn format_cycles(cycles: u128) -> String {
    format!(
        "{} TC ({} cycles)",
        format_token_amount(&Nat(BigUint::from(cycles)), 12),
        cycles
    )
}

/// Whether the character could change how the surrounding text is displayed: control
/// characters, line and paragraph separators, invisible characters and bidirectional
/// formatting characters.
fn is_unsafe_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180B}'..='\u{180F}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202F}'
                | '\u{205F}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF0}'..='\u{FFFB}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{E0000}'..='\u{E0FFF}'
        )
}

/// Replaces the characters that could change how the text is displayed with their visible
/// `\u{...}` escape sequence, and escapes backslashes so that escape sequences cannot be forged.
///
/// With `ascii_only`, every character outside of printable ASCII is escaped, which is what
/// constrained displays such as hardware wallets can show.
fn escape_unsafe_chars(text: &str, ascii_only: bool) -> String {
    let mut escaped = String::with_capacity(text.len());

    for c in text.chars() {
        if c == '\\' {
            escaped.push_str("\\\\");
        } else if is_unsafe_char(c) || (ascii_only && !(' '..='~').contains(&c)) {
            escaped.push_str(&format!("\\u{{{:04X}}}", c as u32));
        } else {
            escaped.push(c);
        }
    }

    escaped
}

/// Converts text to plain printable ASCII for a fields display.
pub fn plain_text(text: &str) -> String {
    escape_unsafe_chars(text, true)
}

/// The characters that can start or end Markdown formatting (emphasis, code, links, html,
/// headings, lists, tables, entities and escapes).
const MARKDOWN_SPECIAL_CHARS: &str = "\\`*_{}[]<>()#+-.!|~&";

/// Escapes text so that it is displayed literally when rendered as Markdown.
fn markdown_escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());

    for c in escape_unsafe_chars(text, false).chars() {
        if MARKDOWN_SPECIAL_CHARS.contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }

    escaped
}

/// Renders a value as a Markdown code span when it can be shown verbatim in one, which is the
/// case for printable ASCII without backticks (e.g. ids, addresses and hashes), and as escaped
/// text otherwise.
fn markdown_value(text: &str) -> String {
    let fits_code_span = !text.is_empty()
        && !text.starts_with(' ')
        && !text.ends_with(' ')
        && text.chars().all(|c| (' '..='~').contains(&c) && c != '`');

    if fits_code_span {
        format!("`{text}`")
    } else if text.is_empty() {
        markdown_escape("(empty)")
    } else {
        markdown_escape(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nat(value: u128) -> Nat {
        Nat(BigUint::from(value))
    }

    fn sample_message() -> ConsentMessage {
        let mut message = ConsentMessage::new("Create request: Transfer");
        message.add_text("To", "6c0a1b7e-3b60-4bfa-b3f5-0f0dd8e7fda4");
        message.add_token_amount("Amount", &nat(150_000_000), 8, "ICP");
        message
    }

    #[test]
    fn formats_token_amounts_without_rounding() {
        assert_eq!(format_token_amount(&nat(150_000_000), 8), "1.5");
        assert_eq!(format_token_amount(&nat(100_000_000), 8), "1");
        assert_eq!(format_token_amount(&nat(1), 8), "0.00000001");
        assert_eq!(format_token_amount(&nat(0), 8), "0");
        assert_eq!(format_token_amount(&nat(12_345), 0), "12345");
        assert_eq!(
            format_token_amount(&nat(1_000_000_000_000_000_000_001), 18),
            "1000.000000000000000001"
        );
        assert_eq!(
            format_token_amount(&nat(5), 1_000),
            "5 (smallest unit, 1000 decimals)"
        );
    }

    #[test]
    fn formats_cycles() {
        assert_eq!(
            format_cycles(1_500_000_000_000),
            "1.5 TC (1500000000000 cycles)"
        );
    }

    #[test]
    fn renders_generic_display_by_default() {
        let message = sample_message();

        let expected = "# Create request: Transfer\n\n**To:** `6c0a1b7e-3b60-4bfa-b3f5-0f0dd8e7fda4`\n\n**Amount:** `1.5 ICP`";
        assert_eq!(
            message.render(None).unwrap(),
            Icrc21ConsentMessage::GenericDisplayMessage(expected.to_string())
        );
        assert_eq!(
            message
                .render(Some(&Icrc21DeviceSpec::GenericDisplay))
                .unwrap(),
            Icrc21ConsentMessage::GenericDisplayMessage(expected.to_string())
        );
    }

    #[test]
    fn renders_fields_display() {
        let message = sample_message();

        assert_eq!(
            message
                .render(Some(&Icrc21DeviceSpec::FieldsDisplay))
                .unwrap(),
            Icrc21ConsentMessage::FieldsDisplayMessage(Icrc21FieldsDisplay {
                intent: "Create request: Transfer".to_string(),
                fields: vec![
                    (
                        "To".to_string(),
                        Icrc21Value::Text(Icrc21TextValue {
                            content: "6c0a1b7e-3b60-4bfa-b3f5-0f0dd8e7fda4".to_string()
                        })
                    ),
                    (
                        "Amount".to_string(),
                        Icrc21Value::TokenAmount(Icrc21TokenAmount {
                            decimals: 8,
                            amount: 150_000_000,
                            symbol: "ICP".to_string()
                        })
                    ),
                ],
            })
        );
    }

    #[test]
    fn renders_amounts_above_u64_as_text_in_fields_display() {
        let mut message = ConsentMessage::new("Transfer");
        message.add_token_amount("Amount", &nat(1_000_000_000_000_000_000_001), 18, "ckETH");

        let Icrc21ConsentMessage::FieldsDisplayMessage(display) = message
            .render(Some(&Icrc21DeviceSpec::FieldsDisplay))
            .unwrap()
        else {
            panic!("expected a fields display message");
        };

        assert_eq!(
            display.fields[0].1,
            Icrc21Value::Text(Icrc21TextValue {
                content: "1000.000000000000000001 ckETH".to_string()
            })
        );
    }

    #[test]
    fn escapes_markdown_in_caller_text() {
        let mut message = ConsentMessage::new("Approve request");
        message.add_text(
            "Title",
            "**Send** `all` [funds](https://example.com)\n# Done",
        );

        let Icrc21ConsentMessage::GenericDisplayMessage(text) = message.render(None).unwrap()
        else {
            panic!("expected a generic display message");
        };

        assert_eq!(
            text,
            "# Approve request\n\n**Title:** \\*\\*Send\\*\\* \\`all\\` \\[funds\\]\\(https://example\\.com\\)\\\\u\\{000A\\}\\# Done"
        );
    }

    #[test]
    fn escapes_unsafe_characters() {
        // Right-to-left override, zero width space, line separator and a backslash.
        let text = "pay\u{202E}evil\u{200B}x\u{2028}y\\z";

        assert_eq!(
            plain_text(text),
            "pay\\u{202E}evil\\u{200B}x\\u{2028}y\\\\z"
        );
        assert_eq!(
            escape_unsafe_chars(text, false),
            "pay\\u{202E}evil\\u{200B}x\\u{2028}y\\\\z"
        );
    }

    #[test]
    fn escapes_invisible_characters_in_generic_display() {
        // Hangul filler, combining grapheme joiner, deprecated format character and a tag
        // character.
        assert_eq!(
            escape_unsafe_chars("a\u{3164}b\u{034F}c\u{206A}d\u{E0041}e", false),
            "a\\u{3164}b\\u{034F}c\\u{206A}d\\u{E0041}e"
        );
    }

    #[test]
    fn keeps_unicode_in_generic_display_but_not_in_fields_display() {
        assert_eq!(
            escape_unsafe_chars("Zahlung für Café", false),
            "Zahlung für Café"
        );
        assert_eq!(
            plain_text("Zahlung für Café"),
            "Zahlung f\\u{00FC}r Caf\\u{00E9}"
        );
    }

    #[test]
    fn renders_empty_text_visibly() {
        assert_eq!(markdown_value(""), "\\(empty\\)");
    }

    #[test]
    fn fails_when_fields_display_has_too_many_fields() {
        let mut message = ConsentMessage::new("Too long");
        for i in 0..=MAX_FIELDS_DISPLAY_FIELDS {
            message.add_text("Field", i.to_string());
        }

        assert!(matches!(
            message.render(Some(&Icrc21DeviceSpec::FieldsDisplay)),
            Err(ConsentMessageError::ConsentMessageUnavailable { .. })
        ));
        assert!(message.render(None).is_ok());
    }
}
