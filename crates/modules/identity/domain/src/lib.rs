//! Identity domain: pure business rules, no I/O.

use omniflow_kernel::{RuleViolation, UserId};

/// A normalised (trimmed, lowercase) email address.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Email(String);

impl Email {
    pub fn parse(raw: &str) -> Result<Self, RuleViolation> {
        let value = raw.trim().to_lowercase();
        let valid = value.len() <= 254
            && !value.chars().any(char::is_whitespace)
            && matches!(value.split_once('@'), Some((local, domain))
                if !local.is_empty()
                    && !domain.contains('@')
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.'));
        if valid {
            Ok(Self(value))
        } else {
            Err(RuleViolation("Format email tidak valid"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayName(String);

impl DisplayName {
    pub fn parse(raw: &str) -> Result<Self, RuleViolation> {
        let value = raw.trim();
        match value.chars().count() {
            2..=60 => Ok(Self(value.to_owned())),
            _ => Err(RuleViolation("Nama harus 2 sampai 60 karakter")),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Password policy. The plain value only lives long enough to be hashed.
pub fn check_password(plain: &str) -> Result<(), RuleViolation> {
    match plain.chars().count() {
        8..=128 => Ok(()),
        _ => Err(RuleViolation("Kata sandi harus 8 sampai 128 karakter")),
    }
}

#[derive(Clone, Debug)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub name: DisplayName,
    pub password_hash: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_normalised() {
        let email = Email::parse("  Rina.Wijaya@Gmail.com ").unwrap();
        assert_eq!(email.as_str(), "rina.wijaya@gmail.com");
    }

    #[test]
    fn malformed_emails_are_rejected() {
        for raw in [
            "",
            "rina",
            "@gmail.com",
            "rina@",
            "rina@gmail",
            "a b@c.com",
            "a@b@c.com",
        ] {
            assert!(Email::parse(raw).is_err(), "{raw:?} should be rejected");
        }
    }

    #[test]
    fn password_length_is_enforced() {
        assert!(check_password("pendek").is_err());
        assert!(check_password("cukup-panjang").is_ok());
    }
}
