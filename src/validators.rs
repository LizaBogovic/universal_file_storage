pub fn validate_email(email: &str) -> bool {
    let email = email.trim();
    let at = email.find('@');
    let dot = email.rfind('.');
    match (at, dot) {
        (Some(a), Some(d)) => a > 0 && d > a + 1 && d < email.len() - 1,
        _ => false,
    }
}

pub fn validate_password(password: &str) -> bool {
    let p = password.trim();
    p.len() >= 8
}

#[cfg(test)]
mod tests {
    use super::{validate_email, validate_password};

    #[test]
    fn validates_email_format() {
        assert!(validate_email("user@example.com"));
        assert!(!validate_email("userexample.com"));
        assert!(!validate_email("user@"));
        assert!(!validate_email("@example.com"));
    }

    #[test]
    fn validates_password_length() {
        assert!(validate_password("long-enough"));
        assert!(!validate_password("short"));
    }
}
