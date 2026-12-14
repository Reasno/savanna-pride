use crate::combat_sound::{Voice, samples};
use raylib_sys as r;
use savanna_pride::game::Event;
use std::f32::consts::TAU;

const ROAR: usize = 3;

/// Embedded music, lion recordings and synthesized action effects.
pub struct Audio {
    sounds: Vec<r::Sound>,
    music: Option<r::Music>,
    volume: f32,
    ready: bool,
    variant: [usize; 2],
}
fn sound(samples: &mut [i16]) -> r::Sound {
    unsafe {
        r::LoadSoundFromWave(r::Wave {
            frameCount: samples.len() as u32,
            sampleRate: 22050,
            sampleSize: 16,
            channels: 1,
            data: samples.as_mut_ptr().cast(),
        })
    }
}
fn recorded_sound(bytes: &[u8]) -> r::Sound {
    unsafe {
        let wave = r::LoadWaveFromMemory(c".wav".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
        let sound = r::LoadSoundFromWave(wave);
        r::UnloadWave(wave);
        sound
    }
}
impl Audio {
    pub fn new() -> Self {
        unsafe {
            r::InitAudioDevice();
        }
        let ready = unsafe { r::IsAudioDeviceReady() };
        let mut a = Self {
            sounds: vec![],
            music: None,
            volume: 0.,
            ready,
            variant: [0; 2],
        };
        if !ready {
            return a;
        }
        let mut rng = 123456789u32;
        for kind in 0..11 {
            let recording: Option<&[u8]> = match kind {
                0 => Some(include_bytes!("../assets/audio/lion-attack-1.wav")),
                9 => Some(include_bytes!("../assets/audio/lion-attack-2.wav")),
                ROAR => Some(include_bytes!("../assets/audio/lion-roar.wav")),
                _ => None,
            };
            if let Some(recording) = recording {
                a.sounds.push(recorded_sound(recording));
                continue;
            }
            let combat = match kind {
                1 | 10 => Some(Voice::Impact),
                2 => Some(Voice::Pain),
                8 => Some(Voice::Threat),
                _ => None,
            };
            if let Some(voice) = combat {
                a.sounds
                    .push(sound(&mut samples(voice, (kind >= 9) as u32)));
                continue;
            }
            let len = if kind == 5 { 15000 } else { 4200 };
            let mut pcm = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f32 / 22050.;
                let f = i as f32 / len as f32;
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let noise = (rng >> 8) as f32 / 16777216. * 2. - 1.;
                let envelope = (t * 80.).min(1.) * (1. - f).powi(2);
                let value = match kind {
                    4 => (TAU * 660. * t).sin() * 0.23 + (TAU * 990. * t).sin() * 0.13,
                    5 => {
                        (TAU * (if f < 0.3 {
                            440.
                        } else if f < 0.6 {
                            550.
                        } else {
                            660.
                        }) * t)
                            .sin()
                            * 0.25
                    }
                    6 => noise * 0.12 + (TAU * 160. * t).sin() * 0.2,
                    _ => (TAU * 540. * t).sin() * 0.17,
                };
                pcm.push((value * envelope * 23000.) as i16);
            }
            a.sounds.push(sound(&mut pcm));
        }
        unsafe {
            let bytes = include_bytes!("../assets/savanna-dawn.ogg");
            let mut music =
                r::LoadMusicStreamFromMemory(c".ogg".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
            if r::IsMusicValid(music) {
                music.looping = true;
                r::SetMusicVolume(music, 0.);
                r::PlayMusicStream(music);
                a.music = Some(music);
            }
        }
        a
    }
    pub fn cue_frame(&mut self, events: &[Event]) {
        let claimed = events.contains(&Event::Claim);
        let roaring = claimed || events.contains(&Event::Roar);
        let mut roar_pending = roaring;
        for &event in events {
            let index = match event {
                Event::Roar | Event::Claim if roar_pending => {
                    roar_pending = false;
                    ROAR
                }
                Event::Roar | Event::Claim => continue,
                Event::Attack if roaring => continue,
                // Declaring a territory can also advance the campaign.
                Event::Quest | Event::Level if claimed => continue,
                Event::Attack | Event::Hit => {
                    let group = usize::from(event == Event::Hit);
                    let sample = group + self.variant[group] * 9;
                    self.variant[group] ^= 1;
                    sample
                }
                Event::Threat => 8,
                Event::Hurt | Event::Defeat => 2,
                Event::Collect | Event::Feed => 4,
                Event::Quest | Event::Level | Event::Discover => 5,
                Event::Jump => 6,
            };
            self.play(index);
        }
    }
    pub fn play(&self, index: usize) {
        if let Some(s) = self.sounds.get(index) {
            unsafe {
                r::PlaySound(*s);
            }
        }
    }
    pub fn update(&mut self, dt: f32, on: bool, paused: bool, combat: bool) {
        if !self.ready {
            return;
        }
        if let Some(music) = self.music {
            let target = if !on {
                0.
            } else if paused {
                0.12
            } else if combat {
                0.32
            } else {
                0.5
            };
            self.volume += (target - self.volume) * (dt * 2.5).min(1.);
            unsafe {
                r::SetMusicVolume(music, self.volume);
                r::UpdateMusicStream(music);
            }
        }
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        if self.ready {
            unsafe {
                for s in &self.sounds {
                    r::UnloadSound(*s);
                }
                if let Some(music) = self.music {
                    r::UnloadMusicStream(music);
                }
                r::CloseAudioDevice();
            }
        }
    }
}
