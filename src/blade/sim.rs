//! Kiko's frost blade: the rules, with no drawing and no terminal.
//! World units: the play field is W × H, the ground line is GY.

pub const W: f32 = 480.0;
pub const H: f32 = 200.0;
pub const GY: f32 = 165.0;
pub const HZ: f32 = 118.0;
/// Kiko's x position and drawing scale.
pub const PX: f32 = 44.0;
pub const KS: f32 = 1.3;
/// World units per metre shown to the player.
const PER_M: f32 = 20.0;
/// Hearts at the start of a run, and the most you can hold.
pub const MAX_HP: u8 = 5;

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    /// Uniform in [0, 1).
    pub fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    pub fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[((self.next() * xs.len() as f32) as usize).min(xs.len() - 1)]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Dummy,
    Bamboo,
    Stone,
    Wisp,
    Crow,
}

impl Kind {
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Dummy => (16.0, 34.0),
            Kind::Bamboo => (18.0, 40.0),
            Kind::Stone => (18.0, 30.0),
            Kind::Wisp => (16.0, 18.0),
            Kind::Crow => (24.0, 12.0),
        }
    }
    pub fn points(self) -> u32 {
        match self {
            Kind::Dummy => 10,
            Kind::Bamboo => 5,
            Kind::Stone => 0,
            Kind::Wisp => 20,
            Kind::Crow => 15,
        }
    }
    /// Colour of the bits that fly off when it's cut.
    pub fn bits(self) -> [u8; 3] {
        match self {
            Kind::Dummy => [230, 194, 122],
            Kind::Bamboo => [143, 216, 132],
            Kind::Stone => [255, 233, 160],
            Kind::Wisp => [200, 244, 255],
            Kind::Crow => [58, 52, 80],
        }
    }
    fn splits(self) -> bool {
        matches!(self, Kind::Dummy | Kind::Bamboo)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn hit(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

#[derive(Clone, Debug)]
pub struct Obj {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    base_y: f32,
    pub ph: f32,
    dead: bool,
    harmless: bool,
    clanged: bool,
}

impl Obj {
    pub fn w(&self) -> f32 {
        self.kind.size().0
    }
    pub fn h(&self) -> f32 {
        self.kind.size().1
    }
    fn hitbox(&self) -> Rect {
        Rect { x: self.x + 2.0, y: self.y + 2.0, w: self.w() - 4.0, h: self.h() - 4.0 }
    }
}

/// One half of something cut in two.
pub struct Debris {
    pub obj: Obj,
    /// y of the cut line, in world units.
    pub cut: f32,
    pub top: bool,
    pub dx: f32,
    pub dy: f32,
    vx: f32,
    vy: f32,
    pub rot: f32,
    vr: f32,
    /// Seconds left of the white flash.
    pub flash: f32,
}

pub struct Part {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub life: f32,
    pub r: f32,
    pub c: [u8; 3],
}

pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub life: f32,
    pub value: u32,
}

pub struct Shuriken {
    pub x: f32,
    pub y: f32,
    done: bool,
}

pub struct Scroll {
    pub x: f32,
    pub y: f32,
    got: bool,
}

/// A falling snowflake or sakura petal.
pub struct Flake {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub p: f32,
    pub r: f32,
    pub snow: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Ready,
    Run,
    Paused,
    Dead,
}

pub struct Game {
    /// How much of the course is visible, in world units (wide, short
    /// windows see further ahead).
    pub vw: f32,
    pub phase: Phase,
    pub t: f32,
    pub cam: f32,
    pub v: f32,
    pub py: f32,
    vy: f32,
    pub duck: bool,
    pub objs: Vec<Obj>,
    pub scrolls: Vec<Scroll>,
    pub stars: Vec<Shuriken>,
    pub debris: Vec<Debris>,
    pub parts: Vec<Part>,
    pub pops: Vec<Pop>,
    pub flakes: Vec<Flake>,
    next: f32,
    next_scroll: f32,
    pub hp: u8,
    pub inv: f32,
    pub score: u32,
    pub combo: u32,
    pub cuts: u32,
    pub ammo: u32,
    pub slash_t: f32,
    slash_cd: f32,
    star_cd: f32,
    pub hurt_t: f32,
    pub freeze: f32,
    pub shake: f32,
    mark: u32,
    dead_t: f32,
    /// Short callout for the HUD ("SLASH!", "COMBO ×5") and seconds it stays.
    pub call: String,
    pub call_t: f32,
    rng: Rng,
    /// Across every run this session.
    pub best: u32,
    pub best_combo: u32,
    pub runs: u32,
    pub xp: u32,
}

pub const SLASH_TIME: f32 = 0.18;

impl Game {
    pub fn new(seed: u64, flakes: bool) -> Game {
        let mut rng = Rng::new(seed);
        let flakes = if flakes {
            (0..36)
                .map(|i| Flake {
                    x: rng.range(0.0, W),
                    y: rng.range(0.0, H),
                    vx: rng.range(-20.0, -6.0),
                    vy: rng.range(10.0, 24.0),
                    p: rng.range(0.0, 6.0),
                    r: rng.range(0.8, 2.0),
                    snow: i % 2 == 0,
                })
                .collect()
        } else {
            Vec::new()
        };
        Game {
            vw: W,
            phase: Phase::Ready,
            t: 0.0,
            cam: 0.0,
            v: 140.0,
            py: GY,
            vy: 0.0,
            duck: false,
            objs: Vec::new(),
            scrolls: Vec::new(),
            stars: Vec::new(),
            debris: Vec::new(),
            parts: Vec::new(),
            pops: Vec::new(),
            flakes,
            next: 200.0,
            next_scroll: 700.0,
            hp: MAX_HP,
            inv: 0.0,
            score: 0,
            combo: 0,
            cuts: 0,
            ammo: 8,
            slash_t: 0.0,
            slash_cd: 0.0,
            star_cd: 0.0,
            hurt_t: 0.0,
            freeze: 0.0,
            shake: 0.0,
            mark: 100,
            dead_t: 0.0,
            call: String::new(),
            call_t: 0.0,
            rng,
            best: 0,
            best_combo: 0,
            runs: 0,
            xp: 0,
        }
    }

    /// Show `vw` world units of the course.
    pub fn set_view(&mut self, vw: f32) {
        let old = self.vw;
        self.vw = vw.max(W * 0.5);
        for f in &mut self.flakes {
            f.x *= self.vw / old;
        }
    }

    pub fn meters(&self) -> u32 {
        (self.cam / PER_M) as u32
    }

    pub fn start(&mut self) {
        self.phase = Phase::Run;
        self.cam = 0.0;
        self.v = 120.0;
        self.py = GY;
        self.vy = 0.0;
        self.objs.clear();
        self.scrolls.clear();
        self.stars.clear();
        self.debris.clear();
        self.parts.clear();
        self.pops.clear();
        self.next = 200.0;
        self.next_scroll = 700.0;
        self.hp = MAX_HP;
        self.inv = 0.0;
        self.score = 0;
        self.combo = 0;
        self.cuts = 0;
        self.ammo = 8;
        self.mark = 100;
        self.hurt_t = 0.0;
        self.slash_t = 0.0;
        self.freeze = 0.0;
        self.call.clear();
    }

    /// Space: jump, or start a run.
    pub fn jump(&mut self) {
        match self.phase {
            Phase::Ready => self.start(),
            Phase::Dead if self.dead_t > 0.4 => self.start(),
            Phase::Run if self.py >= GY => self.vy = -430.0,
            _ => {}
        }
    }

    /// Letting go of jump early makes a shorter hop.
    pub fn release_jump(&mut self) {
        if self.vy < -170.0 {
            self.vy = -170.0;
        }
    }

    pub fn slash(&mut self) {
        if self.phase != Phase::Run {
            return self.jump();
        }
        if self.slash_cd <= 0.0 {
            self.slash_t = SLASH_TIME;
            self.slash_cd = 0.28;
        }
    }

    pub fn throw(&mut self) {
        if self.phase != Phase::Run || self.ammo == 0 || self.star_cd > 0.0 {
            return;
        }
        self.ammo -= 1;
        self.star_cd = 0.25;
        let y = self.py - if self.duck { 20.0 } else { 28.0 };
        self.stars.push(Shuriken { x: PX + 14.0, y, done: false });
    }

    pub fn toggle_pause(&mut self) {
        self.phase = match self.phase {
            Phase::Run => Phase::Paused,
            Phase::Paused => Phase::Run,
            p => p,
        };
    }

    fn ducking(&self) -> bool {
        self.duck && self.py >= GY
    }

    fn hitbox(&self) -> Rect {
        let top = self.py - if self.ducking() { 31.0 } else { 44.0 };
        Rect { x: PX - 8.0, y: top, w: 18.0, h: self.py - top - 2.0 }
    }

    fn slash_box(&self) -> Rect {
        Rect { x: PX + 4.0, y: self.py - 62.0, w: 48.0, h: 64.0 }
    }

    fn say(&mut self, s: &str) {
        self.call = s.to_string();
        self.call_t = 1.4;
    }

    fn add(&mut self, kind: Kind, x: f32, y: f32) {
        let ph = self.rng.range(0.0, 6.0);
        self.objs.push(Obj { kind, x, y, base_y: y, ph, dead: false, harmless: false, clanged: false });
    }

    fn spawn(&mut self) {
        let m = self.cam / PER_M;
        let r = self.rng.next();
        let x = self.vw + 10.0;
        if m > 120.0 && r < 0.18 {
            let y = self.rng.pick(&[GY - 55.0, GY - 92.0]);
            self.add(Kind::Wisp, x, y);
        } else if m > 300.0 && r < 0.30 {
            let y = self.rng.pick(&[GY - 16.0, GY - 49.0, GY - 86.0]);
            self.add(Kind::Crow, x, y);
        } else {
            let q = self.rng.next();
            let k = if q < 0.45 {
                Kind::Dummy
            } else if q < 0.78 {
                Kind::Bamboo
            } else {
                Kind::Stone
            };
            self.add(k, x, GY - k.size().1);
            if m > 600.0 && self.rng.next() < 0.2 {
                self.add(Kind::Dummy, x + k.size().0 + 6.0, GY - 34.0);
            }
        }
        self.next = self.cam + self.v * 1.1 + 90.0 + self.rng.range(0.0, 160.0);
    }

    fn burst(&mut self, x: f32, y: f32, c: [u8; 3], n: usize, spd: f32) {
        for _ in 0..n {
            let p = Part {
                x,
                y,
                vx: self.rng.range(-spd, spd),
                vy: self.rng.range(-spd, spd * 0.3),
                life: self.rng.range(0.35, 0.8),
                r: self.rng.range(0.8, 2.0),
                c,
            };
            self.parts.push(p);
        }
    }

    fn cut(&mut self, i: usize, by_star: bool) {
        let o = self.objs[i].clone();
        self.objs[i].dead = true;
        self.combo += 1;
        self.cuts += 1;
        self.best_combo = self.best_combo.max(self.combo);
        let pts = o.kind.points() * (1 + self.combo / 5);
        self.score += pts;
        self.freeze = 0.05;
        self.pops.push(Pop { x: o.x + o.w() / 2.0, y: o.y - 4.0, life: 0.9, value: pts });
        if o.kind.splits() {
            let mid = o.y + o.h() * 0.45;
            for top in [true, false] {
                let (vx, vy, vr) = if top { (90.0, -160.0, 3.0) } else { (-10.0, -20.0, -0.6) };
                self.debris.push(Debris { obj: o.clone(), cut: mid, top, dx: 0.0, dy: 0.0, vx, vy, rot: 0.0, vr, flash: 0.07 });
            }
            self.burst(o.x + o.w() / 2.0, mid, o.kind.bits(), 10, 90.0);
        } else {
            self.burst(o.x + o.w() / 2.0, o.y + o.h() / 2.0, o.kind.bits(), 18, 110.0);
        }
        // Every 10 in a row: a sakura storm, and a heart back.
        if self.combo % 10 == 0 {
            let (cx, cy) = (o.x + o.w() / 2.0, o.y + o.h() / 2.0);
            self.burst(cx, cy, [255, 170, 205], 40, 240.0);
            self.burst(cx, cy, [255, 255, 255], 16, 180.0);
            self.shake = 0.12;
            self.freeze = 0.09;
            let healed = self.hp < MAX_HP;
            self.hp = (self.hp + 1).min(MAX_HP);
            self.say(&format!("SAKURA STORM ×{}{}", self.combo, if healed { "  +1 ♥" } else { "" }));
            return;
        }
        let msg = if self.combo >= 3 {
            format!("COMBO ×{}", self.combo)
        } else if by_star {
            "HIT!".into()
        } else {
            "SLASH!".into()
        };
        self.say(&msg);
    }

    fn clang(&mut self, i: usize) {
        if self.objs[i].clanged {
            return;
        }
        self.objs[i].clanged = true;
        let o = &self.objs[i];
        let (x, y) = (o.x + o.w() / 2.0, o.y + 8.0);
        self.burst(x, y, [255, 233, 160], 14, 100.0);
        self.say("CLANG! jump it");
    }

    fn hurt(&mut self, i: usize) {
        if self.inv > 0.0 {
            return;
        }
        self.objs[i].harmless = true;
        self.hp = self.hp.saturating_sub(1);
        self.inv = 2.0;
        self.hurt_t = 0.35;
        self.combo = 0;
        self.shake = 0.15;
        self.say("OUCH!");
        if self.hp == 0 {
            self.die();
        }
    }

    fn die(&mut self) {
        self.phase = Phase::Dead;
        self.dead_t = 0.0;
        self.runs += 1;
        self.best = self.best.max(self.score);
        self.xp += self.run_xp();
    }

    /// XP this run is worth.
    pub fn run_xp(&self) -> u32 {
        self.score / 40
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        let running = self.phase == Phase::Run;
        let drift = if running { self.v } else { 0.0 };
        for f in &mut self.flakes {
            f.x += (f.vx - drift * 0.25) * dt + (self.t * 2.0 + f.p).sin() * 0.2;
            f.y += f.vy * dt;
            if f.y > H + 4.0 || f.x < -6.0 {
                f.y = self.rng.range(-10.0, 0.0);
                f.x = self.rng.range(0.0, self.vw + 60.0);
            }
        }
        for p in &mut self.parts {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 320.0 * dt;
            p.life -= dt;
        }
        self.parts.retain(|p| p.life > 0.0);
        for p in &mut self.pops {
            p.y -= 22.0 * dt;
            p.life -= dt;
        }
        self.pops.retain(|p| p.life > 0.0);
        self.call_t = (self.call_t - dt).max(0.0);
        self.shake = (self.shake - dt).max(0.0);
        self.dead_t += dt;
        if self.freeze > 0.0 {
            self.freeze -= dt;
            return;
        }
        for d in &mut self.debris {
            d.dx += (d.vx - drift) * dt;
            d.dy += d.vy * dt;
            d.vy += 900.0 * dt;
            d.rot += d.vr * dt;
            d.flash -= dt;
        }
        self.debris.retain(|d| d.dy < 120.0 && d.obj.x + d.dx > -40.0);
        if !running {
            return;
        }

        // A gentle ramp: it takes about 2 km to reach full speed.
        self.v = 120.0 + (self.cam / 400.0).min(100.0);
        let dx = self.v * dt;
        self.cam += dx;
        self.vy += if self.duck && self.py < GY { 3200.0 } else { 1300.0 } * dt;
        self.py += self.vy * dt;
        if self.py >= GY {
            self.py = GY;
            self.vy = 0.0;
        }
        self.inv = (self.inv - dt).max(0.0);
        self.hurt_t = (self.hurt_t - dt).max(0.0);
        self.slash_cd = (self.slash_cd - dt).max(0.0);
        self.star_cd = (self.star_cd - dt).max(0.0);
        self.slash_t = (self.slash_t - dt).max(0.0);

        if self.cam >= self.next {
            self.spawn();
        }
        if self.cam >= self.next_scroll {
            let y = if self.rng.next() < 0.5 { GY - 16.0 } else { GY - 56.0 };
            self.scrolls.push(Scroll { x: self.vw + 8.0, y, got: false });
            self.next_scroll = self.cam + self.rng.range(760.0, 1240.0);
        }
        let t = self.t;
        for o in &mut self.objs {
            o.x -= dx + if o.kind == Kind::Crow { 45.0 * dt } else { 0.0 };
            if o.kind == Kind::Wisp {
                o.y = o.base_y + (t * 3.0 + o.ph).sin() * 4.0;
            }
        }
        for s in &mut self.scrolls {
            s.x -= dx;
        }
        for s in &mut self.stars {
            s.x += 420.0 * dt;
        }

        let me = self.hitbox();
        if self.slash_t > 0.06 {
            let sb = self.slash_box();
            for i in 0..self.objs.len() {
                if !self.objs[i].dead && hit(sb, self.objs[i].hitbox()) {
                    if self.objs[i].kind == Kind::Stone {
                        self.clang(i)
                    } else {
                        self.cut(i, false)
                    }
                }
            }
        }
        for s in 0..self.stars.len() {
            for i in 0..self.objs.len() {
                let star = Rect { x: self.stars[s].x - 3.0, y: self.stars[s].y - 3.0, w: 6.0, h: 6.0 };
                if !self.objs[i].dead && !self.stars[s].done && hit(star, self.objs[i].hitbox()) {
                    self.stars[s].done = true;
                    if self.objs[i].kind == Kind::Stone {
                        self.clang(i)
                    } else {
                        self.cut(i, true)
                    }
                }
            }
        }
        for s in 0..self.scrolls.len() {
            let r = Rect { x: self.scrolls[s].x, y: self.scrolls[s].y, w: 16.0, h: 10.0 };
            if !self.scrolls[s].got && hit(me, r) {
                self.scrolls[s].got = true;
                self.ammo = (self.ammo + 4).min(12);
                self.say("+4 shuriken");
            }
        }
        for i in 0..self.objs.len() {
            let o = &self.objs[i];
            if !o.dead && !o.harmless && self.phase == Phase::Run && hit(me, o.hitbox()) {
                self.hurt(i);
            }
        }
        self.objs.retain(|o| !o.dead && o.x > -40.0);
        self.scrolls.retain(|s| !s.got && s.x > -20.0);
        self.stars.retain(|s| !s.done && s.x < self.vw + 8.0);
        let m = self.meters();
        if m >= self.mark {
            self.score += 10;
            self.say(&format!("{m} m"));
            self.mark += 100;
        }
    }

    /// A simple player, for demo frames and tests: cuts what it can reach,
    /// jumps stone lanterns.
    pub fn autopilot(&mut self) {
        if self.phase != Phase::Run {
            return;
        }
        let near = self
            .objs
            .iter()
            .filter(|o| !o.dead && !o.harmless && o.x + o.w() > PX - 4.0)
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .cloned();
        let Some(o) = near else { return };
        let d = o.x - (PX + 8.0);
        let reachable = o.y + o.h() > self.py - 62.0;
        match o.kind {
            Kind::Stone if d < self.v * 0.3 && d > 0.0 => self.jump(),
            Kind::Stone => {}
            _ if reachable && d < 30.0 => self.slash(),
            _ => {}
        }
    }

    pub fn running(&self) -> bool {
        self.phase == Phase::Run
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(g: &mut Game, kind: Kind, x: f32) {
        let y = GY - kind.size().1;
        g.add(kind, x, y);
        g.next = f32::MAX;
        g.next_scroll = f32::MAX;
    }

    fn run(g: &mut Game, secs: f32, auto: bool) {
        for _ in 0..(secs * 30.0) as usize {
            if auto {
                g.autopilot();
            }
            g.step(1.0 / 30.0);
        }
    }

    #[test]
    fn space_starts_a_run() {
        let mut g = Game::new(1, false);
        assert_eq!(g.phase, Phase::Ready);
        g.jump();
        assert!(g.running());
    }

    #[test]
    fn a_slash_cuts_a_dummy_in_two() {
        let mut g = Game::new(1, false);
        g.start();
        at(&mut g, Kind::Dummy, PX + 14.0);
        g.slash();
        run(&mut g, 0.2, false);
        assert_eq!(g.cuts, 1);
        assert_eq!(g.score, 10);
        assert_eq!(g.debris.len(), 2);
        assert_eq!(g.hp, MAX_HP);
    }

    #[test]
    fn stone_lanterns_cannot_be_cut() {
        let mut g = Game::new(1, false);
        g.start();
        at(&mut g, Kind::Stone, PX + 14.0);
        g.slash();
        run(&mut g, 1.0 / 30.0, false);
        assert_eq!(g.cuts, 0);
        assert_eq!(g.call, "CLANG! jump it");
    }

    #[test]
    fn five_hits_and_the_run_is_over() {
        let mut g = Game::new(1, false);
        g.start();
        for i in 0..MAX_HP {
            at(&mut g, Kind::Dummy, PX + 2.0);
            run(&mut g, 0.1, false);
            assert_eq!(g.hp, MAX_HP - 1 - i);
            g.inv = 0.0;
        }
        assert_eq!(g.phase, Phase::Dead);
        assert_eq!(g.runs, 1);
    }

    #[test]
    fn shuriken_run_out_and_scrolls_refill_them() {
        let mut g = Game::new(1, false);
        g.start();
        for _ in 0..8 {
            g.throw();
            g.star_cd = 0.0;
        }
        assert_eq!(g.ammo, 0);
        g.scrolls.push(Scroll { x: PX - 4.0, y: GY - 16.0, got: false });
        g.next = f32::MAX;
        run(&mut g, 0.05, false);
        assert_eq!(g.ammo, 4);
    }

    #[test]
    fn the_autopilot_gets_somewhere() {
        let mut g = Game::new(7, false);
        g.start();
        run(&mut g, 40.0, true);
        assert!(g.cuts >= 7, "only {} cuts", g.cuts);
        assert!(g.meters() > 200 || g.phase == Phase::Dead);
    }
}
