pub fn receipt(name: &str, email: &str, message: &str) -> String {
    let name = name.trim();
    if name.is_empty() || !valid_email(email.trim()) || message.trim().is_empty() {
        return "Enter your name, a valid email, and a message.".into();
    }

    format!("Thanks, {name}. Your message was received by this demo.")
}

fn valid_email(email: &str) -> bool {
    email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && !domain.is_empty() && !domain.contains('@')
    }) && !email.chars().any(char::is_whitespace)
}
