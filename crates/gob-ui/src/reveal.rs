//! A flyout's entrance: the window's content fades in and slides from the edge it opens from,
//! as the system's tray flyouts do. The window itself shows at once but stays see-through until
//! the app says its content is ready, so starting up, the first layout and a resize to fit
//! happen out of sight, and the slide covers the rest.
//!
//! The viewport must be transparent (`ViewportBuilder::with_transparent(true)`) and the app's
//! clear colour fully transparent ([`Reveal::CLEAR`] from `eframe::App::clear_color`); the
//! content paints its own background (a panel frame). An app that can also hide the window from
//! the system's view while it gets ready (Windows: DWM cloaking) shows it when it calls
//! [`Reveal::start`].

use egui::emath::TSTransform;

/// Where the content slides in from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevealFrom {
    /// From below: a flyout above a bottom taskbar.
    Below,
    /// From above: a flyout under a top taskbar.
    Above,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Hidden,
    /// Started; the clock runs from the next frame.
    Starting,
    Running {
        elapsed: f32,
        last: f64,
    },
    Done,
}

/// One window's entrance. Keep it in the app; every frame take an [`Entrance`] from
/// [`Reveal::frame`] and put the whole window's content in [`Entrance::show`]; call
/// [`Reveal::start`] once the content is ready.
#[derive(Clone, Debug)]
pub struct Reveal {
    from: RevealFrom,
    animate: bool,
    state: State,
}

impl Reveal {
    /// The clear colour the window needs (fully transparent), for `eframe::App::clear_color`.
    pub const CLEAR: [f32; 4] = [0.0; 4];
    /// How long the entrance takes, in seconds.
    pub const DURATION: f32 = 0.18;
    /// How far the content slides, in points.
    pub const DISTANCE: f32 = 16.0;
    /// The most one frame moves the entrance on, in seconds: a slow first frame after showing
    /// (the window being composed for the first time) does not skip the animation.
    const MAX_STEP: f32 = 1.0 / 30.0;

    /// `animate` false (the system's animations are off): the content just appears when ready.
    pub fn new(from: RevealFrom, animate: bool) -> Self {
        Self {
            from,
            animate,
            state: State::Hidden,
        }
    }

    /// The content is ready: the entrance starts. Later calls change nothing.
    pub fn start(&mut self, ctx: &egui::Context) {
        if self.state == State::Hidden {
            self.state = if self.animate {
                State::Starting
            } else {
                State::Done
            };
            ctx.request_repaint();
        }
    }

    pub fn started(&self) -> bool {
        self.state != State::Hidden
    }

    /// Moves the entrance on to this frame; keeps repainting until it is over.
    pub fn frame(&mut self, ctx: &egui::Context) -> Entrance {
        let progress = self.step(ctx.input(|i| i.time));
        if matches!(self.state, State::Starting | State::Running { .. }) {
            ctx.request_repaint();
        }
        Entrance {
            progress,
            from: self.from,
        }
    }

    /// Moves the entrance on to `now` (seconds): its progress.
    fn step(&mut self, now: f64) -> f32 {
        match self.state {
            State::Hidden => 0.0,
            State::Done => 1.0,
            State::Starting => {
                self.state = State::Running {
                    elapsed: 0.0,
                    last: now,
                };
                0.0
            }
            State::Running { elapsed, last } => {
                let elapsed = elapsed + ((now - last) as f32).clamp(0.0, Self::MAX_STEP);
                let t = (elapsed / Self::DURATION).min(1.0);
                self.state = if t >= 1.0 {
                    State::Done
                } else {
                    State::Running { elapsed, last: now }
                };
                ease_out_cubic(t)
            }
        }
    }
}

/// One frame of an entrance (see [`Reveal::frame`]).
#[derive(Clone, Copy, Debug)]
pub struct Entrance {
    progress: f32,
    from: RevealFrom,
}

impl Entrance {
    /// 0 = not shown yet, 1 = fully in (eased).
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// Lays out `add_contents` as usual (so its size is known before it shows), painted with
    /// this frame's opacity and offset.
    pub fn show<R>(self, ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let p = self.progress;
        let toward = match self.from {
            RevealFrom::Below => 1.0,
            RevealFrom::Above => -1.0,
        };
        let shift =
            TSTransform::from_translation(egui::vec2(0.0, toward * Reveal::DISTANCE * (1.0 - p)));
        ui.with_visual_transform(shift, |ui| {
            ui.multiply_opacity(p);
            add_contents(ui)
        })
        .inner
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Starts `r` and runs `frames` frames `dt` seconds apart: the last progress.
    fn run(r: &mut Reveal, frames: usize, dt: f64) -> f32 {
        r.start(&egui::Context::default());
        (0..frames)
            .map(|i| r.step(i as f64 * dt))
            .last()
            .unwrap_or(0.0)
    }

    #[test]
    fn easing_runs_from_zero_to_one() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!(ease_out_cubic(0.5) > 0.5);
    }

    #[test]
    fn hidden_until_started() {
        let ctx = egui::Context::default();
        let mut r = Reveal::new(RevealFrom::Below, true);
        assert!(!r.started());
        assert_eq!(r.frame(&ctx).progress(), 0.0);
    }

    #[test]
    fn in_at_once_without_animations() {
        let ctx = egui::Context::default();
        let mut r = Reveal::new(RevealFrom::Above, false);
        r.start(&ctx);
        assert_eq!(r.frame(&ctx).progress(), 1.0);
    }

    #[test]
    fn done_after_its_duration_at_60_fps() {
        let mut r = Reveal::new(RevealFrom::Below, true);
        // 0.18 s at 60 fps is 11 frames, plus the one that starts the clock.
        assert!(run(&mut r, 6, 1.0 / 60.0) < 1.0);
        let mut r = Reveal::new(RevealFrom::Below, true);
        assert_eq!(run(&mut r, 13, 1.0 / 60.0), 1.0);
    }

    #[test]
    fn slow_frames_do_not_skip_it() {
        let mut r = Reveal::new(RevealFrom::Below, true);
        // Half a second per frame: still several frames in between.
        assert!(run(&mut r, 4, 0.5) < 1.0);
    }
}
