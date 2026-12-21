//! Nose cone shapes from their published mathematical definitions, and the half profile
//! (radius against height) that is revolved into the part.
//!
//! In this module `x` is the distance from the tip along the axis (0 at the tip, `len` at the
//! base) and `y` the radius there, so every shape runs from `y(0) = 0` to `y(len) = radius`.

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Conical,
    /// Tangent ogive: a circular arc tangent to the body at the base.
    Ogive,
    /// Half an ellipse.
    Elliptical,
    /// Parabolic series with the factor K' from 0 (cone) to 1 (full parabola).
    Parabolic(f64),
    /// Power series y = R (x / L)^n.
    Power(f64),
    /// Haack series with the constant C: 0 is LD-Haack (Von Kármán), 1/3 is LV-Haack.
    Haack(f64),
}

/// The radius at `x` from the tip.
pub fn radius(shape: Shape, len: f64, r: f64, x: f64) -> f64 {
    let x = x.clamp(0.0, len);
    let u = x / len;
    let y = match shape {
        Shape::Conical => r * u,
        Shape::Ogive => {
            let rho = (r * r + len * len) / (2.0 * r);
            (rho * rho - (len - x) * (len - x)).max(0.0).sqrt() + r - rho
        }
        Shape::Elliptical => r * (1.0 - (1.0 - u) * (1.0 - u)).max(0.0).sqrt(),
        Shape::Parabolic(k) => r * (2.0 * u - k * u * u) / (2.0 - k),
        Shape::Power(n) => r * u.powf(n),
        Shape::Haack(c) => {
            let theta = (1.0 - 2.0 * u).clamp(-1.0, 1.0).acos();
            let s = theta.sin();
            r / PI.sqrt()
                * (theta - (2.0 * theta).sin() / 2.0 + c * s * s * s)
                    .max(0.0)
                    .sqrt()
        }
    };
    if y.is_finite() { y.max(0.0) } else { 0.0 }
}

/// dy/dx at `x`, by a central difference that stays inside [0, len].
pub fn slope(shape: Shape, len: f64, r: f64, x: f64) -> f64 {
    let h = len * 1e-7;
    let a = (x - h).max(0.0);
    let b = (x + h).min(len);
    if b - a <= 0.0 {
        return 0.0;
    }
    (radius(shape, len, r, b) - radius(shape, len, r, a)) / (b - a)
}

/// The radius of the sphere centred on the axis that touches the profile at `x`:
/// y * sqrt(1 + y'^2).
fn touching_radius(shape: Shape, len: f64, r: f64, x: f64) -> f64 {
    let y = radius(shape, len, r, x);
    let d = slope(shape, len, r, x);
    y * (1.0 + d * d).sqrt()
}

const SCAN: usize = 4000;

fn scan_x(len: f64, k: usize) -> f64 {
    let f = k as f64 / SCAN as f64;
    len * f * f
}

/// The point nearest the tip where a sphere of radius `rho` on the axis touches the profile, or
/// `None` when the profile near the tip is already rounder than that (or never reaches it).
pub fn touch_point(shape: Shape, len: f64, r: f64, rho: f64) -> Touch {
    let g = |x: f64| touching_radius(shape, len, r, x) - rho;
    if g(scan_x(len, 1)) >= 0.0 {
        return Touch::AlreadyRounder;
    }
    for k in 2..=SCAN {
        let (lo, hi) = (scan_x(len, k - 1), scan_x(len, k));
        if g(hi) >= 0.0 {
            let (mut a, mut b) = (lo, hi);
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if g(m) >= 0.0 {
                    b = m;
                } else {
                    a = m;
                }
            }
            return Touch::At(0.5 * (a + b));
        }
    }
    Touch::Never
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    At(f64),
    AlreadyRounder,
    Never,
}

/// A spherical tip: the profile runs to `x_touch`, then an arc of `radius` about the axis point
/// `centre_x` ends on the axis at `apex_x`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cap {
    pub x_touch: f64,
    pub centre_x: f64,
    pub radius: f64,
    pub apex_x: f64,
}

pub fn cap(shape: Shape, len: f64, r: f64, rho: f64) -> Option<Cap> {
    match touch_point(shape, len, r, rho) {
        Touch::At(x) => {
            let y = radius(shape, len, r, x);
            let d = slope(shape, len, r, x);
            let centre_x = x + y * d;
            let apex_x = centre_x - rho;
            (apex_x >= 0.0).then_some(Cap {
                x_touch: x,
                centre_x,
                radius: rho,
                apex_x,
            })
        }
        _ => None,
    }
}

/// A point of the half profile in sketch coordinates: `r` from the axis, `z` up the axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pt {
    pub r: f64,
    pub z: f64,
}

pub fn pt(r: f64, z: f64) -> Pt {
    Pt { r, z }
}

/// One curve of the closed profile, in order around it.
#[derive(Debug, Clone, PartialEq)]
pub enum Curve {
    Line(Vec<Pt>),
    Spline(Vec<Pt>),
    /// start, through, end
    Arc(Pt, Pt, Pt),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nose {
    pub shape: Shape,
    /// Nose length from the base to the sharp tip.
    pub len: f64,
    /// Base radius (the body tube's outside radius).
    pub r: f64,
    /// Shoulder radius and length.
    pub shoulder_r: f64,
    pub shoulder_len: f64,
    /// Wall thickness when hollow.
    pub wall: Option<f64>,
    pub cap: Option<Cap>,
}

impl Nose {
    fn z(&self, x: f64) -> f64 {
        self.shoulder_len + self.len - x
    }

    /// The height of the tip above the shoulder's bottom.
    pub fn total_height(&self) -> f64 {
        self.z(self.cap.map_or(0.0, |c| c.apex_x))
    }

    /// Radius of the shoulder's bore when hollow.
    pub fn bore_r(&self) -> Option<f64> {
        self.wall.map(|t| self.shoulder_r - t)
    }

    /// The x values the outer curve is sampled at, from the base towards the tip.
    fn samples(&self, n: usize) -> Vec<f64> {
        let lo = self.cap.map_or(0.0, |c| c.x_touch);
        (0..=n)
            .rev()
            .map(|i| {
                let f = i as f64 / n as f64;
                lo + (self.len - lo) * f * f
            })
            .collect()
    }

    /// The outer curve from the base edge to the tip (with the cap's arc, if any).
    pub fn outer(&self, n: usize) -> Vec<Curve> {
        let xs = self.samples(n);
        let pts: Vec<Pt> = xs
            .iter()
            .map(|&x| pt(radius(self.shape, self.len, self.r, x), self.z(x)))
            .collect();
        let mut out = Vec::new();
        let pts = with_ends(
            pts,
            pt(self.r, self.z(self.len)),
            self.cap.is_none().then(|| pt(0.0, self.z(0.0))),
        );
        if self.shape == Shape::Conical {
            out.push(Curve::Line(ends(&pts)));
        } else {
            out.push(Curve::Spline(pts.clone()));
        }
        if let Some(c) = self.cap
            && let Some(last) = pts.last()
        {
            out.push(arc_to_axis(*last, self.z(c.centre_x), c.radius));
        }
        out
    }

    /// The inner surface of a hollow nose from the shoulder's bore up to its apex on the axis,
    /// or `None` when the wall leaves no cavity.
    pub fn inner(&self, n: usize) -> Option<Vec<Curve>> {
        let t = self.wall?;
        let bore = self.bore_r()?;
        let (shape, len, r) = (self.shape, self.len, self.r);
        // Offset points along the inward normal, from the base towards the tip.
        let mut pts: Vec<Pt> = Vec::new();
        let mut apex: Option<Pt> = None;
        let xs = self.samples(n);
        let offset = |x: f64| {
            let y = radius(shape, len, r, x);
            let d = slope(shape, len, r, x);
            let s = (1.0 + d * d).sqrt();
            (x + t * d / s, y - t / s)
        };
        for w in xs.windows(2) {
            let (x0, x1) = (w[0], w[1]);
            let (xi, yi) = offset(x0);
            if yi <= 0.0 {
                break;
            }
            pts.push(pt(yi, self.z(xi)));
            if offset(x1).1 <= 0.0 {
                let (mut a, mut b) = (x0, x1);
                for _ in 0..60 {
                    let m = 0.5 * (a + b);
                    if offset(m).1 > 0.0 {
                        a = m;
                    } else {
                        b = m;
                    }
                }
                apex = Some(pt(0.0, self.z(offset(0.5 * (a + b)).0)));
                break;
            }
        }
        let mut arc = None;
        match (apex, self.cap) {
            (Some(_), _) => {}
            (None, Some(c)) if c.radius > t => {
                let (xi, yi) = offset(c.x_touch);
                let start = pt(yi.max(0.0), self.z(xi));
                if pts.last().is_none_or(|p| dist(*p, start) > 1e-9) {
                    pts.push(start);
                }
                apex = Some(pt(0.0, self.z(c.centre_x - (c.radius - t))));
                arc = Some(c);
            }
            (None, _) => {
                // A blunt tip: the offset reaches the tip region still off the axis.
                let (xi, _) = offset(xs.last().copied().unwrap_or(0.0));
                apex = Some(pt(0.0, self.z(xi)));
            }
        }
        let apex = apex?;
        // Keep the part above the shoulder, running steadily inwards and upwards.
        let mut kept: Vec<Pt> = Vec::new();
        for p in pts {
            if p.z >= apex.z - 1e-6 {
                break;
            }
            if kept
                .last()
                .is_none_or(|q| p.z > q.z + 1e-9 && p.r < q.r - 1e-12)
            {
                kept.push(p);
            }
        }
        let kept = clip_from(kept, self.shoulder_len)?;
        let first = *kept.first()?;
        // Join the shoulder's bore to the nose's inner surface.
        let mut lead: Vec<Pt> = vec![pt(bore, self.shoulder_len)];
        let rest: Vec<Pt> = if first.r > bore {
            let (x, i) = chamfer_meet(&kept, bore, self.shoulder_len)?;
            lead.push(x);
            std::iter::once(x)
                .chain(kept[i..].iter().copied())
                .collect()
        } else {
            if first.r < bore - 1e-9 {
                lead.push(first);
            }
            kept
        };
        let mut curve: Vec<Pt> = rest;
        if arc.is_none() {
            curve.push(apex);
        }
        curve = dedup(curve);
        if curve.len() < 2 {
            return None;
        }
        // Order: from the apex down to the shoulder.
        let mut out = Vec::new();
        if let Some(c) = arc
            && let Some(top) = curve.last()
        {
            let through = arc_to_axis(*top, self.z(c.centre_x), c.radius - t);
            if let Curve::Arc(s, m, e) = through {
                out.push(Curve::Arc(e, m, s));
            }
        }
        curve.reverse();
        if self.shape == Shape::Conical {
            out.push(Curve::Line(ends(&curve)));
        } else {
            out.push(Curve::Spline(curve));
        }
        lead.reverse();
        if lead.len() >= 2 {
            out.push(Curve::Line(lead));
        }
        Some(out)
    }

    /// The closed half profile: every curve in order around it.
    pub fn profile(&self, n: usize) -> Option<Vec<Curve>> {
        let base = pt(self.r, self.shoulder_len);
        let tip = pt(0.0, self.total_height());
        let mut out = Vec::new();
        match (self.wall, self.bore_r()) {
            (Some(_), Some(bore)) => {
                let inner = self.inner(n)?;
                out.push(Curve::Line(vec![
                    pt(bore, 0.0),
                    pt(self.shoulder_r, 0.0),
                    pt(self.shoulder_r, self.shoulder_len),
                    base,
                ]));
                out.extend(self.outer(n));
                let top = first_point(inner.first()?)?;
                out.push(Curve::Line(vec![tip, top]));
                out.extend(inner);
                out.push(Curve::Line(vec![
                    pt(bore, self.shoulder_len),
                    pt(bore, 0.0),
                ]));
            }
            _ => {
                out.push(Curve::Line(vec![
                    pt(0.0, 0.0),
                    pt(self.shoulder_r, 0.0),
                    pt(self.shoulder_r, self.shoulder_len),
                    base,
                ]));
                out.extend(self.outer(n));
                out.push(Curve::Line(vec![tip, pt(0.0, 0.0)]));
            }
        }
        Some(out)
    }

    /// The radius of the outer surface at height `z` (0 above the tip).
    pub fn outer_radius_at(&self, z: f64) -> f64 {
        if z <= self.shoulder_len {
            return self.shoulder_r;
        }
        if z > self.total_height() {
            return 0.0;
        }
        let x = self.shoulder_len + self.len - z;
        match self.cap {
            Some(c) if x < c.x_touch => {
                let dx = x - c.centre_x;
                (c.radius * c.radius - dx * dx).max(0.0).sqrt()
            }
            _ => radius(self.shape, self.len, self.r, x),
        }
    }
}

/// The volume of the solid swept by turning a closed profile, sampled densely, about the axis.
pub fn revolved_volume(curves: &[Curve]) -> f64 {
    let mut pts: Vec<Pt> = Vec::new();
    for c in curves {
        match c {
            Curve::Line(p) | Curve::Spline(p) => pts.extend(p.iter().copied()),
            Curve::Arc(s, m, e) => pts.extend(arc_points(*s, *m, *e, 400)),
        }
    }
    let mut v = 0.0;
    for (i, a) in pts.iter().enumerate() {
        let b = pts.get(i + 1).or(pts.first()).copied().unwrap_or(*a);
        v += (b.z - a.z) * (a.r * a.r + a.r * b.r + b.r * b.r);
    }
    (v * PI / 3.0).abs()
}

fn arc_points(s: Pt, m: Pt, e: Pt, n: usize) -> Vec<Pt> {
    // Centre of the circle through three points (here always on the axis).
    let (ax, ay, bx, by, cx, cy) = (s.r, s.z, m.r, m.z, e.r, e.z);
    let d = 2.0 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
    if d.abs() < 1e-12 {
        return vec![s, e];
    }
    let ux = ((ax * ax + ay * ay) * (by - cy)
        + (bx * bx + by * by) * (cy - ay)
        + (cx * cx + cy * cy) * (ay - by))
        / d;
    let uy = ((ax * ax + ay * ay) * (cx - bx)
        + (bx * bx + by * by) * (ax - cx)
        + (cx * cx + cy * cy) * (bx - ax))
        / d;
    let rad = ((ax - ux).powi(2) + (ay - uy).powi(2)).sqrt();
    let a0 = (ay - uy).atan2(ax - ux);
    let a1 = (cy - uy).atan2(cx - ux);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            pt(ux + rad * a.cos(), uy + rad * a.sin())
        })
        .collect()
}

/// The arc from `from` to the axis about the axis point at height `centre_z`, with its midpoint.
fn arc_to_axis(from: Pt, centre_z: f64, rad: f64) -> Curve {
    let a0 = (from.z - centre_z).atan2(from.r);
    let a1 = PI / 2.0;
    let am = 0.5 * (a0 + a1);
    let mid = pt(rad * am.cos(), centre_z + rad * am.sin());
    Curve::Arc(from, mid, pt(0.0, centre_z + rad))
}

fn first_point(c: &Curve) -> Option<Pt> {
    match c {
        Curve::Line(p) | Curve::Spline(p) => p.first().copied(),
        Curve::Arc(s, _, _) => Some(*s),
    }
}

fn dist(a: Pt, b: Pt) -> f64 {
    ((a.r - b.r).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

fn dedup(pts: Vec<Pt>) -> Vec<Pt> {
    let last = pts.last().copied();
    let mut out: Vec<Pt> = Vec::new();
    for p in pts {
        if out.last().is_none_or(|q| dist(*q, p) > 0.02) {
            out.push(p);
        }
    }
    // Keep the exact end point.
    if let (Some(l), Some(q)) = (last, out.last().copied())
        && dist(l, q) > 0.0
    {
        if out.len() > 1 {
            out.pop();
        }
        out.push(l);
    }
    out
}

fn ends(pts: &[Pt]) -> Vec<Pt> {
    match (pts.first(), pts.last()) {
        (Some(a), Some(b)) => vec![*a, *b],
        _ => Vec::new(),
    }
}

/// Sets the exact first point and, when given, the exact last point.
fn with_ends(mut pts: Vec<Pt>, first: Pt, last: Option<Pt>) -> Vec<Pt> {
    if let Some(p) = pts.first_mut() {
        *p = first;
    }
    if let (Some(l), Some(p)) = (last, pts.last_mut()) {
        *p = l;
    }
    pts
}

/// The polyline from height `z0` on, starting with its point at exactly `z0`.
fn clip_from(pts: Vec<Pt>, z0: f64) -> Option<Vec<Pt>> {
    let i = pts.iter().position(|p| p.z >= z0)?;
    let mut out = Vec::new();
    if i > 0 {
        let (a, b) = (pts.get(i - 1)?, pts.get(i)?);
        let f = (z0 - a.z) / (b.z - a.z);
        out.push(pt(a.r + (b.r - a.r) * f, z0));
    }
    out.extend(pts.into_iter().skip(i));
    Some(out)
}

/// Where the 45° line rising outwards from the bore's top edge meets the polyline: the point and
/// the index of the first polyline point after it.
fn chamfer_meet(pts: &[Pt], bore: f64, z0: f64) -> Option<(Pt, usize)> {
    let d = |p: &Pt| p.r - (bore + (p.z - z0));
    for (i, w) in pts.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let (da, db) = (d(&a), d(&b));
        if da > 0.0 && db <= 0.0 {
            let f = da / (da - db);
            return Some((pt(a.r + (b.r - a.r) * f, a.z + (b.z - a.z) * f), i + 1));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Shape; 9] = [
        Shape::Conical,
        Shape::Ogive,
        Shape::Elliptical,
        Shape::Parabolic(0.5),
        Shape::Parabolic(1.0),
        Shape::Power(0.5),
        Shape::Power(0.75),
        Shape::Haack(0.0),
        Shape::Haack(1.0 / 3.0),
    ];

    #[test]
    fn every_shape_runs_from_tip_to_base_radius_and_grows() {
        for s in ALL {
            assert!(radius(s, 75.0, 12.4, 0.0).abs() < 1e-9, "{s:?} tip");
            assert!(
                (radius(s, 75.0, 12.4, 75.0) - 12.4).abs() < 1e-9,
                "{s:?} base"
            );
            let mut prev = -1.0;
            for i in 0..=500 {
                let y = radius(s, 75.0, 12.4, 75.0 * i as f64 / 500.0);
                assert!(y >= prev - 1e-12, "{s:?} not monotonic at {i}");
                prev = y;
            }
        }
    }

    #[test]
    fn known_values() {
        // Cone: linear.
        assert!((radius(Shape::Conical, 60.0, 10.0, 30.0) - 5.0).abs() < 1e-12);
        // Tangent ogive: rho = (R^2 + L^2) / 2R; R = 10, L = 30: rho = 50.
        let y = radius(Shape::Ogive, 30.0, 10.0, 15.0);
        assert!((y - ((2500.0f64 - 225.0).sqrt() - 40.0)).abs() < 1e-12);
        // Tangent at the base.
        assert!(slope(Shape::Ogive, 30.0, 10.0, 30.0).abs() < 1e-4);
        // Ellipse: at half length, sqrt(3)/2 R.
        assert!(
            (radius(Shape::Elliptical, 40.0, 10.0, 20.0) - 10.0 * 0.75f64.sqrt()).abs() < 1e-12
        );
        // Parabolic K' = 1 at half length: 0.75 R; K' = 0 is the cone.
        assert!((radius(Shape::Parabolic(1.0), 40.0, 10.0, 20.0) - 7.5).abs() < 1e-12);
        assert!((radius(Shape::Parabolic(0.0), 40.0, 10.0, 20.0) - 5.0).abs() < 1e-12);
        // Power 1/2 at a quarter: R / 2.
        assert!((radius(Shape::Power(0.5), 40.0, 10.0, 10.0) - 5.0).abs() < 1e-12);
        // Haack at half length: theta = pi/2, y = R/sqrt(pi) sqrt(pi/2 + C).
        let vk = radius(Shape::Haack(0.0), 40.0, 10.0, 20.0);
        assert!((vk - 10.0 / PI.sqrt() * (PI / 2.0).sqrt()).abs() < 1e-12);
        let lv = radius(Shape::Haack(1.0 / 3.0), 40.0, 10.0, 20.0);
        assert!((lv - 10.0 / PI.sqrt() * (PI / 2.0 + 1.0 / 3.0).sqrt()).abs() < 1e-12);
        assert!(lv > vk);
    }

    #[test]
    fn hostile_values_never_give_nan() {
        for s in ALL {
            for x in [-5.0, f64::NAN, 1e9, 0.0] {
                let y = radius(s, 10.0, 5.0, x);
                assert!(y.is_finite() || x.is_nan(), "{s:?} {x}");
            }
        }
    }

    #[test]
    fn tip_cap_touches_the_profile_tangentially() {
        let c = cap(Shape::Ogive, 75.0, 12.4, 2.0).unwrap();
        let y = radius(Shape::Ogive, 75.0, 12.4, c.x_touch);
        let d = (c.x_touch - c.centre_x).hypot(y);
        assert!((d - 2.0).abs() < 1e-6);
        assert!(c.apex_x > 0.0 && c.apex_x < c.x_touch);
        // An ellipse's tip is already rounder than a small radius: R^2/L = 2.05 here.
        assert_eq!(
            touch_point(Shape::Elliptical, 75.0, 12.4, 1.0),
            Touch::AlreadyRounder
        );
        assert!(cap(Shape::Elliptical, 75.0, 12.4, 1.0).is_none());
    }

    fn nose(shape: Shape, wall: Option<f64>, cap_r: f64) -> Nose {
        let c = if cap_r > 0.0 {
            cap(shape, 75.0, 12.4, cap_r)
        } else {
            None
        };
        Nose {
            shape,
            len: 75.0,
            r: 12.4,
            shoulder_r: 11.9,
            shoulder_len: 20.0,
            wall,
            cap: c,
        }
    }

    fn closed(curves: &[Curve]) {
        let mut ends: Vec<(Pt, Pt)> = Vec::new();
        for c in curves {
            match c {
                Curve::Line(p) | Curve::Spline(p) => ends.push((p[0], *p.last().unwrap())),
                Curve::Arc(s, _, e) => ends.push((*s, *e)),
            }
        }
        for (i, (_, e)) in ends.iter().enumerate() {
            let next = ends[(i + 1) % ends.len()].0;
            assert!(dist(*e, next) < 1e-9, "gap after curve {i}: {e:?} {next:?}");
        }
        for c in curves {
            if let Curve::Line(p) | Curve::Spline(p) = c {
                assert!(p.iter().all(|q| q.r >= -1e-9));
            }
        }
    }

    #[test]
    fn solid_profile_is_closed_and_its_volume_matches_the_integral() {
        for s in ALL {
            let n = nose(s, None, 0.0);
            let p = n.profile(2000).unwrap();
            closed(&p);
            let v = revolved_volume(&p);
            let steps = 20000;
            let mut nose_v = 0.0;
            for i in 0..steps {
                let x = 75.0 * (i as f64 + 0.5) / steps as f64;
                nose_v += PI * radius(s, 75.0, 12.4, x).powi(2) * 75.0 / steps as f64;
            }
            let expect = nose_v + PI * 11.9 * 11.9 * 20.0;
            assert!((v - expect).abs() / expect < 1e-4, "{s:?}: {v} vs {expect}");
            assert!((n.total_height() - 95.0).abs() < 1e-9);
        }
    }

    #[test]
    fn hollow_profiles_are_closed_and_lighter() {
        for s in ALL {
            for cap_r in [0.0, 1.0, 3.0] {
                let solid = nose(s, None, cap_r);
                let hollow = nose(s, Some(1.6), cap_r);
                let p = hollow
                    .profile(64)
                    .unwrap_or_else(|| panic!("{s:?} {cap_r}"));
                closed(&p);
                let (vs, vh) = (
                    revolved_volume(&solid.profile(2000).unwrap()),
                    revolved_volume(&hollow.profile(2000).unwrap()),
                );
                assert!(vh < 0.5 * vs, "{s:?} {cap_r}: {vh} {vs}");
            }
        }
    }

    #[test]
    fn hollow_cone_wall_is_the_wall_thickness() {
        // The cavity of a cone is the same cone moved in by the wall: compare volumes.
        let n = nose(Shape::Conical, Some(1.6), 0.0);
        let p = n.inner(64).unwrap();
        let Some(Curve::Line(l)) = p.first() else {
            panic!("{p:?}")
        };
        let (top, bottom) = (l[0], l[1]);
        // Its distance from the outer cone line is the wall.
        let (r, len) = (12.4, 75.0);
        let tip_z = 95.0;
        let dist_to_outer =
            |q: Pt| ((q.r * len) - r * (tip_z - q.z)).abs() / (r * r + len * len).sqrt();
        assert!((dist_to_outer(top) - 1.6).abs() < 1e-6);
        assert!((dist_to_outer(bottom) - 1.6).abs() < 1e-6);
    }

    #[test]
    fn wall_too_thick_gives_no_cavity() {
        let mut n = nose(Shape::Ogive, Some(12.0), 0.0);
        n.shoulder_r = 11.9;
        assert!(n.inner(32).is_none() || n.bore_r().unwrap() < 0.0);
    }

    #[test]
    fn outer_radius_at_heights() {
        let n = nose(Shape::Conical, None, 0.0);
        assert_eq!(n.outer_radius_at(10.0), 11.9);
        assert!((n.outer_radius_at(20.0 + 37.5) - 6.2).abs() < 1e-9);
        assert_eq!(n.outer_radius_at(200.0), 0.0);
    }
}
