//! The bench's voice: a small additive synth rendered to PCM, played through
//! rodio on native targets.
//!
//! The display is exact (`Z[ζ₁₂]`); the sound is real (`2^(k/12)`). Nothing in
//! the analysis depends on this file: the pitch of MIDI note `m` is
//! `440·2^((m−69)/12)`, the equal-tempered frequency ratio the drift of
//! `docs/music-theory.md` keeps out of the cyclotomic ring. If no audio device
//! is available, [`Audio::start`] returns a silent handle and the bench still
//! runs.

use super::score::{StepSound, Voice};

/// The synth's sample rate.
pub const SAMPLE_RATE: u32 = 44_100;
const CHANNELS: usize = 2;

/// The equal-tempered frequency of a MIDI note.
pub fn frequency(midi: u8) -> f32 {
    440.0 * 2.0_f32.powf((midi as f32 - 69.0) / 12.0)
}

/// Render one column to interleaved stereo PCM.
///
/// Written columns are a warm plucked voice; CA columns are a brighter bell
/// arpeggio on the notes that are born, over a low bass on the lowest active
/// pitch class. The buffer is exactly `seconds` long, with attack/release
/// envelopes at both ends, so successive steps do not click.
pub fn render_step(sound: &StepSound, seconds: f32) -> Vec<f32> {
    let seconds = seconds.max(0.05);
    let frames = (seconds * SAMPLE_RATE as f32).ceil() as usize;
    let mut pcm = vec![0.0f32; frames * CHANNELS];

    let note_count = sound.notes.len().max(1);
    for (index, &midi) in sound.notes.iter().enumerate() {
        let delay = match sound.voice {
            Voice::Written => {
                if sound.notes.len() > 1 {
                    0.040 * index as f32
                } else {
                    0.0
                }
            }
            Voice::Evolved => 0.055 * index as f32,
        };
        let pan = match sound.voice {
            Voice::Written => {
                if sound.notes.len() > 1 {
                    -0.35 + 0.70 * index as f32 / (note_count - 1).max(1) as f32
                } else {
                    0.0
                }
            }
            Voice::Evolved => -0.30 + 0.60 * index as f32 / (note_count - 1).max(1) as f32,
        };
        let amplitude = match sound.voice {
            Voice::Written => {
                if sound.notes.len() > 1 {
                    0.13
                } else {
                    0.20
                }
            }
            Voice::Evolved => 0.115,
        };
        add_note(
            &mut pcm,
            frames,
            frequency(midi),
            delay,
            amplitude,
            pan,
            match sound.voice {
                Voice::Written => Timbre {
                    partials: [1.0, 0.32, 0.13],
                    decay: 2.2,
                    attack: 0.010,
                    release: 0.16,
                },
                Voice::Evolved => Timbre {
                    partials: [1.0, 0.42, 0.20],
                    decay: 3.4,
                    attack: 0.006,
                    release: 0.13,
                },
            },
        );
    }

    if let Some(bass) = sound.bass {
        add_note(
            &mut pcm,
            frames,
            frequency(bass),
            0.0,
            0.105,
            0.0,
            Timbre {
                partials: [1.0, 0.22, 0.0],
                decay: 1.3,
                attack: 0.014,
                release: 0.22,
            },
        );
    }

    // A gentle ceiling instead of a hard clip; the mix should stay below it.
    for sample in &mut pcm {
        *sample = sample.clamp(-0.92, 0.92);
    }
    pcm
}

struct Timbre {
    partials: [f32; 3],
    decay: f32,
    attack: f32,
    release: f32,
}

#[allow(clippy::too_many_arguments)]
fn add_note(
    pcm: &mut [f32],
    frames: usize,
    frequency: f32,
    delay: f32,
    amplitude: f32,
    pan: f32,
    timbre: Timbre,
) {
    let start = (delay * SAMPLE_RATE as f32) as usize;
    if start >= frames {
        return;
    }
    let duration = frames as f32 / SAMPLE_RATE as f32;
    let release = timbre.release.min((duration - delay).max(0.02) * 0.6);
    // Constant-power pan, normalised to centre.
    let left = ((1.0 - pan) * 0.5).sqrt();
    let right = ((1.0 + pan) * 0.5).sqrt();
    let mut phase = 0.0f32;
    let step = std::f32::consts::TAU * frequency / SAMPLE_RATE as f32;

    for i in start..frames {
        let t = (i - start) as f32 / SAMPLE_RATE as f32;
        if t > duration - delay {
            break;
        }
        phase += step;
        let attack = (t / timbre.attack).clamp(0.0, 1.0);
        let tail = ((duration - delay - t) / release).clamp(0.0, 1.0);
        let envelope = attack * tail * (-timbre.decay * t).exp();
        let value = amplitude
            * envelope
            * (timbre.partials[0] * phase.sin()
                + timbre.partials[1] * (2.0 * phase).sin()
                + timbre.partials[2] * (3.0 * phase).sin());
        pcm[i * CHANNELS] += value * left;
        pcm[i * CHANNELS + 1] += value * right;
    }
}

// ---------------------------------------------------------------------------
// Native output: one background thread owns the rodio stream and mixer.
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::num::NonZero;
    use std::sync::mpsc::{self, Sender};
    use std::thread;
    use std::time::Duration;

    enum Command {
        Step(StepSound, f32),
    }

    /// A handle to the audio thread; dropping it closes the device.
    pub struct Audio {
        tx: Option<Sender<Command>>,
        available: bool,
    }

    impl Audio {
        /// Start the synth thread and open the default output device. A
        /// missing device is not an error: the handle is silent and the
        /// bench reports it.
        pub fn start() -> Self {
            let (tx, rx) = mpsc::channel::<Command>();
            let (ready_tx, ready_rx) = mpsc::channel::<bool>();
            let spawned = thread::Builder::new()
                .name("maph-music-audio".into())
                .spawn(move || {
                    let sink = match rodio::DeviceSinkBuilder::open_default_sink() {
                        Ok(sink) => {
                            let _ = ready_tx.send(true);
                            sink
                        }
                        Err(_) => {
                            let _ = ready_tx.send(false);
                            return;
                        }
                    };
                    while let Ok(Command::Step(sound, seconds)) = rx.recv() {
                        let pcm = render_step(&sound, seconds);
                        sink.mixer().add(rodio::buffer::SamplesBuffer::new(
                            NonZero::new(CHANNELS as u16).expect("two channels"),
                            NonZero::new(SAMPLE_RATE).expect("a sample rate"),
                            pcm,
                        ));
                    }
                });
            let available = spawned.is_ok()
                && ready_rx
                    .recv_timeout(Duration::from_millis(1200))
                    .unwrap_or(false);
            Self {
                tx: Some(tx),
                available,
            }
        }

        /// No device, no thread: the bench still runs.
        pub fn silent() -> Self {
            Self {
                tx: None,
                available: false,
            }
        }

        /// Did the output device open?
        pub fn available(&self) -> bool {
            self.available
        }

        /// Send one column to the synth if there is something to hear.
        pub fn play(&self, sound: &StepSound, seconds: f32) {
            if sound.notes.is_empty() && sound.bass.is_none() {
                return;
            }
            if let Some(tx) = &self.tx {
                let _ = tx.send(Command::Step(sound.clone(), seconds));
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod native {
    use super::*;

    /// The browser build is silent; the same scene runs visually.
    pub struct Audio;

    impl Audio {
        pub fn start() -> Self {
            Self
        }
        pub fn silent() -> Self {
            Self
        }
        pub fn available(&self) -> bool {
            false
        }
        pub fn play(&self, _sound: &StepSound, _seconds: f32) {}
    }
}

pub use native::Audio;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fifth_is_the_equal_tempered_ratio() {
        // A4 = 69 = 440 Hz; E5 = 76, a perfect fifth above.
        assert!((frequency(69) - 440.0).abs() < 1e-3);
        // 2^(7/12) is the tempered fifth; the audio layer is deliberately real.
        let fifth = frequency(76) / frequency(69);
        assert!((fifth - 2.0f32.powf(7.0 / 12.0)).abs() < 1e-5);
    }

    #[test]
    fn a_step_renders_an_enveloped_stereo_buffer() {
        let sound = StepSound {
            notes: vec![64],
            bass: None,
            voice: Voice::Written,
        };
        let pcm = render_step(&sound, 0.25);
        assert_eq!(pcm.len(), (0.25 * SAMPLE_RATE as f32).ceil() as usize * 2);
        let peak = pcm.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
        assert!(peak > 0.01, "the step was silent");
        assert!(peak < 0.92, "the step clipped: {peak}");
        // The envelope starts and ends near zero (no click at the boundaries).
        assert!(pcm[0].abs() < 0.01);
        assert!(pcm[pcm.len() - 1].abs() < 0.02);
        let energy: f32 = pcm.iter().map(|v| v * v).sum();
        assert!(energy > 0.0);
    }

    #[test]
    fn an_empty_step_is_silence() {
        let sound = StepSound {
            notes: Vec::new(),
            bass: None,
            voice: Voice::Evolved,
        };
        assert!(render_step(&sound, 0.2).iter().all(|&v| v == 0.0));
    }

    #[test]
    fn the_bass_and_born_voices_both_speak() {
        let sound = StepSound {
            notes: vec![75, 78, 83],
            bass: Some(48),
            voice: Voice::Evolved,
        };
        let pcm = render_step(&sound, 0.4);
        let peak = pcm.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
        assert!(peak > 0.02 && peak < 0.92, "peak {peak}");
        // Stereo: the arpeggio is panned, so the channels are not identical.
        let differs = pcm
            .chunks_exact(2)
            .any(|pair| (pair[0] - pair[1]).abs() > 1e-4);
        assert!(differs, "the stereo pan did not happen");
    }
}
