use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub data_dir: PathBuf,
    pub database_url: String,
    pub jwt_secret: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let host = std::env::var("BEACON_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = std::env::var("BEACON_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3001);

        let data_dir = PathBuf::from(
            std::env::var("BEACON_DATA_DIR").unwrap_or_else(|_| "./data".to_string()),
        );
        std::fs::create_dir_all(&data_dir)?;

        let db_path = data_dir.join("beacon.db");
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| format!("sqlite://{}?mode=rwc", db_path.display()));

        let jwt_secret = match std::env::var("BEACON_JWT_SECRET") {
            Ok(s) if !s.is_empty() => s,
            _ => {
                // Persist a generated secret in data_dir/.jwt_secret so restarts keep tokens valid
                let secret_file = data_dir.join(".jwt_secret");
                if let Ok(existing) = std::fs::read_to_string(&secret_file) {
                    let trimmed = existing.trim().to_string();
                    if !trimmed.is_empty() {
                        trimmed
                    } else {
                        Self::generate_and_save_secret(&secret_file)?
                    }
                } else {
                    Self::generate_and_save_secret(&secret_file)?
                }
            }
        };

        Ok(Self {
            host,
            port,
            data_dir,
            database_url,
            jwt_secret,
        })
    }

    fn generate_and_save_secret(path: &PathBuf) -> anyhow::Result<String> {
        use rand::Rng;
        let bytes: [u8; 32] = rand::thread_rng().gen();
        let secret: String = bytes.iter().map(|b| format!("{:02x}", b)).collect();
        std::fs::write(path, &secret)?;
        Ok(secret)
    }
}
