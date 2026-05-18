use unicode_normalization::UnicodeNormalization;

pub fn normalize_email(email: &str) -> String {
    email.trim().nfc().collect::<String>().to_lowercase()
}

pub fn normalize_cpf(cpf: &str) -> String {
    cpf.chars()
        .filter(|character| character.is_ascii_digit())
        .collect()
}

pub fn normalize_phone(phone: &str) -> String {
    phone
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect()
}

/// Sanitize and validate input for general text fields
pub fn sanitize_input(input: &str) -> String {
    input.trim()
        .chars()
        .filter(|c| {
            !c.is_control() || matches!(c, '\t' | '\n' | '\r')
        })
        .collect()
}

/// Validate length constraints
pub fn validate_length(input: &str, min: usize, max: usize) -> bool {
    let len = input.chars().count();
    len >= min && len <= max
}

/// Check for potentially dangerous patterns (XSS, injection)
pub fn contains_dangerous_patterns(input: &str) -> bool {
    let lower = input.to_lowercase();
    ["<script", "javascript:", "onerror=", "onclick=", "union select", "drop table"]
        .iter()
        .any(|p| lower.contains(p))
}

#[cfg(test)]
mod tests {
    use super::{normalize_cpf, normalize_phone};

    #[test]
    fn cpf_normalized_to_digits() {
        assert_eq!(normalize_cpf(" 123.456.789-00 "), "12345678900");
    }

    #[test]
    fn phone_normalized_to_digits() {
        assert_eq!(normalize_phone(" +55 (11) 99999-0000 "), "5511999990000");
    }
}
