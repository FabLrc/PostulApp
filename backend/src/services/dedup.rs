use sha2::{Digest, Sha256};

/// Calcule un hash de déduplication pour une offre d'emploi.
/// Normalise le titre, l'entreprise et l'URL avant de hasher.
pub fn compute_content_hash(title: &str, company: &str, url: &str) -> String {
    let normalized = format!(
        "{}|{}|{}",
        normalize(title),
        normalize(company),
        normalize(url),
    );

    let mut hasher = Sha256::new();
    hasher.update(normalized.as_bytes());
    hex::encode(hasher.finalize())
}

fn normalize(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '|' || *c == '/')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_job_different_spacing() {
        let h1 = compute_content_hash("Développeur Rust", "Acme Corp", "https://wttj.co/jobs/123");
        let h2 = compute_content_hash("  Développeur Rust  ", "acme corp", "https://wttj.co/jobs/123");
        assert_eq!(h1, h2);
    }

    #[test]
    fn different_jobs_different_hash() {
        let h1 = compute_content_hash("Dev Rust", "Acme", "https://wttj.co/jobs/1");
        let h2 = compute_content_hash("Dev Rust", "Acme", "https://wttj.co/jobs/2");
        assert_ne!(h1, h2);
    }
}
