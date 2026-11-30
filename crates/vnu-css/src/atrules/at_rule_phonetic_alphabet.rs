//! `org.w3c.css.atrules.css.AtRulePhoneticAlphabet`.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct AtRulePhoneticAlphabet {
    pub alphabet: String,
}

impl Default for AtRulePhoneticAlphabet {
    fn default() -> AtRulePhoneticAlphabet {
        AtRulePhoneticAlphabet {
            alphabet: "ipa".to_string(),
        }
    }
}

impl AtRulePhoneticAlphabet {
    pub fn new() -> AtRulePhoneticAlphabet {
        AtRulePhoneticAlphabet::default()
    }

    /// `addAlphabet(alphabet, ac)`: replaces the default `ipa`.
    pub fn add_alphabet(&mut self, alphabet: &str) {
        self.alphabet = alphabet.to_string();
    }
}

impl fmt::Display for AtRulePhoneticAlphabet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@phonetic-alphabet {}", self.alphabet)
    }
}
