pub fn greet_message(name: &str) -> String {
    format!("Hello, {}!", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_greets_world() {
        assert_eq!(greet_message("World"), "Hello, World!");
    }

    #[test]
    fn custom_name_greets_correctly() {
        assert_eq!(greet_message("Kaz"), "Hello, Kaz!");
    }
}
