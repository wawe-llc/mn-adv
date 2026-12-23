//! Source-image pixel coordinates and radians match the WebGL runtime.
use serde::{Deserialize, Serialize};
pub type Point = [f64; 2];
#[derive(Clone, Debug, Deserialize)]
pub struct Ellipse {
    pub cx: f64,
    pub cy: f64,
    pub rx: f64,
    pub ry: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Banded {
    #[serde(flatten)]
    pub area: Ellipse,
    pub band: Point,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Head {
    #[serde(flatten)]
    pub area: Ellipse,
    pub shift_x: f64,
    pub shift_y: f64,
    pub pivot_x: f64,
    pub pivot_y: f64,
    pub max_roll: f64,
    pub weight_band: Point,
    pub turn_band: Point,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Body {
    pub pivot_x: f64,
    pub pivot_y: f64,
    pub max_roll: f64,
    pub breath_band: Point,
    pub roll_band: Point,
    pub chest: Ellipse,
    pub shoulders: Vec<Ellipse>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Face {
    pub nose: Ellipse,
    pub mouth: Ellipse,
    pub eye_a: Ellipse,
    pub eye_b: Ellipse,
    pub ear_l: Ellipse,
    pub ear_r: Ellipse,
    pub brow: Banded,
    pub jaw: Banded,
}
#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Buns {
    pub bun_l: Option<Ellipse>,
    pub bun_r: Option<Ellipse>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Eye {
    pub x0: f64,
    pub x1: f64,
    pub top: [f64; 24],
    pub bot: [f64; 24],
}
#[derive(Clone, Debug, Deserialize)]
pub struct Strand {
    pub name: String,
    pub nodes: Vec<Point>,
    pub sigma: f64,
    pub k: f64,
    pub max: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Accessory {
    pub name: String,
    pub pivot: Point,
    pub tip: Point,
    pub split: f64,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hand {
    pub elbow: Point,
    pub wrist: Point,
    pub knuckle: Point,
    pub contact: Point,
    pub forearm_share: f64,
    pub arm_band: Point,
    pub wrist_band: Point,
    pub hand_band: Point,
    pub finger_x_band: Point,
    pub finger_y_band: Point,
    pub pin_band: Point,
}
#[derive(Clone, Debug, Deserialize)]
pub struct MouthArea {
    #[serde(flatten)]
    pub area: Ellipse,
    pub angle: f64,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mouth {
    pub cx: f64,
    pub cy: f64,
    pub angle: f64,
    pub half_len: f64,
    pub bow: f64,
    pub area: MouthArea,
}
#[derive(Clone, Debug, Deserialize)]
pub struct ImageSize {
    pub width: u32,
    pub height: u32,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Fine {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    pub cell: f64,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshConfig {
    pub base_cell: f64,
    pub fine: Fine,
    pub hand_cell: f64,
    pub tassel_cell: f64,
    pub eye_ball_cell: f64,
    pub eye_cell: f64,
    pub sprite_cell: f64,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub pad_top: f64,
    pub pad_side: f64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Rig {
    pub version: u32,
    pub image: ImageSize,
    pub head: Head,
    pub body: Body,
    pub face: Face,
    #[serde(default)]
    pub buns: Buns,
    pub eyes: [Eye; 2],
    pub mouth: Mouth,
    pub cheeks: [Point; 2],
    #[serde(default)]
    pub strands: Vec<Strand>,
    #[serde(default)]
    pub accessories: Vec<Accessory>,
    pub hand: Option<Hand>,
    pub mesh: MeshConfig,
    pub view: View,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Parameters {
    pub angle_x: f64,
    pub angle_y: f64,
    pub angle_z: f64,
    pub body_angle_x: f64,
    pub body_angle_z: f64,
    pub breath: f64,
    pub eye_l_open: f64,
    pub eye_r_open: f64,
    pub eye_smile: f64,
    pub eye_smile_l: Option<f64>,
    pub gaze_x: f64,
    pub gaze_y: f64,
    pub brow_y: f64,
    pub brow_angle: f64,
    pub mouth_open: f64,
    pub mouth_form: f64,
    pub blush: f64,
    pub arm_angle: f64,
    pub hand_angle: f64,
    pub finger_tap: f64,
}
impl Default for Parameters {
    fn default() -> Self {
        Self {
            angle_x: 0.,
            angle_y: 0.,
            angle_z: 0.,
            body_angle_x: 0.,
            body_angle_z: 0.,
            breath: 0.,
            eye_l_open: 1.,
            eye_r_open: 1.,
            eye_smile: 0.,
            eye_smile_l: None,
            gaze_x: 0.,
            gaze_y: 0.,
            brow_y: 0.,
            brow_angle: 0.,
            mouth_open: 0.,
            mouth_form: 0.,
            blush: 0.,
            arm_angle: 0.,
            hand_angle: 0.,
            finger_tap: 0.,
        }
    }
}
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn band(b: Point, y: f64) -> f64 {
    smooth(b[0], b[1], y)
}
fn gauss(p: Point, a: &Ellipse) -> f64 {
    (-(((p[0] - a.cx) / a.rx).powi(2) + ((p[1] - a.cy) / a.ry).powi(2))).exp()
}
pub fn rotate(p: Point, o: Point, a: f64) -> Point {
    let (c, s) = (a.cos(), a.sin());
    [
        o[0] + (p[0] - o[0]) * c - (p[1] - o[1]) * s,
        o[1] + (p[0] - o[0]) * s + (p[1] - o[1]) * c,
    ]
}
#[derive(Clone, Debug)]
pub struct Weights {
    head: f64,
    turn: f64,
    strands: Vec<(usize, f64, f64)>,
    bun_l: f64,
    bun_r: f64,
    brow: f64,
    jaw: f64,
    nose: f64,
    mouth: f64,
    eye_a: f64,
    eye_b: f64,
    ear_r: f64,
    ear_l: f64,
    chest: f64,
    breath: f64,
    shoulder: f64,
}
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhysicsOutput {
    pub gain: f64,
    pub bun_l: Point,
    pub bun_r: Point,
    pub strands: Vec<[Point; 4]>,
}
#[derive(Clone, Debug)]
pub struct HandWeights {
    arm: f64,
    wrist: f64,
    hand: f64,
    finger: f64,
    pin_bottom: f64,
}
pub struct HandFrame {
    elbow: Point,
    delta: Point,
    arm_angle: f64,
    wrist: Point,
    angle: f64,
    scale: f64,
}
impl HandFrame {
    fn transform(&self, p: Point) -> Point {
        let q = rotate(p, self.elbow, self.arm_angle);
        [q[0] + self.delta[0], q[1] + self.delta[1]]
    }
}
impl Rig {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1
            || self.image.width == 0
            || self.image.height == 0
            || self.image.width > 8192
            || self.image.height > 8192
        {
            return Err("Unsupported rig version or image size".into());
        }
        for a in [
            &self.head.area,
            &self.body.chest,
            &self.face.nose,
            &self.face.mouth,
            &self.face.eye_a,
            &self.face.eye_b,
            &self.face.ear_l,
            &self.face.ear_r,
            &self.face.brow.area,
            &self.face.jaw.area,
            &self.mouth.area.area,
        ]
        .into_iter()
        .chain(self.body.shoulders.iter())
        .chain(self.buns.bun_l.iter())
        .chain(self.buns.bun_r.iter())
        {
            if a.rx <= 0. || a.ry <= 0. {
                return Err("Ellipse radii must be positive".into());
            }
        }
        for b in [
            self.head.weight_band,
            self.head.turn_band,
            self.body.breath_band,
            self.body.roll_band,
            self.face.brow.band,
            self.face.jaw.band,
        ]
        .into_iter()
        .chain(self.hand.iter().flat_map(|h| {
            [
                h.arm_band,
                h.wrist_band,
                h.hand_band,
                h.finger_x_band,
                h.finger_y_band,
                h.pin_band,
            ]
        })) {
            if b[0] >= b[1] {
                return Err("Bands must be increasing".into());
            }
        }
        for e in &self.eyes {
            if e.x0 >= e.x1 {
                return Err("Invalid eye interval".into());
            }
        }
        for s in &self.strands {
            if s.nodes.len() < 2
                || s.sigma <= 0.
                || s.k <= 0.
                || s.max <= 0.
                || s.nodes.windows(2).any(|v| v[0] == v[1])
            {
                return Err("Invalid strand".into());
            }
        }
        for a in &self.accessories {
            if a.pivot == a.tip || !(0.0..1.0).contains(&a.split) || a.split == 0. {
                return Err("Invalid accessory".into());
            }
        }
        if self.mouth.half_len <= 0. {
            return Err("Invalid mouth width".into());
        }
        if self.hand.as_ref().is_some_and(|h| h.contact == h.wrist) {
            return Err("Hand contact cannot equal wrist".into());
        }
        for cell in [
            self.mesh.base_cell,
            self.mesh.fine.cell,
            self.mesh.hand_cell,
            self.mesh.tassel_cell,
            self.mesh.eye_ball_cell,
            self.mesh.eye_cell,
            self.mesh.sprite_cell,
        ] {
            if cell < 1. {
                return Err("Mesh cell must be at least one pixel".into());
            }
        }
        Ok(())
    }
    pub fn weights(&self, p: Point, hair: f64) -> Weights {
        let mut hits = Vec::new();
        let mut sum = 0.;
        if hair >= 0.02 {
            for (i, s) in self.strands.iter().enumerate() {
                let (mut best, mut bt) = (f64::INFINITY, 0.);
                let n = s.nodes.len() - 1;
                for j in 0..n {
                    let (a, b) = (s.nodes[j], s.nodes[j + 1]);
                    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
                    let u = (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / (vx * vx + vy * vy))
                        .clamp(0., 1.);
                    let d = (p[0] - a[0] - vx * u).hypot(p[1] - a[1] - vy * u);
                    if d < best {
                        best = d;
                        bt = (j as f64 + u) / n as f64
                    }
                }
                let g = (-(best / s.sigma).powi(2)).exp();
                if g >= 0.02 {
                    hits.push((i, g, bt));
                    sum += g
                }
            }
        }
        for (_, g, t) in &mut hits {
            *g = hair * *g / sum.max(1.) * smooth(0.04, 0.55, *t)
        }
        Weights {
            head: 1. - band(self.head.weight_band, p[1]),
            turn: 1. - band(self.head.turn_band, p[1]),
            strands: hits,
            bun_l: self.buns.bun_l.as_ref().map_or(0., |a| gauss(p, a)),
            bun_r: self.buns.bun_r.as_ref().map_or(0., |a| gauss(p, a)),
            brow: gauss(p, &self.face.brow.area) * (1. - band(self.face.brow.band, p[1])),
            jaw: gauss(p, &self.face.jaw.area) * band(self.face.jaw.band, p[1]),
            nose: gauss(p, &self.face.nose),
            mouth: gauss(p, &self.face.mouth),
            eye_a: gauss(p, &self.face.eye_a),
            eye_b: gauss(p, &self.face.eye_b),
            ear_r: gauss(p, &self.face.ear_r),
            ear_l: gauss(p, &self.face.ear_l),
            chest: gauss(p, &self.body.chest),
            breath: 1. - band(self.body.breath_band, p[1]),
            shoulder: self.body.shoulders.iter().map(|a| gauss(p, a)).sum(),
        }
    }
    pub fn apply_head(&self, p: &mut Point, w: f64, q: &Parameters, turn: f64) {
        let h = &self.head;
        let nx = (p[0] - h.area.cx) / h.area.rx;
        let ny = (p[1] - h.area.cy) / h.area.ry;
        let t = 1. - nx * nx - ny * ny;
        if t > 0. {
            let d = smooth(0., 0.84, t);
            p[0] += q.angle_x / 30. * h.shift_x * d * turn;
            p[1] += -q.angle_y / 30. * h.shift_y * d * turn;
        }
        if w > 0. {
            *p = rotate(
                *p,
                [h.pivot_x, h.pivot_y],
                -q.angle_z / 30. * h.max_roll * w,
            )
        }
    }
    pub fn apply_body(
        &self,
        p: &mut Point,
        y: f64,
        q: &Parameters,
        chest: f64,
        breath: f64,
        shoulder: f64,
    ) {
        let b = &self.body;
        p[1] -= q.breath * (5. * breath + 4. * shoulder);
        p[0] += (p[0] - b.chest.cx) * 0.012 * q.breath * chest;
        p[0] += q.body_angle_x / 10. * (7. + 9. * chest);
        *p = rotate(
            *p,
            [b.pivot_x, b.pivot_y],
            -q.body_angle_z / 10. * b.max_roll * (1. - band(b.roll_band, y)),
        );
    }
    pub fn deform(&self, xy: Point, w: &Weights, q: &Parameters, phys: &PhysicsOutput) -> Point {
        let [x, y] = xy;
        let mut p = xy;
        let g = phys.gain;
        for &(i, wi, t) in &w.strands {
            if let Some(o) = phys.strands.get(i) {
                let f = t * 3.;
                let k = (f.floor() as usize).min(2);
                let u = f - k as f64;
                for a in 0..2 {
                    p[a] += (o[k][a] + (o[k + 1][a] - o[k][a]) * u) * wi * g
                }
            }
        }
        p[0] += (phys.bun_l[0] * w.bun_l + phys.bun_r[0] * w.bun_r) * g;
        p[1] += (phys.bun_l[1] * w.bun_l + phys.bun_r[1] * w.bun_r) * g;
        p[1] -= q.brow_y * 7. * w.brow;
        if w.brow > 0.01 {
            p[1] += (x - self.face.brow.area.cx) * (q.brow_angle * 0.12 * w.brow).sin()
        }
        p[1] += q.mouth_open * 3.5 * w.jaw;
        let (ax, ay) = (q.angle_x / 30., q.angle_y / 30.);
        p[0] += ax * (8. * w.nose + 5. * w.mouth) + (x - self.face.eye_a.cx) * 0.12 * ax * w.eye_a
            - (x - self.face.eye_b.cx) * 0.12 * ax * w.eye_b
            - ax * 9. * w.ear_r
            + ax * 4. * w.ear_l
            - ax * 10. * (w.bun_l + w.bun_r);
        p[1] -= ay * (6. * w.nose + 3. * w.mouth);
        p[1] += (y - self.face.eye_a.cy) * -0.06 * ay.abs() * w.eye_a
            + (y - self.face.eye_b.cy) * -0.06 * ay.abs() * w.eye_b;
        self.apply_head(&mut p, w.head, q, w.turn);
        self.apply_body(&mut p, y, q, w.chest, w.breath, w.shoulder);
        p
    }
    pub fn hair_anchor(&self, at: Point, q: &Parameters) -> Point {
        let mut p = at;
        self.apply_head(&mut p, 1., q, 1.);
        self.apply_body(&mut p, at[1], q, 0., 1., 0.);
        p
    }
    pub fn hand_weights(&self, [x, y]: Point) -> HandWeights {
        if let Some(h) = &self.hand {
            HandWeights {
                arm: 1. - band(h.arm_band, y),
                wrist: 1. - band(h.wrist_band, y),
                hand: 1. - band(h.hand_band, y),
                finger: band(h.finger_x_band, x) * (1. - band(h.finger_y_band, y)),
                pin_bottom: band(h.pin_band, y),
            }
        } else {
            HandWeights {
                arm: 0.,
                wrist: 0.,
                hand: 0.,
                finger: 0.,
                pin_bottom: 0.,
            }
        }
    }
    pub fn hand_frame(&self, q: &Parameters) -> Option<HandFrame> {
        let h = self.hand.as_ref()?;
        let mut c = h.contact;
        self.apply_head(
            &mut c,
            1. - band(self.head.weight_band, h.contact[1]),
            q,
            1. - band(self.head.turn_band, h.contact[1]),
        );
        self.apply_body(&mut c, h.contact[1], q, 0., 1., 0.);
        let mut e = h.elbow;
        self.apply_body(&mut e, h.elbow[1], q, 0., 0., 0.);
        let full = (c[1] - e[1]).atan2(c[0] - e[0])
            - (h.contact[1] - h.elbow[1]).atan2(h.contact[0] - h.elbow[0]);
        let mut f = HandFrame {
            elbow: h.elbow,
            delta: [e[0] - h.elbow[0], e[1] - h.elbow[1]],
            arm_angle: full * h.forearm_share,
            wrist: [0.; 2],
            angle: 0.,
            scale: 1.,
        };
        let w = f.transform(h.wrist);
        let c1 = f.transform(h.contact);
        f.wrist = w;
        f.angle = (c[1] - w[1]).atan2(c[0] - w[0]) - (c1[1] - w[1]).atan2(c1[0] - w[0]);
        f.scale = ((c[0] - w[0]).hypot(c[1] - w[1]) / (c1[0] - w[0]).hypot(c1[1] - w[1]))
            .clamp(0.97, 1.03);
        Some(f)
    }
    pub fn deform_hand(&self, xy: Point, w: &HandWeights, q: &Parameters, f: &HandFrame) -> Point {
        let Some(h) = &self.hand else { return xy };
        let mut p = rotate(xy, h.knuckle, q.finger_tap * 0.07 * w.finger);
        p = rotate(p, h.wrist, -q.hand_angle / 10. * 0.045 * w.wrist);
        p = rotate(p, h.elbow, -q.arm_angle / 10. * 0.015 * w.arm);
        p = f.transform(p);
        let bw = f.angle * w.hand;
        let kw = 1. + (f.scale - 1.) * w.hand;
        let (c, s) = (bw.cos() * kw, bw.sin() * kw);
        let (dx, dy) = (p[0] - f.wrist[0], p[1] - f.wrist[1]);
        p = [f.wrist[0] + dx * c - dy * s, f.wrist[1] + dx * s + dy * c];
        p[1] += (xy[1] - p[1]) * w.pin_bottom;
        p
    }
}
pub fn sampled(a: &[f64; 24], u: f64) -> f64 {
    let f = u.clamp(0., 1.) * 23.;
    let i = (f.floor() as usize).min(22);
    a[i] + (a[i + 1] - a[i]) * (f - i as f64)
}
pub fn eye_raw(e: &Eye, u: f64, open: f64, smile: f64) -> Point {
    let u = u.clamp(0., 1.);
    let top = sampled(&e.top, u);
    let bot = sampled(&e.bot, u);
    let b = 1. - open;
    let h = sampled(&e.bot, 0.5) - sampled(&e.top, 0.5);
    let arc = e.top[0] + (e.top[23] - e.top[0]) * u - 0.3 * h * 4. * u * (1. - u);
    let closed = top.max(bot + 1. + (arc - bot - 1.) * smile);
    [
        (closed - top) * b.max(-0.07),
        if b > 0. {
            (closed - bot) * b * smile
        } else {
            0.
        },
    ]
}
pub fn eye_y(e: &Eye, part: &str, [x, y]: Point, open: f64, smile: f64) -> f64 {
    let mut du = 0.;
    let mut db = 0.;
    for (k, w) in [(-2., 1.), (-1., 2.), (0., 3.), (1., 2.), (2., 1.)] {
        let [a, c] = eye_raw(e, (x + k * 5. - e.x0) / (e.x1 - e.x0), open, smile);
        du += a * w / 9.;
        db += c * w / 9.;
    }
    let top = sampled(&e.top, (x - e.x0) / (e.x1 - e.x0));
    match part {
        "lash" => top + du - (top - y) * (1. - 0.3 * (1. - open).clamp(0., 1.)),
        "low" => y + db,
        "crease" => y + du * 0.22,
        _ => y,
    }
}
pub fn eye_alpha(part: &str, open: f64, smile: f64) -> f64 {
    let b = (1. - open).clamp(0., 1.);
    match part {
        "low" => 1. - (b * smile * 1.2).min(1.),
        "crease" => 1. - 0.45 * b,
        _ => 1.,
    }
}
