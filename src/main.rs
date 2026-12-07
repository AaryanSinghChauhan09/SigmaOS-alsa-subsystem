//! SigmaOS-alsa-subsystem — ALSA CLI.
//!
//! Commands:
//!   cards            list sound cards (aplay -l)
//!   pcm [playback|capture]   list PCM devices (arecord/aplay -l)
//!   get <control>    amixer get value
//!   set <control> <value>    amixer set value
//!
//! Env: SIGMAOS_APLAY, SIGMAOS_AREC, SIGMAOS_AMIXER.

use std::process::ExitCode;

use alsa_subsystem::alsa::{self, StreamType};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-alsa-subsystem: {msg}");
    ExitCode::from(1)
}

fn usage() -> ExitCode {
    eprintln!("usage: sigmaos-alsa-subsystem <cards|pcm|get|set> ...");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        return usage();
    };
    match cmd.as_str() {
        "cards" => match alsa::list_cards() {
            Ok(cards) => {
                for c in cards {
                    println!("card {}: {} [{}]", c.index, c.name, c.driver);
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        "pcm" => {
            let stream = match args.get(1).map(String::as_str) {
                Some("capture") => Some(StreamType::Capture),
                Some("playback") => Some(StreamType::Playback),
                Some(_) => return usage(),
                None => None,
            };
            match alsa::list_pcm(stream) {
                Ok(devs) => {
                    for d in devs {
                        println!(
                            "card {} device {} sub {}: {} [{:?}]",
                            d.card, d.device, d.subdevice, d.name, d.stream
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "get" => {
            let Some(c) = args.get(1) else { return usage() };
            match alsa::mixer_get(c) {
                Ok(v) => {
                    println!("{v}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "set" => {
            let (Some(c), Some(v)) = (args.get(1), args.get(2)) else {
                return usage();
            };
            match alsa::mixer_set(c, v) {
                Ok(()) => {
                    println!("set {c} = {v}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        _ => usage(),
    }
}
