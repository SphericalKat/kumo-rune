//! Accelerated trackpad scroll physics for Linux/BSD windows, where libinput/Wayland send
//! raw unaccelerated axis deltas and Rune synthesizes momentum coasts.

use std::sync::Mutex;
use std::time::Instant;

use rune::{HostMomentum, ScrollMotion, ScrollPhysics, ScrollPhysicsBounds, TrackpadScrollPhysics};

/// Release speed (pt/s) below which input stays strictly 1.0x linear for precise nudges and
/// relaxed reading flicks.
const ACCEL_KNEE: f32 = 750.0;
/// Velocity scale (pt/s) controlling how rapidly gain ramps above [`ACCEL_KNEE`].
const ACCEL_SCALE: f32 = 1800.0;
/// Exponent of the acceleration curve above [`ACCEL_KNEE`].
const ACCEL_EXP: f32 = 1.25;
/// Hard ceiling (pt/s) on accelerated/stacked coast velocity.
const MAX_ACCEL_VEL: f32 = 18_000.0;
/// Exponential momentum decay rate (s^-1), slightly silkier than Rune's `2.002`.
const SCROLL_DECAY: f32 = 1.85;
/// In-bounds coast stop cutoff (pt/s), matching Rune's [`TrackpadScrollPhysics`].
const END_COAST_VEL: f32 = 1.0;
/// Critically damped rebound angular frequency (rad/s), matching Rune's [`TrackpadScrollPhysics`].
const REBOUND_OMEGA: f64 = 14.0;
/// Maximum velocity (pt/s) fed into the elastic wall rebound spring so high-speed coasts
/// stay within ~92 pt of overshoot instead of flying past the screen edge.
const MAX_WALL_IMPACT_VEL: f32 = 3500.0;
/// Maximum analytic boundary-crossing sub-steps per frame.
const MAX_BOUNDARY_SPLITS: u8 = 2;
/// Maximum pause (seconds) between consecutive same-direction flicks that still stack momentum.
const STACK_WINDOW: f64 = 0.40;
/// Fraction of prior momentum carried over before time decay when stacking consecutive flicks.
const STACK_CARRY: f32 = 0.75;
/// Decay rate (s^-1) applied to carried-over momentum across stacked flicks.
const STACK_DECAY: f64 = 2.0;

#[derive(Clone, Copy)]
struct LastCoast {
    at: Instant,
    offset: f64,
    velocity: f32,
    max: f64,
    view_len: f64,
}

/// Non-linear accelerated trackpad momentum with consecutive-flick stacking and capped wall
/// rebound overshoot. Delegates overscroll stretch/unstretch curves to [`TrackpadScrollPhysics`].
pub struct AcceleratedTrackpadPhysics {
    last: Mutex<Option<LastCoast>>,
}

impl AcceleratedTrackpadPhysics {
    pub fn new() -> Self {
        Self { last: Mutex::new(None) }
    }

    fn release_at(&self, offset: f64, velocity: f32, bounds: ScrollPhysicsBounds, now: Instant) -> ScrollMotion {
        let max = clean_non_neg(bounds.max);
        let view_len = clean_non_neg(bounds.view_len);
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if !velocity.is_finite() || velocity == 0.0 || !offset.is_finite() || offset < 0.0 || offset > max {
            *last = None;
            return ScrollMotion::new(offset, velocity, bounds);
        }

        let abs_v = velocity.abs();
        let gain = 1.0 + ((abs_v - ACCEL_KNEE).max(0.0) / ACCEL_SCALE).powf(ACCEL_EXP);
        let mut out_v = velocity.signum() * (abs_v * gain);

        if abs_v >= ACCEL_KNEE
            && let Some(prev) = *last
        {
            let elapsed = now.saturating_duration_since(prev.at).as_secs_f64();
            let same_viewport = (max - prev.max).abs() <= 1.0
                && (view_len - prev.view_len).abs() <= 1.0
                && (offset - prev.offset).abs() <= view_len.max(400.0) + 64.0;
            if elapsed < STACK_WINDOW && same_viewport && prev.velocity * out_v > 0.0 {
                out_v += prev.velocity * STACK_CARRY * (-STACK_DECAY * elapsed).exp() as f32;
            }
        }

        out_v = out_v.clamp(-MAX_ACCEL_VEL, MAX_ACCEL_VEL);
        *last = Some(LastCoast { at: now, offset, velocity: out_v, max, view_len });
        ScrollMotion::new(offset, out_v, bounds)
    }

    fn step_at(&self, motion: &mut ScrollMotion, dt: f32, now: Instant) -> (f64, f32, bool) {
        let max = clean_non_neg(motion.max);
        let before = if motion.offset.is_finite() { motion.offset } else { 0.0 };
        let start_edge = before.clamp(0.0, max);
        let mut v = if motion.velocity.is_finite() { motion.velocity } else { 0.0 };
        let dt64 = if dt.is_finite() && dt > 0.0 { f64::from(dt) } else { 0.0 };
        let allow_rubber = motion.allow_overscroll;

        let mut pos = before;
        if !allow_rubber && before != start_edge {
            pos = start_edge;
            v = 0.0;
        } else if dt64 == 0.0 {
            if before != start_edge {
                if (before - start_edge).abs() < 0.1 && v.abs() < 1.0 {
                    pos = start_edge;
                    v = 0.0;
                }
            } else {
                let outward = (before == 0.0 && v < 0.0) || (before == max && v > 0.0);
                let halt = if outward { !allow_rubber || v.abs() < 1.0 } else { v.abs() <= END_COAST_VEL };
                if halt {
                    v = 0.0;
                }
            }
        } else {
            let mut rem = dt64;
            let mut splits = 0u8;
            while rem > 0.0 && splits < MAX_BOUNDARY_SPLITS {
                splits += 1;
                let edge = pos.clamp(0.0, max);
                if pos != edge {
                    let prev_disp = pos - edge;
                    let b = f64::from(v) + REBOUND_OMEGA * prev_disp;
                    let (next_pos, next_v) = rebound_with(pos, v, edge, rem as f32, REBOUND_OMEGA);
                    let next_disp = next_pos - edge;
                    if max > 0.0 && prev_disp * next_disp <= 0.0 && prev_disp * b < 0.0 {
                        let t_cross = (-prev_disp / b).clamp(0.0, rem);
                        pos = edge;
                        v = (b * (-REBOUND_OMEGA * t_cross).exp()) as f32;
                        rem = (rem - t_cross).max(0.0);
                        if rem == 0.0 && v.abs() <= END_COAST_VEL {
                            v = 0.0;
                        }
                    } else {
                        pos = next_pos;
                        v = next_v;
                        if (pos - edge).abs() < 0.1 && v.abs() < 1.0 {
                            pos = edge;
                            v = 0.0;
                        }
                        rem = 0.0;
                    }
                } else {
                    let decay = (-SCROLL_DECAY * rem as f32).exp();
                    let next = pos + f64::from(v * (1.0 - decay) / SCROLL_DECAY);
                    let next_v = v * decay;
                    let hit = if v < 0.0 && next <= 0.0 {
                        Some(0.0)
                    } else if v > 0.0 && next >= max {
                        Some(max)
                    } else {
                        None
                    };
                    if let Some(target) = hit {
                        if !allow_rubber {
                            pos = target;
                            v = 0.0;
                        } else {
                            let dist = target - pos;
                            let v64 = f64::from(v);
                            let (t_hit, v_hit) = if dist == 0.0 || v64 == 0.0 {
                                (0.0, v)
                            } else {
                                let rate = f64::from(SCROLL_DECAY);
                                let ratio = (1.0 - (rate * dist) / v64).clamp(1e-12, 1.0);
                                ((-ratio.ln() / rate).clamp(0.0, rem), (v64 * ratio) as f32)
                            };
                            let post_dt = (rem - t_hit).max(0.0) as f32;
                            let capped_hit = v_hit.clamp(-MAX_WALL_IMPACT_VEL, MAX_WALL_IMPACT_VEL);
                            if post_dt > 0.0 {
                                (pos, v) = rebound_with(target, capped_hit, target, post_dt, REBOUND_OMEGA);
                                if (pos - target).abs() < 0.1 && v.abs() < 1.0 {
                                    pos = target;
                                    v = 0.0;
                                }
                            } else {
                                pos = target;
                                v = if capped_hit.abs() < 1.0 { 0.0 } else { capped_hit };
                            }
                        }
                    } else {
                        pos = next;
                        v = if next_v.abs() <= END_COAST_VEL { 0.0 } else { next_v };
                    }
                    rem = 0.0;
                }
            }
            if !pos.is_finite() {
                pos = start_edge;
            }
            if !v.is_finite() {
                v = 0.0;
            }
        }

        let moving = v.abs() >= END_COAST_VEL || pos < 0.0 || pos > max;
        let done = !moving;
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if !done && pos >= 0.0 && pos <= max && v.abs() >= END_COAST_VEL {
            *last =
                Some(LastCoast { at: now, offset: pos, velocity: v, max, view_len: clean_non_neg(motion.view_len) });
        } else {
            *last = None;
        }
        (pos, v, done)
    }
}

impl ScrollPhysics for AcceleratedTrackpadPhysics {
    #[inline]
    fn stretch(&self, pull: f64, view_len: f64) -> f64 {
        TrackpadScrollPhysics.stretch(pull, view_len)
    }

    #[inline]
    fn unstretch(&self, offset: f64, view_len: f64) -> f64 {
        TrackpadScrollPhysics.unstretch(offset, view_len)
    }

    fn release(&self, offset: f64, velocity: f32, bounds: ScrollPhysicsBounds) -> ScrollMotion {
        self.release_at(offset, velocity, bounds, Instant::now())
    }

    fn step(&self, motion: &mut ScrollMotion, dt: f32) -> (f64, f32, bool) {
        self.step_at(motion, dt, Instant::now())
    }

    #[inline]
    fn host_momentum(&self) -> HostMomentum {
        HostMomentum::Ignore
    }
}

#[inline]
fn clean_non_neg(v: f64) -> f64 {
    if v.is_finite() && v > 0.0 { v } else { 0.0 }
}

#[inline]
fn rebound_with(offset: f64, velocity: f32, target: f64, dt: f32, omega: f64) -> (f64, f32) {
    let dt = f64::from(dt);
    let displacement = offset - target;
    let b = f64::from(velocity) + omega * displacement;
    let decay = (-omega * dt).exp();
    (target + (displacement + b * dt) * decay, ((f64::from(velocity) - omega * b * dt) * decay) as f32)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn bounds(max: f64, view_len: f64) -> ScrollPhysicsBounds {
        ScrollPhysicsBounds { max, view_len, allow_overscroll: true }
    }

    fn coast_distance(physics: &impl ScrollPhysics, velocity: f32, b: ScrollPhysicsBounds) -> f64 {
        let mut m = physics.release(0.0, velocity, b);
        for _ in 0..600 {
            let (pos, vel, done) = physics.step(&mut m, 1.0 / 60.0);
            m.offset = pos;
            m.velocity = vel;
            if done {
                return pos;
            }
        }
        m.offset
    }

    #[test]
    fn slow_and_moderate_flicks_stay_unaccelerated() {
        let p = AcceleratedTrackpadPhysics::new();
        let t0 = Instant::now();
        let m_slow = p.release_at(0.0, 200.0, bounds(5000.0, 800.0), t0);
        assert_eq!(m_slow.velocity, 200.0);
        let p2 = AcceleratedTrackpadPhysics::new();
        let m_knee = p2.release_at(0.0, ACCEL_KNEE, bounds(5000.0, 800.0), t0);
        assert_eq!(m_knee.velocity, ACCEL_KNEE);
        let p3 = AcceleratedTrackpadPhysics::new();
        let m_neg = p3.release_at(100.0, -700.0, bounds(5000.0, 800.0), t0);
        assert_eq!(m_neg.velocity, -700.0);
        let p4 = AcceleratedTrackpadPhysics::new();
        let m_gentle = p4.release_at(0.0, 1000.0, bounds(5000.0, 800.0), t0);
        assert!(
            m_gentle.velocity >= 1000.0 && m_gentle.velocity < 1200.0,
            "1000 pt/s should accelerate gently with no sudden surge, got {}",
            m_gentle.velocity
        );
    }

    #[test]
    fn fast_flick_accelerates_and_coasts_farther() {
        let b = bounds(20_000.0, 800.0);
        let accel = AcceleratedTrackpadPhysics::new();
        let m = accel.release(0.0, 2500.0, b);
        assert!(m.velocity > 4500.0, "expected strong acceleration at 2500 pt/s, got {}", m.velocity);

        let d_accel = coast_distance(&AcceleratedTrackpadPhysics::new(), 2500.0, b);
        let d_plain = coast_distance(&TrackpadScrollPhysics, 2500.0, b);
        assert!(d_accel > d_plain * 2.0, "accelerated coast ({d_accel}) should far exceed plain ({d_plain})");
    }

    #[test]
    fn consecutive_flick_stacking_rules() {
        let t0 = Instant::now();
        let b = bounds(50_000.0, 800.0);

        // Same direction within window on matching viewport stacks.
        let p = AcceleratedTrackpadPhysics::new();
        let m1 = p.release_at(0.0, 1500.0, b, t0);
        let m2 = p.release_at(200.0, 1500.0, b, t0 + Duration::from_millis(120));
        assert!(m2.velocity > m1.velocity * 1.3, "expected stack: {} vs {}", m1.velocity, m2.velocity);

        // Opposite direction does not stack.
        let p_opp = AcceleratedTrackpadPhysics::new();
        let o1 = p_opp.release_at(1000.0, 1500.0, b, t0);
        let o2 = p_opp.release_at(1200.0, -1500.0, b, t0 + Duration::from_millis(120));
        assert!((o2.velocity - (-o1.velocity)).abs() < 0.01, "opposite flick must not stack: {}", o2.velocity);

        // Expired gap does not stack.
        let p_exp = AcceleratedTrackpadPhysics::new();
        let e1 = p_exp.release_at(0.0, 1500.0, b, t0);
        let e2 = p_exp.release_at(200.0, 1500.0, b, t0 + Duration::from_millis(450));
        assert!((e2.velocity - e1.velocity).abs() < 0.01, "expired flick must not stack: {}", e2.velocity);

        // Mismatched viewport bounds do not stack.
        let p_vp = AcceleratedTrackpadPhysics::new();
        let v1 = p_vp.release_at(0.0, 1500.0, b, t0);
        let v2 = p_vp.release_at(200.0, 1500.0, bounds(40_000.0, 800.0), t0 + Duration::from_millis(100));
        assert!((v2.velocity - v1.velocity).abs() < 0.01, "different max must not stack: {}", v2.velocity);

        // Large offset jump (e.g. second equal-sized pane) does not stack across panes.
        let p_pan = AcceleratedTrackpadPhysics::new();
        let a1 = p_pan.release_at(0.0, 1500.0, b, t0);
        let a2 = p_pan.release_at(1500.0, 1500.0, b, t0 + Duration::from_millis(100));
        assert!((a2.velocity - a1.velocity).abs() < 0.01, "distant offset must not stack: {}", a2.velocity);
    }

    #[test]
    fn brake_then_slow_nudge_does_not_rocket() {
        let p = AcceleratedTrackpadPhysics::new();
        let t0 = Instant::now();
        let b = bounds(20_000.0, 800.0);
        let mut m = ScrollMotion::new(500.0, 3500.0, b);
        let _ = p.step_at(&mut m, 1.0 / 60.0, t0);
        // Simulate catching/stopping the coast, then making a slow same-direction precision nudge 200 ms later.
        let nudge = p.release_at(560.0, 120.0, b, t0 + Duration::from_millis(200));
        assert_eq!(nudge.velocity, 120.0, "slow nudge after braking must stay 1.0x linear, got {}", nudge.velocity);
    }

    #[test]
    fn overscroll_release_does_not_amplify_velocity() {
        let t0 = Instant::now();
        let p = AcceleratedTrackpadPhysics::new();
        let m = p.release_at(-12.0, -1500.0, bounds(5000.0, 800.0), t0);
        assert_eq!(m.velocity, -1500.0);
        // Overscroll release also clears prior coast so next flick won't stack stale momentum.
        let p2 = AcceleratedTrackpadPhysics::new();
        let b = bounds(50_000.0, 800.0);
        let first = p2.release_at(0.0, 1000.0, b, t0);
        let _ = p2.release_at(-10.0, -500.0, b, t0 + Duration::from_millis(50));
        let after = p2.release_at(0.0, 1000.0, b, t0 + Duration::from_millis(100));
        assert!((after.velocity - first.velocity).abs() < 0.01);
    }

    #[test]
    fn high_speed_wall_impact_caps_overshoot_and_settles() {
        let p = AcceleratedTrackpadPhysics::new();
        let max = 1000.0;
        let mut m = ScrollMotion::new(980.0, 20_000.0, bounds(max, 800.0));
        let mut max_pos = m.offset;
        let mut settled = false;
        let mut t = Instant::now();
        for _ in 0..300 {
            t += Duration::from_millis(16);
            let (pos, vel, done) = p.step_at(&mut m, 1.0 / 60.0, t);
            m.offset = pos;
            m.velocity = vel;
            max_pos = max_pos.max(pos);
            if done {
                settled = true;
                assert!((pos - max).abs() < 1e-6, "should settle flush at max, got {pos}");
                assert_eq!(vel, 0.0);
                break;
            }
        }
        assert!(settled, "high-speed wall impact must settle");
        assert!(max_pos - max < 120.0, "overshoot should be capped < 120 pt, got {}", max_pos - max);
    }
}
