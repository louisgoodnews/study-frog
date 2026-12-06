#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Three bond cards for the contrastive drill tests.

use crate::recall_common::*;

pub fn bonds(label: &str) -> Dir {
    vault(
        label,
        &[
            (
                "bio/ionic.md",
                card(
                    10,
                    "Ionic bond",
                    "What is an ionic bond?",
                    "electrons are transferred",
                ),
            ),
            (
                "bio/covalent.md",
                card(
                    11,
                    "Covalent bond",
                    "What is a covalent bond?",
                    "electrons are shared",
                ),
            ),
            (
                "bio/metal.md",
                card(
                    12,
                    "Metallic bond",
                    "What is a metallic bond?",
                    "a sea of electrons",
                ),
            ),
        ],
    )
}
