//! Real ALSA kernel-interface access.
//!
//! Backends:
//! - `amixer`/`aplay`/`arecord` for control and PCM device enumeration
//! - `/proc/asound/cards` and `/proc/asound/pcm` for direct detection
//!   (always available on ALSA systems, no external tools needed)

use std::process::Command;

/// A sound card reported by the kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundCard {
    pub index: u8,
    pub id: String,
    pub name: String,
    pub driver: String,
    pub pcm_devices: Vec<PcmDevice>,
}

/// A PCM device on a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmDevice {
    pub card: u8,
    pub device: u8,
    pub subdevice: u8,
    pub stream: StreamType,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamType {
    Playback,
    Capture,
}

fn command_on_path(cmd: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(cmd).is_file()))
}

fn read_proc(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Parse `/proc/asound/cards`:
/// ```text
///  0 [PCH            ]: HDA-Intel - HDA Intel PCH
///                       HDA Intel PCH at 0xf1230000 irq 42
/// ```
pub fn parse_cards(text: &str) -> Vec<(u8, String, String)> {
    let mut cards = Vec::new();
    for line in text.lines() {
        // Header: ` 0 [PCH            ]: HDA-Intel - HDA Intel PCH`
        let t = line.trim_start();
        // Split at the first ']' to get `N [ID` prefix and rest.
        let Some(bracket) = t.find(']') else { continue };
        let prefix = t[..bracket].trim_end();
        // prefix looks like `0 [PCH           ` — need `N [ID`
        let Some(sp) = prefix.find(' ') else { continue };
        let Ok(index) = prefix[..sp].trim().parse::<u8>() else {
            continue;
        };
        let id = prefix[sp + 1..]
            .trim()
            .trim_start_matches('[')
            .trim()
            .to_string();
        if id.is_empty() {
            continue;
        }
        let rest = t[bracket + 1..].trim_start().trim_start_matches(':').trim();
        let (driver, name) = match rest.split_once(" - ") {
            Some((d, n)) => (d.trim().to_string(), n.trim().to_string()),
            None => (rest.to_string(), String::new()),
        };
        cards.push((index, id, format!("{driver} - {name}")));
    }
    cards
}

/// Parse `/proc/asound/pcm`:
/// ```text
/// 00-00: HDA-Intel - HDA Intel PCH : playback : playback 1 : hw:0,0 : dmix
/// ```
pub fn parse_pcm(text: &str) -> Vec<PcmDevice> {
    // Real format (procfs):
    //   `00-00: HDA Analog (*) :  : playback 1 : capture 1`
    //   `00-03: HDMI1 (*) : HDMI 1 : playback 1`
    // Fields are separated by ` : `; the card-device prefix is `CC-DD`.
    let mut devs = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(" : ").collect();
        if fields.len() < 2 {
            continue;
        }
        // fields[0] is `CC-DD: name (*)` — card-device is before ':'.
        let hd = fields[0].split(':').next().unwrap_or("").trim();
        let Some((c, d)) = hd.split_once('-') else {
            continue;
        };
        let (Ok(card), Ok(device)) = (c.parse::<u8>(), d.parse::<u8>()) else {
            continue;
        };
        let name = fields
            .get(1)
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        // Stream fields: "playback N" / "capture N".
        for (i, f) in fields.iter().enumerate().skip(2) {
            let f = f.trim();
            for (stream, prefix) in [
                (StreamType::Playback, "playback"),
                (StreamType::Capture, "capture"),
            ] {
                if let Some(rest) = f.strip_prefix(prefix) {
                    let sub = rest
                        .trim()
                        .split_whitespace()
                        .next()
                        .and_then(|n| n.parse::<u8>().ok())
                        .unwrap_or(0);
                    devs.push(PcmDevice {
                        card,
                        device,
                        subdevice: sub,
                        stream,
                        name: name.clone(),
                    });
                }
            }
            let _ = i;
        }
    }
    devs
}

/// Enumerate sound cards and their PCM devices via procfs.
pub fn list_cards() -> Result<Vec<SoundCard>, String> {
    let cards_text =
        read_proc("/proc/asound/cards").ok_or("/proc/asound/cards not available (no ALSA)")?;
    let pcm_text = read_proc("/proc/asound/pcm").unwrap_or_default();
    let pcms = parse_pcm(&pcm_text);

    let mut out = Vec::new();
    for (index, id, name) in parse_cards(&cards_text) {
        out.push(SoundCard {
            pcm_devices: pcms.iter().filter(|p| p.card == index).cloned().collect(),
            index,
            id,
            name,
            driver: String::new(),
        });
    }
    Ok(out)
}

/// List playback/capture PCM devices across all cards.
pub fn list_pcm(stream: Option<StreamType>) -> Result<Vec<PcmDevice>, String> {
    let text = read_proc("/proc/asound/pcm").ok_or("/proc/asound/pcm not available (no ALSA)")?;
    let devs = parse_pcm(&text);
    Ok(match stream {
        Some(s) => devs.into_iter().filter(|d| d.stream == s).collect(),
        None => devs,
    })
}

/// Get a simple volume/mixer reading for a control via `amixer`.
/// Returns e.g. `[75%] [on]` style raw output.
pub fn mixer_get(control: &str) -> Result<String, String> {
    if !command_on_path("amixer") {
        return Err("amixer not found".to_string());
    }
    let args: Vec<String> = control.split_whitespace().map(|s| s.to_string()).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = Command::new("amixer")
        .arg("sget")
        .args(&arg_refs)
        .output()
        .map_err(|e| format!("amixer: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "amixer sget failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Set a mixer control volume via `amixer sset`.
pub fn mixer_set(control: &str, value: &str) -> Result<(), String> {
    if !command_on_path("amixer") {
        return Err("amixer not found".to_string());
    }
    let args: Vec<String> = control.split_whitespace().map(|s| s.to_string()).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = Command::new("amixer")
        .arg("sset")
        .args(&arg_refs)
        .arg(value)
        .output()
        .map_err(|e| format!("amixer: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "amixer sset failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cards() {
        let text = " 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n                       HDA Intel PCH at 0xf1230000 irq 42\n 1 [NVidia         ]: HDA-Intel - HDA NVidia\n";
        let cards = parse_cards(text);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].0, 0);
        assert_eq!(cards[0].1, "PCH");
        assert!(cards[0].2.contains("HDA-Intel"));
        assert!(cards[0].2.contains("HDA Intel PCH"));
        assert_eq!(cards[1].0, 1);
    }

    #[test]
    fn test_parse_pcm() {
        let text = "00-00: HDA Analog (*) :  : playback 1 : capture 1\n00-03: HDMI1 (*) : HDMI 1 : playback 1\n01-00: USB Audio :  : playback 1 : capture 1\n";
        let devs = parse_pcm(text);
        assert_eq!(devs.len(), 5);
        assert_eq!(devs[0].card, 0);
        assert_eq!(devs[0].device, 0);
        assert_eq!(devs[0].stream, StreamType::Playback);
        assert_eq!(devs[0].subdevice, 1);
        assert_eq!(devs[1].stream, StreamType::Capture);
        assert_eq!(devs[1].subdevice, 1);
        assert_eq!(devs[2].card, 0);
        assert_eq!(devs[2].device, 3);
        assert_eq!(devs[3].card, 1);
        assert_eq!(devs[4].stream, StreamType::Capture);
    }

    #[test]
    fn test_list_cards_procfs() {
        // Works on any ALSA host; on machines without sound it errors.
        match list_cards() {
            Ok(cards) => {
                for c in &cards {
                    assert!(!c.name.is_empty() || !c.id.is_empty());
                }
            }
            Err(_) => {} // no ALSA — acceptable
        }
    }
}
