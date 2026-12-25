//! Notificación en el PC (Windows). En otros sistemas no hace nada: la alerta siempre queda en la app.

#[cfg(windows)]
const TOAST_PS1: &str = r#"$ErrorActionPreference = 'Stop'
[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null
$template = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02)
$texts = $template.GetElementsByTagName('text')
$null = $texts.Item(0).AppendChild($template.CreateTextNode($env:MIRED_TITLE))
$null = $texts.Item(1).AppendChild($template.CreateTextNode($env:MIRED_BODY))
$toast = [Windows.UI.Notifications.ToastNotification]::new($template)
$notifier = [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe')
$notifier.Show($toast)
"#;

/// Muestra una notificación en el PC (toast de Windows). No bloquea.
pub fn notify(title: &str, body: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        let script_path = std::env::temp_dir().join("mired-toast.ps1");
        if std::fs::write(&script_path, TOAST_PS1).is_err() {
            return;
        }
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
            .arg(&script_path)
            .env("MIRED_TITLE", title)
            .env("MIRED_BODY", body)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000);
        let _ = cmd.spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = (title, body);
    }
}
