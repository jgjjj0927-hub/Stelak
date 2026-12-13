use std::process::Command;

pub fn collect() -> String {
    let hostname = std::env::var("COMPUTERNAME").unwrap_or_default();
    let username = std::env::var("USERNAME").unwrap_or_default();
    let os = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);

    let ip = reqwest::blocking::get("https://api.ipify.org")
        .ok().and_then(|r| r.text().ok()).unwrap_or_else(|| "n/a".into());

    let gpu = Command::new("wmic")
        .args(["path", "win32_VideoController", "get", "name"])
        .output().ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    let av = Command::new("wmic")
        .args(["/Namespace:\\\\root\\SecurityCenter2", "path", "AntiVirusProduct", "get", "displayName"])
        .output().ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    format!(
        "=== SYSTEM ===\nhostname: {hostname}\nusername: {username}\nos: {os}\
         \npublic_ip: {ip}\ngpu: {gpu}\nantivirus: {av}\ntime: {}",
        chrono::Local::now().to_rfc3339()
    )
}
