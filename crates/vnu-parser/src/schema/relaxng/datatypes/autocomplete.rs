//! `AbstractAutocompleteDetails` and its `AutocompleteDetails*` subclasses.

use super::{Html5Datatype, bad, is_whitespace};
use vnu_relaxng::DatatypeException;

const CONTACT_TYPES: &[&str] = &["home", "work", "mobile", "fax", "pager"];

const ALL_FIELD_NAMES: &[&str] = &[
    "name",
    "honorific-prefix",
    "given-name",
    "additional-name",
    "family-name",
    "honorific-suffix",
    "nickname",
    "organization-title",
    "username",
    "new-password",
    "current-password",
    "one-time-code",
    "organization",
    "street-address",
    "address-line1",
    "address-line2",
    "address-line3",
    "address-level4",
    "address-level3",
    "address-level2",
    "address-level1",
    "country",
    "country-name",
    "postal-code",
    "cc-name",
    "cc-given-name",
    "cc-additional-name",
    "cc-family-name",
    "cc-number",
    "cc-exp",
    "cc-exp-month",
    "cc-exp-year",
    "cc-csc",
    "cc-type",
    "transaction-currency",
    "transaction-amount",
    "language",
    "bday",
    "bday-day",
    "bday-month",
    "bday-year",
    "sex",
    "url",
    "photo",
    "tel",
    "tel-country-code",
    "tel-national",
    "tel-area-code",
    "tel-local",
    "tel-local-prefix",
    "tel-local-suffix",
    "tel-extension",
    "email",
    "impp",
];

const TEL_FIELD_NAMES: &[&str] = &[
    "tel",
    "tel-country-code",
    "tel-national",
    "tel-area-code",
    "tel-local",
    "tel-local-prefix",
    "tel-local-suffix",
    "tel-extension",
];

/// One `AutocompleteDetails*` subclass: the field names it allows, alone and
/// after a contact type.
#[derive(Clone, Copy)]
pub enum AutocompleteDetails {
    Any,
    Date,
    Email,
    Month,
    Numeric,
    Password,
    Tel,
    Text,
    Url,
}

impl AutocompleteDetails {
    /// `checkValid(literal)` as the Assertions report it: the exception message
    /// after its first ": ".
    pub fn error_detail(self, literal: &str) -> Option<String> {
        let message = self.check(literal).err()?.message.unwrap_or_default();
        Some(match message.split_once(": ") {
            Some((_, detail)) => detail.to_string(),
            None => message,
        })
    }

    /// `getAllowedFieldnames().contains(token)`.
    fn allows(self, token: &str) -> bool {
        match self {
            Self::Any => ALL_FIELD_NAMES.contains(&token),
            // Every field name but "street-address".
            Self::Text => token != "street-address" && ALL_FIELD_NAMES.contains(&token),
            Self::Date => token == "bday",
            Self::Email => matches!(token, "email" | "username"),
            Self::Month => token == "cc-exp",
            Self::Numeric => matches!(
                token,
                "cc-exp-month"
                    | "cc-exp-year"
                    | "transaction-amount"
                    | "bday-day"
                    | "bday-month"
                    | "bday-year"
            ),
            Self::Password => {
                matches!(token, "new-password" | "current-password" | "one-time-code")
            }
            Self::Tel => token == "tel",
            Self::Url => matches!(token, "url" | "photo" | "impp"),
        }
    }

    /// `getAllowedContactFieldnames().contains(token)`.
    fn allows_contact(self, token: &str) -> bool {
        match self {
            Self::Any => TEL_FIELD_NAMES.contains(&token),
            Self::Text => matches!(token, "email" | "impp") || TEL_FIELD_NAMES.contains(&token),
            Self::Email => token == "email",
            Self::Tel => token == "tel",
            Self::Url => token == "impp",
            Self::Date | Self::Month | Self::Numeric | Self::Password => false,
        }
    }

    /// `checkTokens`.
    fn check_tokens(self, mut tokens: &[String]) -> Result<(), String> {
        let mut is_contact_details = false;
        if tokens.is_empty() {
            return Ok(());
        }
        if tokens[0].starts_with("section-") {
            tokens = &tokens[1..];
        }
        if tokens
            .first()
            .is_some_and(|t| t == "shipping" || t == "billing")
        {
            tokens = &tokens[1..];
        }
        if tokens
            .first()
            .is_some_and(|t| CONTACT_TYPES.contains(&t.as_str()))
        {
            tokens = &tokens[1..];
            is_contact_details = true;
        }
        for (i, token) in tokens.iter().enumerate() {
            let token = token.as_str();
            if token == "webauthn" {
                if tokens.len() == 1 {
                    return Err("The token “webauthn” must not be the only token in a list of autofill detail tokens.".to_string());
                } else if i == tokens.len() - 1 {
                    return Ok(());
                } else {
                    return Err("The token “webauthn” must only appear as the very last token in a list of autofill detail tokens.".to_string());
                }
            }
            if CONTACT_TYPES.contains(&token) {
                return Err(format!(
                    "The token “{token}” must only appear before any autofill field names."
                ));
            } else if token.starts_with("section-") {
                return Err("A “section-*” indicator must only appear as the first token in a list of autofill detail tokens.".to_string());
            } else if token == "shipping" || token == "billing" {
                return Err(format!(
                    "The token “{token}” must only appear as either the first token in a list of autofill detail tokens, or, if the first token is a “section-*” indicator, as the second token."
                ));
            }
            if !ALL_FIELD_NAMES.contains(&token) {
                return Err(format!(
                    "The string “{token}” is not a valid autofill field name."
                ));
            }
            if (is_contact_details && !self.allows_contact(token)) || !self.allows(token) {
                return Err(format!(
                    "The autofill field name “{token}” is not allowed in this context."
                ));
            }
        }
        if tokens.len() > 1 {
            if tokens[1] != "webauthn" {
                return Err(
                    "A list of autofill details tokens must not contain more than one autofill field name."
                        .to_string(),
                );
            }
        } else if tokens.is_empty() {
            return Err(
                "A list of autofill details tokens must contain an autofill field name."
                    .to_string(),
            );
        }
        Ok(())
    }
}

impl Html5Datatype for AutocompleteDetails {
    fn name(&self) -> &'static str {
        match self {
            Self::Any => "autocomplete detail tokens (any)",
            Self::Date => "autocomplete detail tokens (date)",
            Self::Email => "autocomplete detail tokens (email)",
            Self::Month => "autocomplete detail tokens (month)",
            Self::Numeric => "autocomplete detail tokens (numeric)",
            Self::Password => "autocomplete detail tokens (password)",
            Self::Tel => "autocomplete detail tokens (tel)",
            Self::Text => "autocomplete detail tokens (text)",
            Self::Url => "autocomplete detail tokens (URL)",
        }
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let trimmed = s.trim_matches(is_whitespace);
        if trimmed.is_empty() {
            return Err(bad(self.name(), "Must not be empty."));
        }
        let tokens: Vec<String> = trimmed
            .split(is_whitespace)
            .filter(|t| !t.is_empty())
            .map(str::to_ascii_lowercase)
            .collect();
        self.check_tokens(&tokens).map_err(|m| bad(self.name(), m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detail(kind: AutocompleteDetails, s: &str) -> Option<String> {
        kind.check(s).err().map(|e| e.segments.concat())
    }

    #[test]
    fn accepts_java_valid_lists() {
        for s in [
            "email",
            " Section-a shipping home TEL webauthn ",
            "section- billing name",
        ] {
            assert_eq!(detail(AutocompleteDetails::Any, s), None, "{s}");
        }
        assert_eq!(detail(AutocompleteDetails::Tel, "work tel"), None);
        assert_eq!(detail(AutocompleteDetails::Text, "home email"), None);
    }

    #[test]
    fn reports_java_messages() {
        let cases = [
            (
                AutocompleteDetails::Tel,
                "tel-national",
                "The autofill field name “tel-national” is not allowed in this context.",
            ),
            (
                AutocompleteDetails::Text,
                "none",
                "The string “none” is not a valid autofill field name.",
            ),
            (
                AutocompleteDetails::Text,
                "street-address",
                "The autofill field name “street-address” is not allowed in this context.",
            ),
            (
                AutocompleteDetails::Any,
                "home email",
                "The autofill field name “email” is not allowed in this context.",
            ),
            (
                AutocompleteDetails::Any,
                "webauthn",
                "The token “webauthn” must not be the only token in a list of autofill detail tokens.",
            ),
            (
                AutocompleteDetails::Any,
                "home",
                "A list of autofill details tokens must contain an autofill field name.",
            ),
            (
                AutocompleteDetails::Any,
                "name email",
                "A list of autofill details tokens must not contain more than one autofill field name.",
            ),
            (
                AutocompleteDetails::Any,
                "name home",
                "The token “home” must only appear before any autofill field names.",
            ),
            (AutocompleteDetails::Any, " \t", "Must not be empty."),
        ];
        for (kind, s, message) in cases {
            assert_eq!(detail(kind, s).as_deref(), Some(message), "{s}");
        }
    }
}
