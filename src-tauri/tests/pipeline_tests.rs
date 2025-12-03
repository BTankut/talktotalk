//! Pipeline State Machine Tests

#[cfg(test)]
mod state_transition_tests {
    #[derive(Debug, Clone, PartialEq)]
    enum PipelineState {
        Idle,
        Extracting,
        Transcribing,
        Translating,
        Cloning,
        Syncing,
        Compositing,
        Complete,
        Error,
        Paused,
    }

    impl PipelineState {
        fn can_transition_to(&self, target: &PipelineState) -> bool {
            match (self, target) {
                // Normal flow
                (PipelineState::Idle, PipelineState::Extracting) => true,
                (PipelineState::Extracting, PipelineState::Transcribing) => true,
                (PipelineState::Transcribing, PipelineState::Translating) => true,
                (PipelineState::Translating, PipelineState::Cloning) => true,
                (PipelineState::Cloning, PipelineState::Syncing) => true,
                (PipelineState::Syncing, PipelineState::Compositing) => true,
                (PipelineState::Compositing, PipelineState::Complete) => true,

                // Error transitions (from any state)
                (_, PipelineState::Error) => true,

                // Pause transitions (from processing states)
                (PipelineState::Extracting, PipelineState::Paused) => true,
                (PipelineState::Transcribing, PipelineState::Paused) => true,
                (PipelineState::Translating, PipelineState::Paused) => true,
                (PipelineState::Cloning, PipelineState::Paused) => true,
                (PipelineState::Syncing, PipelineState::Paused) => true,
                (PipelineState::Compositing, PipelineState::Paused) => true,

                // Resume from pause
                (PipelineState::Paused, PipelineState::Extracting) => true,
                (PipelineState::Paused, PipelineState::Transcribing) => true,
                (PipelineState::Paused, PipelineState::Translating) => true,
                (PipelineState::Paused, PipelineState::Cloning) => true,
                (PipelineState::Paused, PipelineState::Syncing) => true,
                (PipelineState::Paused, PipelineState::Compositing) => true,

                // Reset to idle
                (PipelineState::Complete, PipelineState::Idle) => true,
                (PipelineState::Error, PipelineState::Idle) => true,
                (PipelineState::Paused, PipelineState::Idle) => true,

                _ => false,
            }
        }
    }

    #[test]
    fn test_normal_pipeline_flow() {
        let states = vec![
            PipelineState::Idle,
            PipelineState::Extracting,
            PipelineState::Transcribing,
            PipelineState::Translating,
            PipelineState::Cloning,
            PipelineState::Syncing,
            PipelineState::Compositing,
            PipelineState::Complete,
        ];

        for window in states.windows(2) {
            let from = &window[0];
            let to = &window[1];
            assert!(
                from.can_transition_to(to),
                "Should transition from {:?} to {:?}",
                from,
                to
            );
        }
    }

    #[test]
    fn test_error_transitions() {
        let all_states = vec![
            PipelineState::Idle,
            PipelineState::Extracting,
            PipelineState::Transcribing,
            PipelineState::Translating,
            PipelineState::Cloning,
            PipelineState::Syncing,
            PipelineState::Compositing,
        ];

        for state in all_states {
            assert!(
                state.can_transition_to(&PipelineState::Error),
                "Should transition from {:?} to Error",
                state
            );
        }
    }

    #[test]
    fn test_pause_resume() {
        let processing_states = vec![
            PipelineState::Extracting,
            PipelineState::Transcribing,
            PipelineState::Translating,
            PipelineState::Cloning,
            PipelineState::Syncing,
            PipelineState::Compositing,
        ];

        for state in &processing_states {
            assert!(
                state.can_transition_to(&PipelineState::Paused),
                "Should pause from {:?}",
                state
            );
        }

        for state in &processing_states {
            assert!(
                PipelineState::Paused.can_transition_to(state),
                "Should resume to {:?}",
                state
            );
        }
    }

    #[test]
    fn test_invalid_transitions() {
        // Cannot go backwards
        assert!(!PipelineState::Transcribing.can_transition_to(&PipelineState::Extracting));
        assert!(!PipelineState::Complete.can_transition_to(&PipelineState::Transcribing));

        // Cannot start from complete without reset
        assert!(!PipelineState::Complete.can_transition_to(&PipelineState::Extracting));
    }

    #[test]
    fn test_reset_to_idle() {
        assert!(PipelineState::Complete.can_transition_to(&PipelineState::Idle));
        assert!(PipelineState::Error.can_transition_to(&PipelineState::Idle));
        assert!(PipelineState::Paused.can_transition_to(&PipelineState::Idle));
    }
}

#[cfg(test)]
mod progress_tests {
    #[test]
    fn test_progress_calculation() {
        // Total segments: 10
        // Current segment: 5
        // Expected progress: 50%

        let total = 10;
        let current = 5;
        let progress = (current as f64 / total as f64) * 100.0;

        assert!((progress - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_stage_weights() {
        // Each stage has a weight in the overall progress
        let stage_weights = vec![
            ("extracting", 0.1),
            ("transcribing", 0.25),
            ("translating", 0.2),
            ("cloning", 0.25),
            ("syncing", 0.15),
            ("compositing", 0.05),
        ];

        let total_weight: f64 = stage_weights.iter().map(|(_, w)| w).sum();
        assert!((total_weight - 1.0).abs() < 0.01, "Weights should sum to 1.0");
    }

    #[test]
    fn test_overall_progress() {
        let stage_weights = [0.1, 0.25, 0.2, 0.25, 0.15, 0.05];
        let current_stage = 2; // translating
        let stage_progress = 0.5; // 50% through translating

        let completed_stages: f64 = stage_weights[..current_stage].iter().sum();
        let current_stage_contribution = stage_weights[current_stage] * stage_progress;
        let overall_progress = (completed_stages + current_stage_contribution) * 100.0;

        // 0.1 + 0.25 + (0.2 * 0.5) = 0.45 = 45%
        assert!((overall_progress - 45.0).abs() < 0.01);
    }
}

#[cfg(test)]
mod segment_tests {
    #[test]
    fn test_segment_duration() {
        let start_time: f64 = 10.5;
        let end_time: f64 = 15.3;
        let duration = end_time - start_time;

        assert!((duration - 4.8).abs() < 0.001);
    }

    #[test]
    fn test_segment_overlap_detection() {
        struct Segment {
            start: f64,
            end: f64,
        }

        fn segments_overlap(a: &Segment, b: &Segment) -> bool {
            a.start < b.end && b.start < a.end
        }

        let seg1 = Segment { start: 0.0, end: 5.0 };
        let seg2 = Segment { start: 3.0, end: 8.0 };
        let seg3 = Segment { start: 6.0, end: 10.0 };

        assert!(segments_overlap(&seg1, &seg2), "seg1 and seg2 should overlap");
        assert!(!segments_overlap(&seg1, &seg3), "seg1 and seg3 should not overlap");
        assert!(segments_overlap(&seg2, &seg3), "seg2 and seg3 should overlap");
    }

    #[test]
    fn test_segment_merging() {
        struct Segment {
            start: f64,
            end: f64,
            text: String,
        }

        let segments = vec![
            Segment { start: 0.0, end: 2.0, text: "Hello".to_string() },
            Segment { start: 2.0, end: 4.0, text: "world".to_string() },
        ];

        // Merge adjacent segments
        let merged_text: String = segments.iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");

        assert_eq!(merged_text, "Hello world");
    }
}
