use crate::models::{job::Job, profile::UserProfile};

/// Score de pertinence entre 0.0 et 1.0
pub fn compute_relevance(job: &Job, profile: &UserProfile) -> f64 {
    let mut score = 0.0f64;
    let mut weight_total = 0.0f64;

    // 1. Correspondance mots-clés (poids 40%)
    let keyword_score = keyword_overlap(job, profile);
    score += keyword_score * 0.40;
    weight_total += 0.40;

    // 2. Type de contrat (poids 20%)
    if let Some(ct) = &job.contract_type {
        if !profile.preferred_contract_types.is_empty() {
            let matches = profile.preferred_contract_types.iter()
                .any(|p| ct.to_lowercase().contains(&p.to_lowercase()));
            score += if matches { 0.20 } else { 0.0 };
        } else {
            score += 0.10; // neutre si pas de préférence
        }
    }
    weight_total += 0.20;

    // 3. Localisation / remote (poids 25%)
    let loc_score = location_score(job, profile);
    score += loc_score * 0.25;
    weight_total += 0.25;

    // 4. Salaire (poids 15%)
    let sal_score = salary_score(job, profile);
    score += sal_score * 0.15;
    weight_total += 0.15;

    // Pénalité blacklist entreprise
    if profile.blacklisted_companies.iter().any(|b| {
        job.company.to_lowercase().contains(&b.to_lowercase())
    }) {
        return 0.0;
    }

    // Pénalité mots-clés exclus dans le titre
    if !profile.excluded_keywords.is_empty() {
        let title_lower = job.title.to_lowercase();
        let desc_lower = job.description_raw.as_deref().unwrap_or("").to_lowercase();
        if profile.excluded_keywords.iter().any(|e| {
            title_lower.contains(&e.to_lowercase()) || desc_lower.contains(&e.to_lowercase())
        }) {
            return 0.0;
        }
    }

    // Bonus entreprises cibles
    if profile.target_companies.iter().any(|t| {
        job.company.to_lowercase().contains(&t.to_lowercase())
    }) {
        score = (score + 0.10).min(1.0);
    }

    if weight_total > 0.0 { score / weight_total * weight_total } else { 0.0 }
}

fn keyword_overlap(job: &Job, profile: &UserProfile) -> f64 {
    if profile.job_keywords.is_empty() && profile.target_job_titles.is_empty() {
        return 0.5; // score neutre
    }

    let title_lower = job.title.to_lowercase();
    let desc_lower = job.description_raw.as_deref().unwrap_or("").to_lowercase();
    let job_techs: Vec<String> = job.technologies.iter()
        .map(|t| t.to_lowercase())
        .collect();

    let all_keywords: Vec<String> = profile.job_keywords.iter()
        .chain(profile.target_job_titles.iter())
        .map(|k| k.to_lowercase())
        .collect();

    if all_keywords.is_empty() {
        return 0.5;
    }

    let matches = all_keywords.iter().filter(|kw| {
        title_lower.contains(kw.as_str())
            || desc_lower.contains(kw.as_str())
            || job_techs.iter().any(|t| t.contains(kw.as_str()))
    }).count();

    matches as f64 / all_keywords.len() as f64
}

fn location_score(job: &Job, profile: &UserProfile) -> f64 {
    // Si l'offre est remote
    if job.is_remote {
        return match profile.remote_preference.as_deref() {
            Some("full_remote") | Some("hybrid") | Some("indifferent") => 1.0,
            Some("on_site") => 0.3,
            _ => 0.7,
        };
    }

    // Si l'utilisateur veut du full remote et l'offre n'est pas remote
    if profile.remote_preference.as_deref() == Some("full_remote") {
        return 0.1;
    }

    // Vérifier la correspondance de localisation
    if profile.preferred_locations.is_empty() {
        return 0.7;
    }

    if let Some(job_loc) = &job.location {
        let job_loc_lower = job_loc.to_lowercase();
        let matches = profile.preferred_locations.iter().any(|loc| {
            job_loc_lower.contains(&loc.to_lowercase())
        });
        if matches { 1.0 } else { 0.2 }
    } else {
        0.5
    }
}

fn salary_score(job: &Job, profile: &UserProfile) -> f64 {
    let (user_min, user_max) = match (profile.salary_min, profile.salary_max) {
        (Some(min), Some(max)) => (min, max),
        (Some(min), None) => (min, i32::MAX),
        _ => return 0.7, // neutre si pas de préférence
    };

    let (job_min, job_max) = match (job.salary_min, job.salary_max) {
        (Some(min), Some(max)) => (min, max),
        (Some(min), None) => (min, min + 20_000),
        (None, Some(max)) => (max - 20_000, max),
        _ => return 0.6, // neutre si pas d'info salaire
    };

    // Overlap entre les deux fourchettes
    if job_max < user_min { return 0.1; } // offre sous le minimum
    if job_min > user_max { return 0.5; } // offre au-dessus (pourquoi pas)
    1.0 // overlap
}
