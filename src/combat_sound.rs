use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub enum Voice {
    Breath,
    Impact,
    Pain,
    Threat,
}

/// Original mono effects, synthesized once at startup. Harmonics above
/// the bass fundamental keep the two growls audible on small speakers.
pub fn samples(voice: Voice, variant: u32) -> Vec<i16> {
    let duration = match voice {
        Voice::Breath => 0.14,
        Voice::Impact => 0.18,
        Voice::Pain => 0.31,
        Voice::Threat => 0.36,
    };
    let n = (22050. * duration) as usize;
    let mut seed = 19357 + variant * 8731;
    let mut low = 0.;
    let mut mid = 0.;
    let mut phase = 0.;
    (0..n)
        .map(|i| {
            let t = i as f32 / 22050.;
            let u = i as f32 / (n - 1) as f32;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = (seed >> 8) as f32 / 8388608. - 1.;
            mid += 0.52 * (noise - mid);
            low += 0.085 * (mid - low);
            let air = mid - low;
            let freq = match voice {
                Voice::Breath => 118. - 40. * u,
                Voice::Impact => 94. + 125. * (-36. * t).exp(),
                Voice::Pain => 95. + 88. * (1. - u).powi(2),
                Voice::Threat => 89. + 37. * u + 5. * (TAU * 13. * t).sin(),
            };
            phase += TAU * freq * (1. + 0.055 * variant as f32) / 22050.;
            let body = phase.sin() + 0.55 * (2. * phase).sin() + 0.27 * (3. * phase).sin();
            let value = match voice {
                Voice::Breath => (air * 0.23 + low * 0.48 + body * 0.13) * (t * 65.).min(1.),
                Voice::Impact => body * 0.34 + mid * 0.58 * (-55. * t).exp() + low * 0.40,
                Voice::Pain => (body * 0.37 + low * 0.7) * (0.84 + 0.16 * (TAU * 24. * t).sin()),
                Voice::Threat => {
                    (body * 0.33 + low * 0.9)
                        * (t * 11.).min(1.)
                        * (0.78 + 0.22 * (TAU * 19. * t).sin())
                }
            };
            (value * (t * 450.).min(1.) * (1. - u).powi(2) * 28000.) as i16
        })
        .collect()
}
