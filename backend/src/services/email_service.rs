#![allow(dead_code)]

use reqwest::Client;
use serde::Serialize;

use crate::config::app_config::AppConfig;
use crate::errors::ApiError;

#[derive(Debug, Serialize)]
struct ResendEmail<'a> {
    from: &'a str,
    to: Vec<&'a str>,
    subject: &'a str,
    html: &'a str,
}

pub struct EmailService {
    client: Client,
    api_key: String,
    from: String,
    from_name: String,
    frontend_url: String,
}

impl EmailService {
    pub fn from_config(config: &AppConfig) -> Self {
        Self::new(
            config.resend_api_key.clone(),
            config.email_from.clone(),
            config.email_from_name.clone(),
            config.frontend_url.clone(),
        )
    }

    pub fn is_enabled(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    pub fn new(api_key: String, from: String, from_name: String, frontend_url: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            from,
            from_name,
            frontend_url,
        }
    }

    async fn send(&self, to: &str, subject: &str, html: &str) -> Result<(), ApiError> {
        if !self.is_enabled() {
            tracing::info!("email delivery skipped because RESEND_API_KEY is not configured");
            return Ok(());
        }

        let from_addr = format!("{} <{}>", self.from_name, self.from);
        let body = ResendEmail {
            from: &from_addr,
            to: vec![to],
            subject,
            html,
        };

        let response = self
            .client
            .post("https://api.resend.com/emails")
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| ApiError::Internal(format!("Email send error: {}", e)))?;

        if !response.status().is_success() {
            let err_body = response.text().await.unwrap_or_default();
            tracing::error!("Resend API error: {}", err_body);
            return Err(ApiError::Internal("Email delivery failed".to_string()));
        }

        Ok(())
    }

    pub async fn send_confirmation(&self, to: &str, token: &str) -> Result<(), ApiError> {
        let confirm_url = format!("{}/auth/confirm?token={}", self.frontend_url, token);
        let html = email_template(
            "Confirme seu email",
            "Obrigado por se cadastrar no JustFans! Clique no botão abaixo para confirmar seu endereço de email.",
            "Confirmar Email",
            &confirm_url,
        );
        self.send(to, "Confirme seu email — JustFans", &html).await
    }

    pub async fn send_password_reset(&self, to: &str, token: &str) -> Result<(), ApiError> {
        let reset_url = format!("{}/auth/reset-password?token={}", self.frontend_url, token);
        let html = email_template(
            "Redefinir senha",
            "Recebemos uma solicitação para redefinir sua senha. Este link expira em 2 horas.",
            "Redefinir Senha",
            &reset_url,
        );
        self.send(to, "Redefinição de senha — JustFans", &html)
            .await
    }

    pub async fn send_new_subscriber(
        &self,
        creator_email: &str,
        subscriber_name: &str,
    ) -> Result<(), ApiError> {
        let html = format!(
            r#"<div style="font-family:sans-serif;max-width:600px;margin:0 auto">
                <h2 style="color:#7C3AED">Novo assinante! 🎉</h2>
                <p><strong>{}</strong> acabou de assinar seu perfil.</p>
                <p>Acesse seu painel para ver seus assinantes.</p>
            </div>"#,
            subscriber_name
        );
        self.send(
            creator_email,
            &format!("{} assinou seu perfil!", subscriber_name),
            &html,
        )
        .await
    }

    pub async fn send_account_locked(&self, to: &str, unlock_token: &str) -> Result<(), ApiError> {
        let unlock_url = format!("{}/auth/unlock?token={}", self.frontend_url, unlock_token);
        let html = email_template(
            "Conta bloqueada",
            "Sua conta foi bloqueada devido a múltiplas tentativas de login. Clique abaixo para desbloquear.",
            "Desbloquear Conta",
            &unlock_url,
        );
        self.send(to, "Conta bloqueada — JustFans", &html).await
    }
}

/// Generic branded email template.
fn email_template(title: &str, message: &str, button_text: &str, button_url: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"></head>
<body style="margin:0;padding:0;background:#0F0F0F;font-family:'Helvetica Neue',Helvetica,Arial,sans-serif">
  <table width="100%" cellpadding="0" cellspacing="0">
    <tr><td align="center" style="padding:40px 20px">
      <table width="600" cellpadding="0" cellspacing="0" style="background:#1A1A1A;border-radius:16px;overflow:hidden">
        <!-- Header -->
        <tr><td style="background:linear-gradient(135deg,#7C3AED,#EC4899);padding:32px;text-align:center">
          <h1 style="margin:0;color:#fff;font-size:28px;font-weight:800;letter-spacing:-0.5px">
            JUST<span style="color:#F9A8D4">FANS</span>
          </h1>
        </td></tr>
        <!-- Body -->
        <tr><td style="padding:40px 48px">
          <h2 style="margin:0 0 16px;color:#F3F4F6;font-size:22px;font-weight:700">{title}</h2>
          <p style="margin:0 0 32px;color:#9CA3AF;font-size:15px;line-height:1.6">{message}</p>
          <a href="{url}" style="display:inline-block;background:linear-gradient(135deg,#7C3AED,#EC4899);color:#fff;text-decoration:none;padding:14px 32px;border-radius:8px;font-weight:700;font-size:15px">
            {btn}
          </a>
        </td></tr>
        <!-- Footer -->
        <tr><td style="padding:24px 48px;border-top:1px solid #2D2D2D;text-align:center">
          <p style="margin:0;color:#6B7280;font-size:12px">
            Se você não solicitou este email, ignore-o com segurança.<br>
            © 2025 JustFans Platform. Todos os direitos reservados.
          </p>
        </td></tr>
      </table>
    </td></tr>
  </table>
</body>
</html>"#,
        title = title,
        message = message,
        url = button_url,
        btn = button_text,
    )
}
