use crate::combat_sound::{Voice, samples};
use raylib_sys as r;
use savanna_pride::game::Event;
use std::f32::consts::TAU;

const ROAR: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MusicScene {
    Wild,
    Menu,
    Continue,
    Battle,
    Victory,
}

struct Track {
    scene: MusicScene,
    music: r::Music,
    // The streaming decoder borrows this buffer until UnloadMusicStream.
    _bytes: Vec<u8>,
    volume: f32,
    playing: bool,
}

const SCORES: [(MusicScene, &str); 4] = [
    (MusicScene::Wild, "audio/score-wild.ogg"),
    (MusicScene::Menu, "audio/score-camp.ogg"),
    (MusicScene::Battle, "audio/score-battle.ogg"),
    (MusicScene::Victory, "audio/score-victory.ogg"),
];

struct MusicState {
    scene: MusicScene,
    battle_hold: f32,
}

impl MusicState {
    fn new() -> Self {
        Self {
            scene: MusicScene::Menu,
            battle_hold: 0.,
        }
    }

    fn update(&mut self, dt: f32, on: bool, paused: bool, scene: MusicScene) {
        // Narrative pages keep the current track and freeze the combat phrase hold.
        if scene == MusicScene::Continue && self.scene == MusicScene::Menu {
            self.scene = MusicScene::Wild;
        }
        if !on || matches!(scene, MusicScene::Menu | MusicScene::Victory) {
            self.battle_hold = 0.;
        } else if !paused && scene != MusicScene::Continue {
            if scene == MusicScene::Battle {
                self.battle_hold = 4.;
            } else {
                self.battle_hold = (self.battle_hold - dt.max(0.)).max(0.);
            }
        }
        if scene == MusicScene::Menu || (!paused && scene != MusicScene::Continue) {
            self.scene = if self.battle_hold > 0. {
                MusicScene::Battle
            } else {
                scene
            };
        }
    }
}

/// Embedded music, lion recordings and synthesized action effects.
pub struct Audio {
    sounds: Vec<r::Sound>,
    tracks: Vec<Track>,
    narration: Option<r::Music>,
    narration_key: Option<(usize, usize, bool, u8)>,
    state: MusicState,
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
            tracks: vec![],
            narration: None,
            narration_key: None,
            state: MusicState::new(),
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
            for (scene, name) in SCORES {
                let bytes = crate::assets::read(name);
                let mut music = r::LoadMusicStreamFromMemory(
                    c".ogg".as_ptr(),
                    bytes.as_ptr(),
                    bytes.len() as i32,
                );
                if r::IsMusicValid(music) {
                    music.looping = true;
                    r::SetMusicVolume(music, 0.);
                    a.tracks.push(Track {
                        scene,
                        music,
                        _bytes: bytes,
                        volume: 0.,
                        playing: false,
                    });
                }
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

    pub fn play_story(&mut self, scene: usize, page: usize, zh: bool, variant: u8) {
        if !self.ready {
            return;
        }
        let key = (scene, page, zh, variant);
        if self.narration_key == Some(key) {
            return;
        }
        self.stop_story();
        let bytes = crate::narration_assets::bytes(scene, page, zh, variant).or_else(|| {
            if variant > 0 {
                crate::narration_assets::bytes(scene, page, zh, 0)
            } else {
                None
            }
        });
        let Some(bytes) = bytes else {
            return;
        };
        let mut music = unsafe {
            r::LoadMusicStreamFromMemory(c".ogg".as_ptr(), bytes.as_ptr(), bytes.len() as i32)
        };
        if !unsafe { r::IsMusicValid(music) } {
            return;
        }
        unsafe {
            music.looping = false;
            r::SetMusicVolume(music, 0.65);
            r::PlayMusicStream(music);
        }
        self.narration = Some(music);
        self.narration_key = Some(key);
    }

    pub fn stop_story(&mut self) {
        if let Some(music) = self.narration {
            unsafe {
                r::StopMusicStream(music);
                r::UnloadMusicStream(music);
            }
        }
        self.narration = None;
        self.narration_key = None;
    }
    #[cfg(target_os = "emscripten")]
    pub fn inspection(&self) -> serde_json::Value {
        serde_json::json!({
            "ready": self.ready,
            "scene": format!("{:?}", self.state.scene),
            "tracks": self.tracks.iter().map(|track| serde_json::json!({
                "scene": format!("{:?}", track.scene),
                "playing": track.playing,
                "volume": track.volume,
            })).collect::<Vec<_>>(),
        })
    }
    pub fn update(&mut self, dt: f32, on: bool, paused: bool, scene: MusicScene) {
        if !self.ready {
            return;
        }
        self.state.update(dt, on, paused, scene);
        for track in &mut self.tracks {
            let selected = track.scene == self.state.scene;
            let target = if !on || !selected {
                0.
            } else if paused {
                0.15
            } else if self.state.scene == MusicScene::Battle {
                0.30
            } else {
                0.43
            };
            // Linear 1.8-second crossfades; mute/focus loss is immediate.
            let step = dt.max(0.) * 0.43 / 1.8;
            track.volume = if !on {
                0.
            } else {
                track.volume + (target - track.volume).clamp(-step, step)
            };
            unsafe {
                if track.volume > 0. {
                    r::SetMusicVolume(track.music, track.volume);
                    if !track.playing {
                        r::PlayMusicStream(track.music);
                        track.playing = true;
                    }
                    r::UpdateMusicStream(track.music);
                } else if track.playing {
                    r::SetMusicVolume(track.music, 0.);
                    r::StopMusicStream(track.music);
                    track.playing = false;
                }
            }
        }
        if let Some(music) = self.narration {
            unsafe {
                r::UpdateMusicStream(music);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrative_resumed_from_menu_establishes_gameplay_music() {
        let mut state = MusicState::new();
        state.update(0.05, true, false, MusicScene::Continue);
        assert_eq!(state.scene, MusicScene::Wild);
        state.update(30., true, false, MusicScene::Continue);
        assert_eq!(state.scene, MusicScene::Wild);
    }

    #[test]
    fn battle_phrase_survives_alert_gaps_and_pause() {
        let mut state = MusicState::new();
        state.update(0.05, true, false, MusicScene::Battle);
        state.update(2., true, false, MusicScene::Wild);
        assert_eq!(state.scene, MusicScene::Battle);
        state.update(30., true, true, MusicScene::Wild);
        assert_eq!(state.scene, MusicScene::Battle);
        state.update(2.01, true, false, MusicScene::Wild);
        assert_eq!(state.scene, MusicScene::Wild);
    }

    #[test]
    fn narrative_preserves_current_music_and_combat_hold() {
        let mut state = MusicState::new();
        state.update(0.05, true, false, MusicScene::Wild);
        state.update(30., true, false, MusicScene::Continue);
        assert_eq!(state.scene, MusicScene::Wild);
        state.update(0.05, true, false, MusicScene::Battle);
        state.update(30., true, false, MusicScene::Continue);
        assert_eq!(state.scene, MusicScene::Battle);
        assert_eq!(state.battle_hold, 4.);
        state.update(2., true, false, MusicScene::Wild);
        assert_eq!(state.scene, MusicScene::Battle);
        state.update(2.01, true, false, MusicScene::Wild);
        assert_eq!(state.scene, MusicScene::Wild);
    }

    #[test]
    fn menu_victory_and_mute_clear_combat_hold() {
        let mut state = MusicState::new();
        state.update(0.05, true, false, MusicScene::Battle);
        state.update(0.05, true, false, MusicScene::Victory);
        assert_eq!(state.scene, MusicScene::Victory);
        state.update(0.05, true, false, MusicScene::Battle);
        state.update(0.05, true, false, MusicScene::Menu);
        assert_eq!(state.scene, MusicScene::Menu);
        state.update(0.05, true, false, MusicScene::Battle);
        state.update(0.05, false, false, MusicScene::Wild);
        state.update(0.05, true, false, MusicScene::Wild);
        assert_eq!(state.scene, MusicScene::Wild);
    }

    #[test]
    fn narration_assets_cover_each_scene_page_and_language() {
        for scene in 0..15 {
            for page in 0..4 {
                for zh in [true, false] {
                    let bytes = crate::narration_assets::bytes(scene, page, zh, 0)
                        .expect("embedded narration clip");
                    assert!(bytes.len() > 10_000);
                    for variant in 0..=1 {
                        let Some(bytes) = crate::narration_assets::bytes(scene, page, zh, variant)
                        else {
                            continue;
                        };
                        unsafe {
                            let wave = r::LoadWaveFromMemory(
                                c".ogg".as_ptr(),
                                bytes.as_ptr(),
                                bytes.len() as i32,
                            );
                            assert!(r::IsWaveValid(wave), "{scene}/{page}/{zh}/{variant}");
                            assert_eq!((wave.sampleRate, wave.channels), (22050, 1));
                            assert!(wave.frameCount > 22050);
                            r::UnloadWave(wave);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn all_scene_scores_decode_with_runtime_vorbis_decoder() {
        for (_, name) in SCORES {
            let bytes = crate::assets::read(name);
            unsafe {
                let wave =
                    r::LoadWaveFromMemory(c".ogg".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
                assert!(r::IsWaveValid(wave));
                assert_eq!(wave.sampleRate, 44100);
                assert_eq!(wave.channels, 2);
                assert!(wave.frameCount > 60 * 44100);
                r::UnloadWave(wave);
            }
        }
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        if self.ready {
            self.stop_story();
            unsafe {
                for s in &self.sounds {
                    r::UnloadSound(*s);
                }
                for track in &self.tracks {
                    r::UnloadMusicStream(track.music);
                }
                r::CloseAudioDevice();
            }
        }
    }
}
