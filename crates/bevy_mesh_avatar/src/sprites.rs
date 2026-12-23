use crate::rig::*;
pub struct SpriteState {
    eyes: [EyeState; 2],
    last: Option<&'static str>,
}
struct EyeState {
    cur: &'static str,
    prev: &'static str,
    t: f64,
}
impl Default for SpriteState {
    fn default() -> Self {
        Self {
            eyes: std::array::from_fn(|_| EyeState {
                cur: "open",
                prev: "open",
                t: 1.,
            }),
            last: None,
        }
    }
}
#[derive(Default, Clone, Copy)]
pub struct Placement {
    pub alpha: f64,
    pub squash: f64,
    pub width: f64,
}
impl SpriteState {
    pub fn update(
        &mut self,
        p: &Parameters,
        dt: f64,
    ) -> (std::collections::HashMap<String, Placement>, [bool; 2]) {
        let mut layers = std::collections::HashMap::new();
        let mut covered = [false; 2];
        for (i, (open, smile)) in [
            (p.eye_r_open, p.eye_smile),
            (p.eye_l_open, p.eye_smile_l.unwrap_or(p.eye_smile)),
        ]
        .into_iter()
        .enumerate()
        {
            let st = &mut self.eyes[i];
            let want = if open >= 0.75 {
                "open"
            } else if open < 0.3 {
                if smile >= 0.5 {
                    "eyes_smile"
                } else {
                    "eyes_closed"
                }
            } else {
                "eyes_half"
            };
            if want != st.cur {
                st.prev = st.cur;
                st.cur = want;
                st.t = 0.
            }
            st.t = (st.t + dt / 0.06).min(1.);
            let k = smooth(0., 1., st.t);
            let mut show = |name: &str, alpha: f64| {
                if name != "open" && alpha > 0.001 {
                    layers.insert(
                        format!("{name}_{i}"),
                        Placement {
                            alpha,
                            squash: 1.,
                            width: 1.,
                        },
                    );
                }
            };
            let rank = |n: &str| match n {
                "open" => -1,
                "eyes_half" => 0,
                _ => 1,
            };
            if st.t >= 1. {
                show(st.cur, 1.)
            } else if rank(st.cur) > rank(st.prev) {
                show(st.prev, 1.);
                show(st.cur, k)
            } else {
                show(st.cur, 1.);
                show(st.prev, 1. - k)
            }
            covered[i] = st.cur != "open" && k >= 0.999;
        }
        self.last = mouth_shape(p.mouth_open, p.mouth_form, self.last);
        if let Some(v) = self.last {
            let (name, reference, width) = match v {
                "a" => ("mouth_a", 0.9, 1.),
                "aHalf" => ("mouth_a_half", 0.55, 1.),
                "i" => ("mouth_i", 0.55, 1.),
                "e" => ("mouth_a_half", 0.65, 1.06),
                "u" => ("mouth_o", 0.75, 0.78),
                _ => ("mouth_o", 0.75, 1.),
            };
            layers.insert(
                name.into(),
                Placement {
                    alpha: smooth(0.16, 0.20, p.mouth_open),
                    squash: (p.mouth_open / reference).clamp(0.5, 1.1),
                    width,
                },
            );
        }
        (layers, covered)
    }
}
pub fn mouth_shape(open: f64, form: f64, prev: Option<&str>) -> Option<&'static str> {
    if open < 0.16 {
        return None;
    }
    let regions = [
        ("i", -9., -0.55),
        ("e", -0.55, -0.2),
        ("a", -0.2, 0.35),
        ("o", 0.35, 0.75),
        ("u", 0.75, 9.),
    ];
    let was = regions
        .iter()
        .find(|r| prev == Some(r.0) || (prev == Some("aHalf") && r.0 == "a"));
    let v = was
        .filter(|r| form >= r.1 - 0.07 && form < r.2 + 0.07)
        .or_else(|| regions.iter().find(|r| form >= r.1 && form < r.2))
        .map_or("a", |r| r.0);
    Some(if v == "a" && open < 0.6 { "aHalf" } else { v })
}
pub fn mouth_inner(r: &Rig, p: Point) -> f64 {
    let a = &r.mouth.area;
    let c = (-a.angle).cos();
    let s = (-a.angle).sin();
    let dx = p[0] - a.area.cx;
    let dy = p[1] - a.area.cy;
    let u = (dx * c - dy * s) / a.area.rx;
    let v = (dx * s + dy * c) / a.area.ry;
    1. - smooth(0.55, 0.95, u.hypot(v))
}
pub fn place_mouth(r: &Rig, mut p: Point, w: f64, place: Placement) -> Point {
    if w > 0. {
        let line = r.mouth.cy + (p[0] - r.mouth.cx) * r.mouth.angle.tan();
        p[1] = line + (p[1] - line) * (1. + (place.squash - 1.) * w);
        p[0] = r.mouth.area.area.cx + (p[0] - r.mouth.area.area.cx) * (1. + (place.width - 1.) * w);
    }
    p
}
