use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::Mutex;

use super::{PipelineError, PipelineProgress, PipelineResult, TranscribedSegment, TranslatedSegment};

/// NLLB (No Language Left Behind) Translation module
/// Supports 200+ languages using ONNX Runtime
pub struct NLLBTranslator {
    models_dir: PathBuf,
    max_tokens: usize,
    is_loaded: Arc<Mutex<bool>>,
}

impl NLLBTranslator {
    /// Create a new NLLBTranslator instance
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            models_dir,
            max_tokens: 512,
            is_loaded: Arc::new(Mutex::new(false)),
        }
    }

    /// Load the NLLB model
    pub fn load_model(&self) -> PipelineResult<()> {
        let model_path = self.models_dir.join("nllb-200-distilled-600M.onnx");

        if !model_path.exists() {
            // Model might not be downloaded yet - that's okay for the pipeline
            tracing::warn!("NLLB model not found at: {}", model_path.display());
        }

        // In production, we would load the ONNX model here
        let mut is_loaded = self.is_loaded.lock();
        *is_loaded = true;

        tracing::info!("NLLB translator initialized");
        Ok(())
    }

    /// Unload the model to free memory
    pub fn unload_model(&self) -> PipelineResult<()> {
        let mut is_loaded = self.is_loaded.lock();
        *is_loaded = false;
        tracing::info!("NLLB model unloaded");
        Ok(())
    }

    /// Translate segments from source to target language
    pub async fn translate<F>(
        &self,
        segments: &[TranscribedSegment],
        source_language: &str,
        target_language: &str,
        progress_callback: Option<F>,
    ) -> PipelineResult<Vec<TranslatedSegment>>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("NLLB model not loaded".to_string()));
        }

        let total_segments = segments.len();
        let mut translated = Vec::with_capacity(total_segments);

        // Convert language codes to NLLB format
        let src_code = Self::to_nllb_code(source_language);
        let tgt_code = Self::to_nllb_code(target_language);

        for (idx, segment) in segments.iter().enumerate() {
            // Report progress
            if let Some(ref callback) = progress_callback {
                callback(PipelineProgress {
                    stage: "translating".to_string(),
                    progress: (idx as f64 / total_segments as f64) * 100.0,
                    current_segment: Some(idx),
                    total_segments: Some(total_segments),
                    message: format!("Translating segment {}/{}", idx + 1, total_segments),
                });
            }

            // Translate segment
            let translated_text = self.translate_text(
                &segment.text,
                &src_code,
                &tgt_code,
            ).await?;

            translated.push(TranslatedSegment {
                index: segment.index,
                start_time: segment.start_time,
                end_time: segment.end_time,
                original_text: segment.text.clone(),
                translated_text,
                target_language: target_language.to_string(),
            });

            // Small delay to simulate processing
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        }

        // Final progress update
        if let Some(callback) = progress_callback {
            callback(PipelineProgress {
                stage: "translating".to_string(),
                progress: 100.0,
                current_segment: Some(total_segments),
                total_segments: Some(total_segments),
                message: format!("Translation complete: {} segments", total_segments),
            });
        }

        Ok(translated)
    }

    /// Translate a single text
    async fn translate_text(
        &self,
        text: &str,
        _source_lang: &str,
        target_lang: &str,
    ) -> PipelineResult<String> {
        // In production, this would:
        // 1. Tokenize input text
        // 2. Add language tokens
        // 3. Run ONNX inference
        // 4. Decode output tokens

        // For now, return placeholder translation
        Ok(format!("[{} - {}]", target_lang.to_uppercase(), text))
    }

    /// Translate with context from surrounding segments
    pub async fn translate_with_context<F>(
        &self,
        segments: &[TranscribedSegment],
        source_language: &str,
        target_language: &str,
        context_window: usize,
        progress_callback: Option<F>,
    ) -> PipelineResult<Vec<TranslatedSegment>>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("NLLB model not loaded".to_string()));
        }

        let total_segments = segments.len();
        let mut translated = Vec::with_capacity(total_segments);

        let src_code = Self::to_nllb_code(source_language);
        let tgt_code = Self::to_nllb_code(target_language);

        for (idx, segment) in segments.iter().enumerate() {
            // Report progress
            if let Some(ref callback) = progress_callback {
                callback(PipelineProgress {
                    stage: "translating".to_string(),
                    progress: (idx as f64 / total_segments as f64) * 100.0,
                    current_segment: Some(idx),
                    total_segments: Some(total_segments),
                    message: format!("Translating segment {}/{} (with context)", idx + 1, total_segments),
                });
            }

            // Build context from surrounding segments
            let context_start = idx.saturating_sub(context_window);
            let context_end = (idx + context_window + 1).min(total_segments);

            let context_texts: Vec<&str> = segments[context_start..context_end]
                .iter()
                .map(|s| s.text.as_str())
                .collect();

            // Translate with context
            let translated_text = self.translate_with_context_text(
                &segment.text,
                &context_texts,
                idx - context_start,
                &src_code,
                &tgt_code,
            ).await?;

            translated.push(TranslatedSegment {
                index: segment.index,
                start_time: segment.start_time,
                end_time: segment.end_time,
                original_text: segment.text.clone(),
                translated_text,
                target_language: target_language.to_string(),
            });

            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        }

        // Final progress update
        if let Some(callback) = progress_callback {
            callback(PipelineProgress {
                stage: "translating".to_string(),
                progress: 100.0,
                current_segment: Some(total_segments),
                total_segments: Some(total_segments),
                message: format!("Contextual translation complete: {} segments", total_segments),
            });
        }

        Ok(translated)
    }

    /// Translate text with surrounding context
    async fn translate_with_context_text(
        &self,
        _text: &str,
        context: &[&str],
        target_idx: usize,
        _source_lang: &str,
        target_lang: &str,
    ) -> PipelineResult<String> {
        // In production, this would concatenate context and translate as a unit
        let target_text = context.get(target_idx).unwrap_or(&"");
        Ok(format!("[{} - {}]", target_lang.to_uppercase(), target_text))
    }

    /// Convert standard language code to NLLB format
    fn to_nllb_code(lang: &str) -> String {
        match lang.to_lowercase().as_str() {
            "en" => "eng_Latn".to_string(),
            "es" => "spa_Latn".to_string(),
            "fr" => "fra_Latn".to_string(),
            "de" => "deu_Latn".to_string(),
            "it" => "ita_Latn".to_string(),
            "pt" => "por_Latn".to_string(),
            "nl" => "nld_Latn".to_string(),
            "pl" => "pol_Latn".to_string(),
            "ru" => "rus_Cyrl".to_string(),
            "zh" => "zho_Hans".to_string(),
            "ja" => "jpn_Jpan".to_string(),
            "ko" => "kor_Hang".to_string(),
            "ar" => "arb_Arab".to_string(),
            "hi" => "hin_Deva".to_string(),
            "tr" => "tur_Latn".to_string(),
            "vi" => "vie_Latn".to_string(),
            "th" => "tha_Thai".to_string(),
            "id" => "ind_Latn".to_string(),
            "uk" => "ukr_Cyrl".to_string(),
            "cs" => "ces_Latn".to_string(),
            _ => format!("{}_Latn", lang),
        }
    }

    /// Get list of supported languages (200+ in full NLLB)
    pub fn supported_languages() -> Vec<(&'static str, &'static str)> {
        vec![
            ("en", "English"),
            ("es", "Spanish"),
            ("fr", "French"),
            ("de", "German"),
            ("it", "Italian"),
            ("pt", "Portuguese"),
            ("nl", "Dutch"),
            ("pl", "Polish"),
            ("ru", "Russian"),
            ("zh", "Chinese (Simplified)"),
            ("ja", "Japanese"),
            ("ko", "Korean"),
            ("ar", "Arabic"),
            ("hi", "Hindi"),
            ("tr", "Turkish"),
            ("vi", "Vietnamese"),
            ("th", "Thai"),
            ("id", "Indonesian"),
            ("uk", "Ukrainian"),
            ("cs", "Czech"),
            ("sv", "Swedish"),
            ("da", "Danish"),
            ("fi", "Finnish"),
            ("no", "Norwegian"),
            ("el", "Greek"),
            ("he", "Hebrew"),
            ("hu", "Hungarian"),
            ("ro", "Romanian"),
            ("bg", "Bulgarian"),
            ("sk", "Slovak"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_translator_creation() {
        let temp = tempdir().unwrap();
        let translator = NLLBTranslator::new(temp.path().to_path_buf());
        assert!(!*translator.is_loaded.lock());
    }

    #[test]
    fn test_nllb_code_conversion() {
        assert_eq!(NLLBTranslator::to_nllb_code("en"), "eng_Latn");
        assert_eq!(NLLBTranslator::to_nllb_code("ja"), "jpn_Jpan");
        assert_eq!(NLLBTranslator::to_nllb_code("ru"), "rus_Cyrl");
    }

    #[test]
    fn test_supported_languages() {
        let languages = NLLBTranslator::supported_languages();
        assert!(!languages.is_empty());
        assert!(languages.len() >= 20);
    }
}
