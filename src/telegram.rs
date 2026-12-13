use std::path::Path;
use zip::{ZipWriter, write::FileOptions};
use crate::config::Config;

pub fn zip_dir(src: &Path, dest: &Path) -> anyhow::Result<()> {
    let file = std::fs::File::create(dest)?;
    let mut zip = ZipWriter::new(file);
    let opts = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for entry in walkdir::WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() { continue; }
        let rel = entry.path().strip_prefix(src)?;
        zip.start_file(rel.to_string_lossy(), opts)?;
        std::io::copy(&mut std::fs::File::open(entry.path())?, &mut zip)?;
    }
    zip.finish()?;
    Ok(())
}

/// создаёт/получает топик для HWID и шлёт ZIP
pub fn send_with_topic(cfg: &Config, file: &Path, caption: &str) -> anyhow::Result<()> {
    let topic_id = ensure_topic(cfg)?;
    let size = std::fs::metadata(file)?.len();
    if size <= 49 * 1024 * 1024 {
        send_document(cfg, file, caption, Some(topic_id))?;
    } else {
        // сплит: разбиваем ZIP на части по 45 МБ
        let parts = split_file(file, 45 * 1024 * 1024)?;
        for (i, p) in parts.iter().enumerate() {
            send_document(cfg, p, &format!("{caption}\npart {}/{}", i + 1, parts.len()), Some(topic_id))?;
            std::fs::remove_file(p).ok();
        }
    }
    Ok(())
}

fn ensure_topic(cfg: &Config) -> anyhow::Result<i64> {
    // создаём топик с именем HWID (forum-группа)
    let url = format!(
        "https://api.telegram.org/bot{}/createForumTopic",
        cfg.bot_token
    );
    let resp: serde_json::Value = reqwest::blocking::Client::new()
        .post(&url)
        .form(&[("chat_id", cfg.chat_id.to_string()), ("name", cfg.hwid.clone())])
        .send()?.json()?;
    if let Some(id) = resp["result"]["message_thread_id"].as_i64() {
        return Ok(id);
    }
    // если уже существует — ищем по имени через getForumTopics (Bot API 7.2+)
    let url = format!(
        "https://api.telegram.org/bot{}/getForumTopics?chat_id={}",
        cfg.bot_token, cfg.chat_id
    );
    let resp: serde_json::Value = reqwest::blocking::Client::new()
        .get(&url).send()?.json()?;
    if let Some(topics) = resp["result"]["topics"].as_array() {
        for t in topics {
            if t["name"].as_str() == Some(cfg.hwid.as_str()) {
                if let Some(id) = t["message_thread_id"].as_i64() {
                    return Ok(id);
                }
            }
        }
    }
    Ok(0)
}

pub fn send_document(cfg: &Config, file: &Path, caption: &str, topic: Option<i64>) -> anyhow::Result<()> {
    let url = format!("https://api.telegram.org/bot{}/sendDocument", cfg.bot_token);
    let mut form = reqwest::blocking::multipart::Form::new()
        .text("chat_id", cfg.chat_id.to_string())
        .text("caption", caption.chars().take(1000).collect::<String>())
        .file("document", file)?;
    if let Some(t) = topic {
        if t != 0 {
            form = form.text("message_thread_id", t.to_string());
        }
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()?;
    let resp = client.post(&url).multipart(form).send()?;
    if !resp.status().is_success() {
        anyhow::bail!("telegram: {}", resp.text().unwrap_or_default());
    }
    Ok(())
}

fn split_file(path: &Path, chunk_size: u64) -> anyhow::Result<Vec<std::path::PathBuf>> {
    use std::io::{Read, Write};
    let mut f = std::fs::File::open(path)?;
    let mut parts = vec![];
    let mut idx = 0;
    loop {
        let mut buf = vec![0u8; chunk_size as usize];
        let n = f.read(&mut buf)?;
        if n == 0 { break; }
        let part_path = path.with_extension(format!("part{}", idx));
        let mut pf = std::fs::File::create(&part_path)?;
        pf.write_all(&buf[..n])?;
        parts.push(part_path);
        idx += 1;
        if n < chunk_size as usize { break; }
    }
    Ok(parts)
}
