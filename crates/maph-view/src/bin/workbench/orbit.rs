//! The keyboard orbit shared by the volume and glyph hosts.

use bevy::prelude::*;

/// Put the keyboard orbit back to its neutral pose (called on scene enter).
pub fn reset_orbit(mut orbit: ResMut<Orbit>) {
    *orbit = Orbit::default();
}

/// The orbit offsets the keyboard accumulates; a host adds them to its own base camera.
#[derive(Resource, Debug)]
pub struct Orbit {
    /// The yaw offset, in radians.
    pub yaw: f32,
    /// The pitch offset, in radians.
    pub pitch: f32,
    /// The distance multiplier.
    pub zoom: f32,
}

impl Default for Orbit {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
        }
    }
}

impl Orbit {
    /// Apply one frame of WASD, Q/E, Shift, and R.
    pub fn step(&mut self, dt: f32, keys: &ButtonInput<KeyCode>) {
        let fast = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let step = 1.1 * dt * if fast { 3.0 } else { 1.0 };
        if keys.pressed(KeyCode::KeyA) {
            self.yaw -= step;
        }
        if keys.pressed(KeyCode::KeyD) {
            self.yaw += step;
        }
        if keys.pressed(KeyCode::KeyW) {
            self.pitch = (self.pitch + step).clamp(-1.45, 1.45);
        }
        if keys.pressed(KeyCode::KeyS) {
            self.pitch = (self.pitch - step).clamp(-1.45, 1.45);
        }
        if keys.pressed(KeyCode::KeyQ) {
            self.zoom = (self.zoom + step).clamp(0.55, 2.2);
        }
        if keys.pressed(KeyCode::KeyE) {
            self.zoom = (self.zoom - step).clamp(0.55, 2.2);
        }
        if keys.just_pressed(KeyCode::KeyR) {
            *self = Self::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasd_and_zoom_move_the_orbit() {
        let mut orbit = Orbit::default();
        let mut keys = ButtonInput::<KeyCode>::default();

        keys.press(KeyCode::KeyD);
        orbit.step(1.0, &keys);
        assert!(orbit.yaw > 0.0, "D turns right: {orbit:?}");

        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyW);
        orbit.step(1.0, &keys);
        assert!(orbit.pitch > 0.0, "W pitches up: {orbit:?}");

        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyE);
        orbit.step(1.0, &keys);
        assert!(orbit.zoom < 1.0, "E zooms in: {orbit:?}");

        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyR);
        orbit.step(1.0, &keys);
        assert_eq!(orbit.zoom, 1.0, "R resets: {orbit:?}");
        assert_eq!(orbit.yaw, 0.0);
        assert_eq!(orbit.pitch, 0.0);
    }
}
