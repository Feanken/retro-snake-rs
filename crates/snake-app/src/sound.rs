use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};

pub struct RetroSound {
    pub eat: Option<Sound>,
    pub bonus: Option<Sound>,
    pub power_up: Option<Sound>,
    pub shield_save: Option<Sound>,
    pub turn: Option<Sound>,
    pub game_over: Option<Sound>,
    pub muted: bool,
}

impl RetroSound {
    pub async fn init() -> Self {
        let eat = load_sound_from_bytes(&synth_wav(&[(660.0, 45), (880.0, 65)], 0.22))
            .await
            .ok();
        let bonus = load_sound_from_bytes(&synth_wav(
            &[(523.25, 50), (659.25, 50), (1046.5, 90)],
            0.24,
        ))
        .await
        .ok();
        let power_up = load_sound_from_bytes(&synth_wav(
            &[(440.0, 40), (554.37, 40), (659.25, 45), (880.0, 85)],
            0.23,
        ))
        .await
        .ok();
        let shield_save = load_sound_from_bytes(&synth_wav(
            &[(783.99, 55), (523.25, 55), (987.77, 80)],
            0.25,
        ))
        .await
        .ok();
        let turn = load_sound_from_bytes(&synth_wav(&[(320.0, 14)], 0.08))
            .await
            .ok();
        let game_over = load_sound_from_bytes(&synth_wav(
            &[(440.0, 90), (311.13, 90), (220.0, 130), (146.83, 180)],
            0.25,
        ))
        .await
        .ok();

        Self {
            eat,
            bonus,
            power_up,
            shield_save,
            turn,
            game_over,
            muted: false,
        }
    }

    pub fn play_eat(&self) {
        if !self.muted {
            if let Some(s) = &self.eat {
                play_sound_once(s);
            }
        }
    }

    pub fn play_bonus(&self) {
        if !self.muted {
            if let Some(s) = &self.bonus {
                play_sound_once(s);
            }
        }
    }

    pub fn play_power_up(&self) {
        if !self.muted {
            if let Some(s) = &self.power_up {
                play_sound_once(s);
            }
        }
    }

    pub fn play_shield_save(&self) {
        if !self.muted {
            if let Some(s) = &self.shield_save {
                play_sound_once(s);
            }
        }
    }

    pub fn play_turn(&self) {
        if !self.muted {
            if let Some(s) = &self.turn {
                play_sound_once(s);
            }
        }
    }

    pub fn play_game_over(&self) {
        if !self.muted {
            if let Some(s) = &self.game_over {
                play_sound_once(s);
            }
        }
    }
}

/// Synthesizes a 16-bit mono PCM WAV buffer of square-wave chiptune notes.
fn synth_wav(notes: &[(f32, u32)], volume: f32) -> Vec<u8> {
    let sample_rate: u32 = 22050;
    let mut samples: Vec<i16> = Vec::new();

    for &(freq, ms) in notes {
        let count = ((sample_rate as u64 * ms as u64) / 1000) as usize;
        for i in 0..count {
            let t = i as f32 / sample_rate as f32;
            let env = 1.0 - (i as f32 / count.max(1) as f32) * 0.45;
            let wave = if (t * freq * std::f32::consts::TAU).sin() >= 0.0 {
                1.0
            } else {
                -1.0
            };
            let amp = (wave * env * volume * i16::MAX as f32) as i16;
            samples.push(amp);
        }
    }

    let data_bytes = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav
}
