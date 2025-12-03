//! Audio Processing Tests

#[cfg(test)]
mod extractor_tests {
    use std::path::Path;

    #[test]
    fn test_ffmpeg_availability() {
        use std::process::Command;
        let output = Command::new("ffmpeg")
            .arg("-version")
            .output();

        match output {
            Ok(result) => {
                assert!(result.status.success(), "FFmpeg should be available");
                let version = String::from_utf8_lossy(&result.stdout);
                assert!(version.contains("ffmpeg"), "Output should contain ffmpeg");
            }
            Err(_) => {
                println!("Warning: FFmpeg not available for testing");
            }
        }
    }

    #[test]
    fn test_ffprobe_availability() {
        use std::process::Command;
        let output = Command::new("ffprobe")
            .arg("-version")
            .output();

        match output {
            Ok(result) => {
                assert!(result.status.success(), "FFprobe should be available");
            }
            Err(_) => {
                println!("Warning: FFprobe not available for testing");
            }
        }
    }

    #[test]
    fn test_sample_rate_validation() {
        // Valid sample rates
        assert!(is_valid_sample_rate(16000));
        assert!(is_valid_sample_rate(22050));
        assert!(is_valid_sample_rate(44100));
        assert!(is_valid_sample_rate(48000));

        // Invalid sample rates
        assert!(!is_valid_sample_rate(0));
        assert!(!is_valid_sample_rate(100));
    }

    fn is_valid_sample_rate(rate: u32) -> bool {
        matches!(rate, 8000 | 16000 | 22050 | 44100 | 48000 | 96000)
    }
}

#[cfg(test)]
mod waveform_tests {
    #[test]
    fn test_waveform_bucket_calculation() {
        let total_samples = 1000;
        let num_buckets = 100;
        let samples_per_bucket = total_samples / num_buckets;

        assert_eq!(samples_per_bucket, 10);
    }

    #[test]
    fn test_amplitude_normalization() {
        let samples = vec![0.5f32, -0.5f32, 1.0f32, -1.0f32];
        let max_amp = samples.iter().map(|s| s.abs()).fold(0.0f32, f32::max);

        assert_eq!(max_amp, 1.0);

        let normalized: Vec<f32> = samples.iter().map(|s| s / max_amp).collect();
        assert!(normalized.iter().all(|&s| s >= -1.0 && s <= 1.0));
    }
}

#[cfg(test)]
mod processor_tests {
    #[test]
    fn test_db_to_linear() {
        // 0 dB = 1.0 linear
        let linear = db_to_linear(0.0);
        assert!((linear - 1.0).abs() < 0.001);

        // -6 dB ≈ 0.5 linear
        let linear = db_to_linear(-6.0);
        assert!((linear - 0.5).abs() < 0.05);

        // -20 dB = 0.1 linear
        let linear = db_to_linear(-20.0);
        assert!((linear - 0.1).abs() < 0.01);
    }

    fn db_to_linear(db: f32) -> f32 {
        10.0f32.powf(db / 20.0)
    }

    #[test]
    fn test_linear_to_db() {
        // 1.0 linear = 0 dB
        let db = linear_to_db(1.0);
        assert!((db - 0.0).abs() < 0.001);

        // 0.5 linear ≈ -6 dB
        let db = linear_to_db(0.5);
        assert!((db - (-6.02)).abs() < 0.1);
    }

    fn linear_to_db(linear: f32) -> f32 {
        20.0 * linear.log10()
    }

    #[test]
    fn test_rms_calculation() {
        let samples = vec![1.0f32, -1.0, 1.0, -1.0];
        let rms = calculate_rms(&samples);
        assert!((rms - 1.0).abs() < 0.001);

        let samples = vec![0.5f32, 0.5, 0.5, 0.5];
        let rms = calculate_rms(&samples);
        assert!((rms - 0.5).abs() < 0.001);
    }

    fn calculate_rms(samples: &[f32]) -> f32 {
        let sum_squares: f32 = samples.iter().map(|s| s * s).sum();
        (sum_squares / samples.len() as f32).sqrt()
    }
}
