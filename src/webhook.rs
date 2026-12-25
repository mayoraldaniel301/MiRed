//! Webhook de Discord (opcional). La URL se guarda solo en la base local y nunca sale en las copias de seguridad.

use std::time::Duration;

pub fn is_valid_discord_url(url: &str) -> bool {
    let u = url.trim();
    let prefix_ok = u.starts_with("https://discord.com/api/webhooks/")
        || u.starts_with("https://discordapp.com/api/webhooks/")
        || u.starts_with("https://canary.discord.com/api/webhooks/")
        || u.starts_with("https://ptb.discord.com/api/webhooks/");
    prefix_ok && u.len() > "https://discord.com/api/webhooks/".len() + 10 && !u.contains(char::is_whitespace)
}

/// Envía un mensaje a un webhook de Discord. Bloqueante: llamar desde spawn_blocking.
pub fn send_discord(url: &str, content: &str) -> Result<(), String> {
    if !is_valid_discord_url(url) {
        return Err("La URL no parece un webhook de Discord válido (debe empezar por https://discord.com/api/webhooks/…).".to_string());
    }
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(8)).build();
    let text: String = content.chars().take(1900).collect();
    let body = serde_json::json!({ "username": "MiRed", "content": text });
    match agent.post(url.trim()).set("Content-Type", "application/json").send_json(body) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Discord no aceptó el mensaje: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_discord_webhook_urls() {
        assert!(is_valid_discord_url("https://discord.com/api/webhooks/123456789012345678/abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"));
        assert!(is_valid_discord_url("https://discordapp.com/api/webhooks/1234567890/abcdefghijklmnop"));
        assert!(!is_valid_discord_url("https://example.com/api/webhooks/123/abc"));
        assert!(!is_valid_discord_url("http://discord.com/api/webhooks/123/abc"));
        assert!(!is_valid_discord_url(""));
        assert!(!is_valid_discord_url("https://discord.com/api/webhooks/123/abc con espacio"));
    }
}
