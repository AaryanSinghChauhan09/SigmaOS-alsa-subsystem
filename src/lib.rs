// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-alsa-subsystem: alsa subsystem component model.
//!
//! Real implementation: subsystems, events, validation, deterministic storage.
//! Replaces the placeholder stub.

pub mod alsa;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modules_exported() {
        let cards = alsa::parse_cards(" 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n");
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].0, 0);
    }
}
