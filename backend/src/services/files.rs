use anyhow::{anyhow, Result};
use std::path::PathBuf;
use tokio::fs;
use uuid::Uuid;

pub struct FileStorage {
    base_dir: PathBuf,
}

impl FileStorage {
    pub fn new(upload_dir: &str) -> Self {
        Self {
            base_dir: PathBuf::from(upload_dir),
        }
    }

    pub async fn ensure_dirs(&self) -> Result<()> {
        fs::create_dir_all(&self.base_dir).await?;
        fs::create_dir_all(self.base_dir.join("cvs")).await?;
        fs::create_dir_all(self.base_dir.join("generated")).await?;
        Ok(())
    }

    /// Stocke un CV uploadé et retourne le chemin relatif
    pub async fn store_cv(&self, user_id: Uuid, data: &[u8], ext: &str) -> Result<String> {
        let filename = format!("{}_{}.{}", user_id, Uuid::new_v4(), ext);
        let rel_path = format!("cvs/{}", filename);
        let full_path = self.base_dir.join(&rel_path);

        fs::write(&full_path, data).await
            .map_err(|e| anyhow!("Failed to write CV: {}", e))?;

        Ok(rel_path)
    }

    /// Stocke un document généré (lettre, etc.)
    pub async fn store_generated(&self, name: &str, data: &[u8]) -> Result<String> {
        let rel_path = format!("generated/{}", name);
        let full_path = self.base_dir.join(&rel_path);

        fs::write(&full_path, data).await
            .map_err(|e| anyhow!("Failed to write generated file: {}", e))?;

        Ok(rel_path)
    }

    /// Lit un fichier et retourne ses bytes
    pub async fn read_file(&self, rel_path: &str) -> Result<Vec<u8>> {
        let full_path = self.base_dir.join(rel_path);
        let data = fs::read(&full_path).await
            .map_err(|e| anyhow!("Failed to read file {}: {}", rel_path, e))?;
        Ok(data)
    }

    /// Supprime un fichier
    pub async fn delete_file(&self, rel_path: &str) -> Result<()> {
        let full_path = self.base_dir.join(rel_path);
        if full_path.exists() {
            fs::remove_file(&full_path).await?;
        }
        Ok(())
    }

    pub fn full_path(&self, rel_path: &str) -> PathBuf {
        self.base_dir.join(rel_path)
    }
}
