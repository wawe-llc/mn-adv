//! Native port of the studio's kana-only preview timeline. No TTS or audio IO.
#[derive(Clone, Debug, PartialEq)]
pub struct Mora {
    pub vowel: char,
    pub duration: f64,
    pub onset: f64,
}
pub fn vowel(v: char) -> (f64, Option<f64>) {
    match v {
        'i' => (0.5, Some(-0.85)),
        'u' => (0.4, Some(0.9)),
        'e' => (0.62, Some(-0.4)),
        'o' => (0.75, Some(0.6)),
        'n' => (0., None),
        _ => (0.9, Some(0.)),
    }
}
pub fn kana_to_moras(text: &str, mora: f64) -> Vec<Mora> {
    let mut out: Vec<Mora> = Vec::new();
    for mut c in text.chars() {
        if ('ァ'..='ヶ').contains(&c) {
            c = char::from_u32(c as u32 - 0x60).unwrap();
        }
        if let Some(last) = out.last_mut() {
            if "ゃゅょ".contains(c) {
                last.vowel = match c {
                    'ゃ' => 'a',
                    'ゅ' => 'u',
                    _ => 'o',
                };
                continue;
            }
            if c == 'ー' {
                last.duration += mora;
                continue;
            }
        }
        if c == 'っ' || c == 'ん' || "、。，．,.！？!? 　…".contains(c) {
            out.push(Mora {
                vowel: 'n',
                duration: mora
                    * if c == 'っ' {
                        0.8
                    } else if c == 'ん' {
                        1.
                    } else {
                        2.2
                    },
                onset: 1.,
            });
            continue;
        }
        let v = [
            ('a', "あかさたなはまやらわがざだばぱぁ"),
            ('i', "いきしちにひみりぎじぢびぴぃ"),
            ('u', "うくすつぬふむゆるぐずづぶぷぅゔ"),
            ('e', "えけせてねへめれげぜでべぺぇ"),
            ('o', "おこそとのほもよろをごぞどぼぽぉ"),
        ]
        .iter()
        .find(|(_, chars)| chars.contains(c))
        .map(|x| x.0);
        if let Some(v) = v {
            out.push(Mora {
                vowel: v,
                duration: mora,
                onset: if "まみむめもばびぶべぼぱぴぷぺぽ".contains(c) {
                    0.05
                } else if "あいうえおぁぃぅぇぉ".contains(c) {
                    1.
                } else {
                    0.45
                },
            });
        }
    }
    out
}
pub fn sample(moras: &[Mora], t: f64) -> Option<(f64, Option<f64>)> {
    let mut start = 0.;
    for m in moras {
        if t < start + m.duration {
            let x = (t - start) / m.duration;
            let (open, form) = vowel(m.vowel);
            let k = if x < 0.35 {
                m.onset + (1. - m.onset) * (x / 0.35)
            } else {
                1.
            };
            return Some((open * k, form));
        }
        start += m.duration;
    }
    None
}
#[derive(Default)]
pub struct LipSync {
    hold: Option<char>,
    timeline: Vec<Mora>,
    time: f64,
    duration: f64,
    looped: bool,
    open: f64,
    form: f64,
}
impl LipSync {
    pub fn hold(&mut self, v: char) {
        self.timeline.clear();
        self.hold = Some(v);
    }
    pub fn speak(&mut self, text: &str, speed: f64, looped: bool) {
        let speed = if speed.is_finite() {
            speed.clamp(4., 12.)
        } else {
            7.
        };
        self.timeline = kana_to_moras(text, 1. / speed);
        self.duration = self.timeline.iter().map(|m| m.duration).sum();
        self.time = 0.;
        self.hold = None;
        self.looped = looped;
    }
    pub fn stop(&mut self) {
        *self = Self::default();
    }
    pub fn update(&mut self, dt: f64) -> Option<(f64, f64)> {
        let target = if let Some(v) = self.hold {
            Some(vowel(v))
        } else if !self.timeline.is_empty() {
            self.time += dt;
            if self.looped && self.duration > 0. {
                self.time %= self.duration
            }
            sample(&self.timeline, self.time)
        } else {
            None
        };
        if let Some((open, form)) = target {
            let k = 1. - (-dt * if open > self.open { 30. } else { 22. }).exp();
            self.open += (open - self.open) * k;
            if let Some(f) = form {
                self.form = f;
            }
            Some((self.open, self.form))
        } else if self.open > 0.01 {
            self.timeline.clear();
            self.open *= 0.6;
            Some((self.open, self.form))
        } else {
            self.timeline.clear();
            None
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kana_normalizes_and_keeps_previous_vowel_for_long_sound() {
        let m = kana_to_moras("キャー、まっ！", 0.1);
        assert_eq!(m.len(), 5);
        assert_eq!(m[0].vowel, 'a');
        assert!((m[0].duration - 0.2).abs() < 1e-9);
        assert_eq!(m[2].onset, 0.05);
        assert_eq!(m[3].vowel, 'n');
    }
    #[test]
    fn unsupported_kanji_is_not_invented() {
        assert!(kana_to_moras("蒙古", 0.1).is_empty());
    }
    #[test]
    fn closed_mouth_retains_form() {
        let mut l = LipSync::default();
        l.hold('i');
        for _ in 0..30 {
            l.update(1. / 60.);
        }
        l.hold('n');
        let (x, f) = l.update(1. / 60.).unwrap();
        assert!(x < 0.5);
        assert_eq!(f, -0.85);
    }
}
