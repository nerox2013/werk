//! Gemini diagnostic module — concise French analysis for any Werk item.

use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiRequest {
    pub module: String,
    pub item_name: String,
    pub technical_context: String,
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiDiagnosis {
    pub role: String,
    pub recommendation: String,
    pub risk_level: String,
    pub source: String,
}

fn fallback_local_diagnosis(req: &GeminiRequest) -> GeminiDiagnosis {
    let lower = format!("{} {}", req.item_name, req.technical_context).to_lowercase();
    if lower.contains("code 28") || lower.contains("manquant") || lower.contains("error") {
        return GeminiDiagnosis {
            role: format!("{} est un composant matériel sans pilote opérationnel.", req.item_name),
            recommendation: "Installer le pilote officiel constructeur (sauvegarde .inf automatique avant opération).".into(),
            risk_level: "Élevé".into(),
            source: "Analyse locale (ajoutez une clé API Gemini dans Paramètres)".into(),
        };
    }
    if lower.contains("nahimic") || lower.contains("telemetry") || lower.contains("onedrive") || lower.contains("discord") {
        return GeminiDiagnosis {
            role: format!("{} est un service/programme tiers non critique pour Windows.", req.item_name),
            recommendation: "Peut être désactivé au démarrage sans risque pour alléger le boot.".into(),
            risk_level: "Faible".into(),
            source: "Analyse locale (ajoutez une clé API Gemini dans Paramètres)".into(),
        };
    }
    if lower.contains("3389") || lower.contains("445") {
        return GeminiDiagnosis {
            role: format!("{} expose un service réseau Windows sur toutes les interfaces.", req.item_name),
            recommendation: "Vérifiez que le pare-feu Windows bloque l'accès depuis les réseaux publics.".into(),
            risk_level: "Moyen".into(),
            source: "Analyse locale (ajoutez une clé API Gemini dans Paramètres)".into(),
        };
    }
    GeminiDiagnosis {
        role: format!("{} appartient au module {}.", req.item_name, req.module),
        recommendation: "État nominal observé. Conservez une sauvegarde avant toute modification.".into(),
        risk_level: "Faible".into(),
        source: "Analyse locale (ajoutez une clé API Gemini dans Paramètres)".into(),
    }
}

pub async fn analyze_item(req: GeminiRequest) -> Result<GeminiDiagnosis, String> {
    let key = req.api_key.trim();
    if key.is_empty() {
        return Ok(fallback_local_diagnosis(&req));
    }

    let model = match req.model.trim() {
        "gemini-2.5-flash" | "gemini-3.5-flash-lite" => req.model.trim(),
        _ => "gemini-2.5-flash",
    };

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent?key={key}"
    );

    let prompt = format!(
        "Tu es un ingénieur système Windows senior. Réponds UNIQUEMENT en JSON compact avec les clés exactes \
         \"role\", \"recommendation\", \"risk_level\" (Faible|Moyen|Élevé), en français concis (2 phrases max par champ, sans markdown).\n\
         Module: {}\nÉlément: {}\nContexte technique: {}",
        req.module, req.item_name, req.technical_context
    );

    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generationConfig": {
            "temperature": 0.2,
            "responseMimeType": "application/json"
        }
    });

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Erreur client HTTP: {e}"))?;

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Erreur réseau Gemini: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("API Gemini HTTP {}", resp.status()));
    }

    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Réponse JSON Gemini invalide: {e}"))?;

    let text = val["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| "Réponse Gemini vide.".to_string())?;

    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(text) {
        return Ok(GeminiDiagnosis {
            role: parsed["role"]
                .as_str()
                .unwrap_or("Composant système analysé.")
                .to_string(),
            recommendation: parsed["recommendation"]
                .as_str()
                .unwrap_or(text)
                .to_string(),
            risk_level: parsed["risk_level"]
                .as_str()
                .unwrap_or("Faible")
                .to_string(),
            source: format!("Gemini ({model})"),
        });
    }

    Ok(GeminiDiagnosis {
        role: format!("Diagnostic pour {}", req.item_name),
        recommendation: text.trim().to_string(),
        risk_level: "Faible".into(),
        source: format!("Gemini ({model})"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn empty_key_returns_local_fallback() {
        let diag = analyze_item(GeminiRequest {
            module: "drivr".into(),
            item_name: "AMD SMBus".into(),
            technical_context: "Code 28 manquant".into(),
            api_key: "".into(),
            model: "gemini-2.5-flash".into(),
        })
        .await
        .expect("fallback should succeed");
        assert_eq!(diag.risk_level, "Élevé");
    }
}
