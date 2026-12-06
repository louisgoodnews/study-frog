//! Tests for semantic distractor extraction and cosine similarity.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use studyfrog_rehearsal::distractor::{
    DistractorCandidate, cosine_similarity, select_semantic_distractors,
};

#[test]
fn test_cosine_similarity_identities() {
    let a = [1.0, 0.0, 0.0];
    let b = [1.0, 0.0, 0.0];
    assert!((cosine_similarity(&a, &b) - 1.0).abs() < 1e-6);

    let orthogonal = [0.0, 1.0, 0.0];
    assert!(cosine_similarity(&a, &orthogonal).abs() < 1e-6);

    let opposite = [-1.0, 0.0, 0.0];
    assert!((cosine_similarity(&a, &opposite) - (-1.0)).abs() < 1e-6);
}

#[test]
fn test_cosine_similarity_edge_cases() {
    assert_eq!(cosine_similarity(&[], &[]), 0.0);
    assert_eq!(cosine_similarity(&[1.0], &[]), 0.0);
    assert_eq!(cosine_similarity(&[1.0, 2.0], &[1.0]), 0.0);
    assert_eq!(cosine_similarity(&[0.0, 0.0], &[0.0, 0.0]), 0.0);
    assert_eq!(cosine_similarity(&[1.0, 0.0], &[0.0, 0.0]), 0.0);
}

#[test]
fn test_select_semantic_distractors_ranking_and_deduplication() {
    let target = [1.0, 0.0, 0.0];
    let candidates = vec![
        DistractorCandidate {
            text: "Close".to_string(),
            embedding: vec![0.9, 0.1, 0.0],
        },
        DistractorCandidate {
            text: "close".to_string(), // case-insensitive duplicate of "Close"
            embedding: vec![0.95, 0.05, 0.0],
        },
        DistractorCandidate {
            text: "Medium".to_string(),
            embedding: vec![0.5, 0.5, 0.0],
        },
        DistractorCandidate {
            text: "Far".to_string(),
            embedding: vec![0.1, 0.9, 0.0],
        },
        DistractorCandidate {
            text: "CLOSE".to_string(), // duplicate
            embedding: vec![0.92, 0.08, 0.0],
        },
    ];

    let distractors = select_semantic_distractors(&target, &candidates, 2);
    assert_eq!(distractors.len(), 2);
    // Highest is "close" (0.95), "Close" and "CLOSE" are excluded as case-insensitive duplicates,
    // next highest is "Medium" (0.5).
    assert_eq!(distractors[0].to_lowercase(), "close");
    assert_eq!(distractors[1], "Medium");
}

#[test]
fn test_select_distractors_empty_or_fewer_than_requested() {
    let target = [1.0, 0.0];
    let empty: Vec<DistractorCandidate> = Vec::new();
    assert!(select_semantic_distractors(&target, &empty, 3).is_empty());

    let candidates = vec![DistractorCandidate {
        text: "OnlyOne".to_string(),
        embedding: vec![0.8, 0.2],
    }];
    let result = select_semantic_distractors(&target, &candidates, 5);
    assert_eq!(result, vec!["OnlyOne"]);
}
