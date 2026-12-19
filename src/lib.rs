//! rust-doxite-validation.

/// The answer.
pub fn answer() -> u32 {
    42
}

#[cfg(test)]
mod tests {
    #[test]
    fn answer_is_42() {
        assert_eq!(crate::answer(), 42);
    }
}
