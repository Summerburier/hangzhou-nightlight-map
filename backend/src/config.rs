use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

/// 服务端运行时配置（通过环境变量、.env.local、.env 注入并保留合理默认值）
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub data_dir: PathBuf,
    pub tiles_dir: PathBuf,
}

/// 纯安全解析 `.env` 文本，支持空行、`#` 注释、`export ` 前缀以及首尾成对单双引号。
pub fn parse_dotenv_str(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").map(str::trim_start).unwrap_or(line);
        let Some((raw_key, raw_val)) = line.split_once('=') else {
            continue;
        };
        let key = raw_key.trim();
        if key.is_empty() {
            continue;
        }
        let val = raw_val.trim();
        let unquoted = if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
            || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
        {
            &val[1..val.len() - 1]
        } else {
            val
        };
        map.insert(key.to_string(), unquoted.to_string());
    }
    map
}

/// 按 `.env` -> `.env.local` 顺序安全加载当前工作目录下的环境配置文件。
fn load_dotenv_layers() -> HashMap<String, String> {
    let mut merged = HashMap::new();
    for filename in [".env", ".env.local"] {
        if let Ok(content) = fs::read_to_string(filename) {
            merged.extend(parse_dotenv_str(&content));
        }
    }
    merged
}

fn resolve_var(dotenv: &HashMap<String, String>, key: &str) -> Option<String> {
    resolve_var_with_process(env::var(key).ok(), dotenv, key)
}

fn resolve_var_with_process(
    process_val: Option<String>,
    dotenv: &HashMap<String, String>,
    key: &str,
) -> Option<String> {
    if let Some(val) = process_val.filter(|v| !v.is_empty()) {
        return Some(val);
    }
    dotenv.get(key).filter(|v| !v.is_empty()).cloned()
}

fn database_key(target: &str) -> &'static str {
    match target.trim() {
        "remote" => "DATABASE_URL",
        "local" => "LOCAL_DATABASE_URL",
        _ => panic!("DB_TARGET must be remote or local"),
    }
}

impl AppConfig {
    pub fn from_env() -> Self {
        let dotenv = load_dotenv_layers();
        let host = resolve_var(&dotenv, "HOST").unwrap_or_else(|| "127.0.0.1".to_string());
        let port = resolve_var(&dotenv, "PORT")
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(3000);
        let target = resolve_var(&dotenv, "DB_TARGET").unwrap_or_else(|| "remote".into());
        let key = database_key(&target);
        let database_url = resolve_var(&dotenv, key)
            .unwrap_or_else(|| panic!("{key} must be set for DB_TARGET={target}"));
        if key == "LOCAL_DATABASE_URL" {
            let (_, address) = database_url.rsplit_once('@').expect("Invalid LOCAL_DATABASE_URL");
            assert!(address.starts_with("127.0.0.1:") || address.starts_with("localhost:") || address.starts_with("[::1]:"),
                "LOCAL_DATABASE_URL must use a loopback address");
        }
        tracing::info!(database_target = %target, "Selected MySQL configuration");
        let data_dir = resolve_var(&dotenv, "DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("data/static/data"));
        let tiles_dir = resolve_var(&dotenv, "TILES_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("data/static/tiles"));
        Self {
            host,
            port,
            database_url,
            data_dir,
            tiles_dir,
        }
    }

    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_database_key() {
        assert_eq!(database_key("local"), "LOCAL_DATABASE_URL");
        assert_eq!(database_key("remote"), "DATABASE_URL");
    }

    #[test]
    #[should_panic(expected = "DB_TARGET")]
    fn rejects_unknown_database_target() {
        database_key("locla");
    }

    #[test]
    fn parses_dotenv_comments_quotes_and_export() {
        let input = r#"
# comment line

HOST=0.0.0.0
export PORT="8080"
DATABASE_URL='mysql://localhost/custom'
EMPTY=
INVALID_LINE
"#;
        let parsed = parse_dotenv_str(input);
        assert_eq!(parsed.get("HOST").map(String::as_str), Some("0.0.0.0"));
        assert_eq!(parsed.get("PORT").map(String::as_str), Some("8080"));
        assert_eq!(
            parsed.get("DATABASE_URL").map(String::as_str),
            Some("mysql://localhost/custom")
        );
        assert_eq!(parsed.get("EMPTY").map(String::as_str), Some(""));
        assert!(!parsed.contains_key("INVALID_LINE"));
    }

    #[test]
    fn process_env_overrides_dotenv_layers() {
        let mut base = parse_dotenv_str("HOST=127.0.0.1\nPORT=3000\nDATA_DIR=base_data\n");
        base.extend(parse_dotenv_str("PORT=3100\n"));

        assert_eq!(
            resolve_var_with_process(Some("0.0.0.0".to_string()), &base, "HOST").as_deref(),
            Some("0.0.0.0")
        );
        assert_eq!(
            resolve_var_with_process(None, &base, "PORT").as_deref(),
            Some("3100")
        );
        assert_eq!(
            resolve_var_with_process(Some(String::new()), &base, "DATA_DIR").as_deref(),
            Some("base_data")
        );
    }
}

pub fn import_token() -> Option<String> {
    resolve_var(&load_dotenv_layers(), "IMPORT_TOKEN")
}
