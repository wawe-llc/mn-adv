use crate::rig::*;
#[derive(Clone, Default)]
struct Spring {
    p: Option<Point>,
    v: Point,
}
#[derive(Clone, Default)]
struct StrandState {
    p: Option<[Point; 4]>,
    v: [Point; 4],
}
#[derive(Clone, Default)]
struct Pendulum {
    th: Point,
    w: Point,
    pos: Point,
    vel: Point,
    acc: Point,
}
#[derive(Clone)]
pub struct Chain {
    pub dir: Point,
    pub l1: f64,
    pub l2: f64,
    pub phi: Point,
    pub pts: [Point; 3],
    state: Option<Pendulum>,
}
pub struct Physics {
    pub gain: f64,
    pub output: PhysicsOutput,
    pub chains: Vec<Chain>,
    strands: Vec<StrandState>,
    nodes: Vec<[Point; 4]>,
    hair: [Spring; 2],
    time: f64,
}
impl Physics {
    pub fn new(rig: &Rig) -> Self {
        Self {
            gain: 1.,
            output: PhysicsOutput {
                gain: 1.,
                strands: vec![[[0.; 2]; 4]; rig.strands.len()],
                ..Default::default()
            },
            chains: rig
                .accessories
                .iter()
                .map(|a| {
                    let dx = a.tip[0] - a.pivot[0];
                    let dy = a.tip[1] - a.pivot[1];
                    let l = dx.hypot(dy);
                    Chain {
                        dir: [dx / l, dy / l],
                        l1: l * a.split,
                        l2: l * (1. - a.split),
                        phi: [0.; 2],
                        pts: [[0.; 2]; 3],
                        state: None,
                    }
                })
                .collect(),
            strands: vec![StrandState::default(); rig.strands.len()],
            nodes: rig
                .strands
                .iter()
                .map(|s| {
                    std::array::from_fn(|i| {
                        let f = i as f64 / 3. * (s.nodes.len() - 1) as f64;
                        let k = (f.floor() as usize).min(s.nodes.len() - 2);
                        let t = f - k as f64;
                        [
                            s.nodes[k][0] + (s.nodes[k + 1][0] - s.nodes[k][0]) * t,
                            s.nodes[k][1] + (s.nodes[k + 1][1] - s.nodes[k][1]) * t,
                        ]
                    })
                })
                .collect(),
            hair: Default::default(),
            time: 0.,
        }
    }
    pub fn step(&mut self, r: &Rig, p: &Parameters, dt: f64) {
        let sub = (dt / (1. / 240.)).ceil().max(1.) as usize;
        let h = dt.min(0.05) / sub as f64;
        let roll = -p.angle_z / 30. * r.head.max_roll - p.body_angle_z / 10. * r.body.max_roll;
        let g = self.gain;
        for (si, cfg) in r.strands.iter().enumerate() {
            let st = &mut self.strands[si];
            let target = self.nodes[si].map(|n| r.hair_anchor(n, p));
            let pos = st.p.get_or_insert(target);
            let phase = si as f64 * 1.7;
            for i in 0..sub {
                let t = self.time + i as f64 * h;
                for j in 1..4 {
                    let hang = (self.nodes[si][j][0] - self.nodes[si][0][0])
                        .hypot(self.nodes[si][j][1] - self.nodes[si][0][1]);
                    let wind = ((t * 1.3).sin() * 0.5
                        + (t * 3.1).sin() * 0.3
                        + (t * 4.7 + phase).sin() * 0.2)
                        * cfg.max
                        * 0.1
                        * j as f64
                        / 3.;
                    let parent = [
                        pos[j - 1][0] - target[j - 1][0],
                        pos[j - 1][1] - target[j - 1][1],
                    ];
                    let tx =
                        target[j][0] + parent[0] * 0.9 * 0.85 - roll.sin() * hang * 0.12 + wind;
                    let ty = target[j][1] + parent[1] * 0.9 * 0.85;
                    let k = [0., 300., 200., 140.][j] * cfg.k * 1.7 / g.max(0.35);
                    let c = 7. * 1.6 * 1.7f64.sqrt() / g.sqrt().max(0.5);
                    st.v[j][0] += (k * (tx - pos[j][0]) - c * st.v[j][0]) * h;
                    st.v[j][1] += (k * (ty - pos[j][1]) - c * st.v[j][1]) * h;
                    pos[j][0] += st.v[j][0] * h;
                    pos[j][1] += st.v[j][1] * h;
                }
                pos[0] = target[0];
            }
            for j in 0..4 {
                let o = [pos[j][0] - target[j][0], pos[j][1] - target[j][1]];
                let len = o[0].hypot(o[1]);
                let m = (cfg.max * 0.9 * g.max(1.) * j as f64 / 3.).max(0.5);
                let k = if len < 1e-6 {
                    1.
                } else {
                    m * (len / m).tanh() / len
                };
                self.output.strands[si][j] = [o[0] * k, o[1] * k];
            }
        }
        for (i, cfg) in [&r.buns.bun_l, &r.buns.bun_r].iter().enumerate() {
            let Some(cfg) = cfg else { continue };
            let st = &mut self.hair[i];
            let at = [cfg.cx, cfg.cy];
            let a = r.hair_anchor(at, p);
            let wind = (self.time * 1.3 + at[0] * 0.01).sin() * 0.6
                + (self.time * 2.9 + at[1] * 0.02).sin() * 0.4;
            let tx = a[0] - roll.sin() * 3. + wind * 4. * 0.12;
            let ty = a[1];
            let pos = st.p.get_or_insert([tx, ty]);
            let k = 260. / g.max(0.35);
            let c = 11. / g.sqrt().max(0.5);
            for _ in 0..sub {
                st.v[0] += (k * (tx - pos[0]) - c * st.v[0]) * h;
                st.v[1] += (k * (ty - pos[1]) - c * st.v[1]) * h;
                pos[0] += st.v[0] * h;
                pos[1] += st.v[1] * h;
            }
            let mut o = [pos[0] - a[0], pos[1] - a[1]];
            let len = o[0].hypot(o[1]);
            let max = 4. * g.max(1.);
            if len > max {
                o[0] *= max / len;
                o[1] *= max / len;
            }
            if i == 0 {
                self.output.bun_l = o
            } else {
                self.output.bun_r = o
            }
        }
        self.output.gain = 1.;
        let fringe = r
            .strands
            .iter()
            .filter(|s| s.name.starts_with("bang"))
            .count()
            .min(6);
        for _ in 0..4 {
            for j in 1..4 {
                let snap: Vec<_> = self
                    .output
                    .strands
                    .iter()
                    .take(fringe)
                    .map(|o| o[j])
                    .collect();
                for i in 0..fringe {
                    let l = snap[i.saturating_sub(1)];
                    let rr = snap[(i + 1).min(fringe - 1)];
                    for a in 0..2 {
                        self.output.strands[i][j][a] = snap[i][a] * 0.5 + (l[a] + rr[a]) * 0.25;
                    }
                }
            }
        }
        for (ch, cfg) in self.chains.iter_mut().zip(&r.accessories) {
            let a = r.deform(cfg.pivot, &r.weights(cfg.pivot, 1.), p, &self.output);
            let st = ch.state.get_or_insert(Pendulum {
                pos: a,
                ..Default::default()
            });
            let vel = [
                (a[0] - st.pos[0]) / dt.max(1e-3),
                (a[1] - st.pos[1]) / dt.max(1e-3),
            ];
            let kf = 1. - (-dt * 6.).exp();
            let acc = [
                (vel[0] - st.vel[0]) / dt.max(1e-3),
                (vel[1] - st.vel[1]) / dt.max(1e-3),
            ];
            for k in 0..2 {
                st.acc[k] += (acc[k] - st.acc[k]) * kf;
                st.vel[k] += (vel[k] - st.vel[k]) * kf;
            }
            st.pos = a;
            let push = -(st.acc[0] * -ch.dir[1] + st.acc[1] * ch.dir[0]) / (ch.l1 + ch.l2) * 0.32;
            let wind = ((self.time * 0.9 + cfg.pivot[0]).sin() * 0.6
                + (self.time * 0.37 + cfg.pivot[1]).sin() * 0.4)
                * 0.03;
            let target = -roll * 0.85 + wind;
            let w1 = 2. * std::f64::consts::PI * 0.7 / g.max(0.4).sqrt();
            let w2 = w1 * 1.35;
            for _ in 0..sub {
                let a1 = -w1 * w1 * (st.th[0] - target) - 2. * 0.22 * w1 * st.w[0] + push;
                st.w[0] += a1 * h;
                st.th[0] += st.w[0] * h;
                let a2 = -w2 * w2 * (st.th[1] - st.th[0]) - 2. * 0.22 * w2 * st.w[1]
                    + push * 0.4
                    + a1 * 0.5;
                st.w[1] += a2 * h;
                st.th[1] += st.w[1] * h;
            }
            st.th[0] = st.th[0].clamp(-0.55, 0.55);
            st.th[1] = st.th[1].clamp(-0.55 * 1.4, 0.55 * 1.4);
            ch.phi = st.th;
            let d1 = rotate(ch.dir, [0.; 2], st.th[0]);
            let d2 = rotate(ch.dir, [0.; 2], st.th[1]);
            let p1 = [a[0] + d1[0] * ch.l1, a[1] + d1[1] * ch.l1];
            ch.pts = [a, p1, [p1[0] + d2[0] * ch.l2, p1[1] + d2[1] * ch.l2]];
        }
        self.time += dt;
    }
}
pub fn deform_tassel(xy: Point, pivot: Point, ch: &Chain) -> Point {
    let vx = xy[0] - pivot[0];
    let vy = xy[1] - pivot[1];
    let along = vx * ch.dir[0] + vy * ch.dir[1];
    let c1 = ch.phi[0].cos();
    let s1 = ch.phi[0].sin();
    let c2 = ch.phi[1].cos();
    let s2 = ch.phi[1].sin();
    let ax = ch.pts[0][0] + vx * c1 - vy * s1;
    let ay = ch.pts[0][1] + vx * s1 + vy * c1;
    let ux = vx - ch.dir[0] * ch.l1;
    let uy = vy - ch.dir[1] * ch.l1;
    let bx = ch.pts[1][0] + ux * c2 - uy * s2;
    let by = ch.pts[1][1] + ux * s2 + uy * c2;
    let w = smooth(ch.l1 * 0.55, ch.l1 * 1.35, along);
    [ax + (bx - ax) * w, ay + (by - ay) * w]
}
