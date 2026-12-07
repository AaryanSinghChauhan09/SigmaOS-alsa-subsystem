// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-alsa-subsystem: alsa subsystem component model.
//!
//! ALSA sound subsystem: card/PCM enumeration and mixer control
//! via aplay/arecord/amixer (see alsa.rs).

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
