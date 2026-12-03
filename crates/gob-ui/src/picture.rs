//! A picture of a device with callouts: the picture in the middle, a column of cards on each
//! side (and a row above and below when cards go there), and an elbow leader line from every
//! card to its spot on the picture. Each card can be hovered, clicked and dropped on
//! (`Response::dnd_release_payload`), and with [`DevicePicture::movable_cards`] dragged to
//! another place: up or down a column, along a row, or to another side.
//!
//! The app brings the picture (any [`egui::Image`]: a photo or a rasterized drawing), its size in
//! the units the spots use (pixels of a photo, the viewBox of a drawing) and the cards' texts.

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::theme::accent;
use crate::tokens::{RADIUS, SPACE_L, SPACE_S, SPACE_XS};

/// Where a card goes: a column beside the picture or a row over or under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalloutSide {
    Left,
    Right,
    Top,
    Bottom,
}

/// One card and its spot.
#[derive(Debug, Clone)]
pub struct Callout {
    /// The spot, in picture units.
    pub at: Pos2,
    pub side: CalloutSide,
    pub title: String,
    /// One line each under the title (what the control does, its inputs).
    pub lines: Vec<String>,
    /// A heading over a run of cards on the same side ("Base buttons"); cards of one group
    /// should be next to each other in the list.
    pub group: Option<String>,
    /// Drawn in the accent color (the control is held now, or selected).
    pub lit: bool,
    /// Where the card was placed by hand, in picture units: its top in a column (it may lie
    /// above or below the picture), its left in a row; `None` = as near its spot as the cards
    /// before it allow.
    pub place: Option<f32>,
}

/// What the picture did this frame.
pub struct PictureResponse {
    pub response: egui::Response,
    /// One per callout, in the order given: the card and its spot together.
    pub callouts: Vec<egui::Response>,
    /// The callout under the pointer.
    pub hovered: Option<usize>,
    /// Where the picture is drawn and how picture units map onto the screen.
    pub picture: Rect,
    pub scale: f32,
    /// A card dropped this frame after a drag: which, its side and where in picture units
    /// (for [`Callout::place`]).
    pub moved: Option<(usize, CalloutSide, f32)>,
}

impl PictureResponse {
    /// The first callout clicked this frame.
    pub fn clicked(&self) -> Option<usize> {
        self.callouts.iter().position(egui::Response::clicked)
    }

    /// A screen position as picture units.
    pub fn to_picture(&self, pos: Pos2) -> Pos2 {
        Pos2::ZERO + (pos - self.picture.min) / self.scale
    }
}

/// The widget. Fills the available width; the height follows the picture.
pub struct DevicePicture<'a> {
    id: egui::Id,
    image: egui::Image<'a>,
    size: Vec2,
    callouts: &'a [Callout],
    caption: Option<&'a str>,
    max_height: f32,
    extent: Option<Rect>,
    margin: f32,
    draggable: bool,
    movable_cards: bool,
}

const COLUMN_MIN: f32 = 130.0;
const COLUMN_MAX: f32 = 230.0;
const SPOT_RADIUS: f32 = 6.0;

impl<'a> DevicePicture<'a> {
    /// `size` = the picture's size in the units of the callouts' spots.
    pub fn new(
        id_salt: impl std::hash::Hash + std::fmt::Debug,
        image: egui::Image<'a>,
        size: Vec2,
        callouts: &'a [Callout],
    ) -> Self {
        Self {
            id: egui::Id::unique(("device-picture", id_salt)),
            image,
            size,
            callouts,
            caption: None,
            max_height: f32::INFINITY,
            extent: None,
            margin: 0.0,
            draggable: false,
            movable_cards: false,
        }
    }

    /// A small line under the picture (where the picture comes from).
    pub fn caption(mut self, caption: Option<&'a str>) -> Self {
        self.caption = caption;
        self
    }

    /// The picture is never taller than this (the cards may still reach further).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    /// What has to show in the middle, in picture units, when the app draws things beside the
    /// picture (controls moved off it): the picture is made smaller to leave room for them, and
    /// the cards' lines bend just outside this area. Default: the picture.
    pub fn extent(mut self, extent: Rect) -> Self {
        self.extent = Some(extent);
        self
    }

    /// Room in points around the [`Self::extent`] for what the app draws there at a fixed size
    /// (a glyph centered on its edge), so the cards never cover it. Default: none.
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = margin.max(0.0);
        self
    }

    /// The spots can be dragged (`callouts[i].dragged()`, the pointer through
    /// [`PictureResponse::to_picture`]): for placing them.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// The cards can be dragged up and down and to the other side
    /// ([`PictureResponse::moved`]).
    pub fn movable_cards(mut self, movable: bool) -> Self {
        self.movable_cards = movable;
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> PictureResponse {
        let width = ui.available_width();
        let column = (width * 0.26).clamp(COLUMN_MIN, COLUMN_MAX);
        let middle = (width - 2.0 * (column + SPACE_S)).max(80.0);
        let extent = self
            .extent
            .unwrap_or(Rect::from_min_size(Pos2::ZERO, self.size));
        let margin = self.margin.min((middle - 40.0).max(0.0) / 2.0);
        let scale = ((middle - 2.0 * margin) / extent.width().max(1.0))
            .min(self.max_height / extent.height().max(1.0))
            .max(0.01);
        // What is shown: the extent and the margin around it.
        let shown_size = extent.size() * scale + Vec2::splat(2.0 * margin);

        let small = FontId::proportional(ui.text_style_height(&egui::TextStyle::Small) + 1.0);
        let body = egui::TextStyle::Body.resolve(ui.style());
        let line_h = ui.fonts_mut(|f| f.row_height(&small));
        let title_h = ui.fonts_mut(|f| f.row_height(&body));
        let pad = SPACE_XS + 2.0;
        let card_h = |c: &Callout| title_h + c.lines.len() as f32 * line_h + 2.0 * pad;
        let group_h = line_h + SPACE_XS;
        let caption_h = if self.caption.is_some() {
            line_h + SPACE_S
        } else {
            0.0
        };
        let on = |side: CalloutSide| -> Vec<usize> {
            (0..self.callouts.len())
                .filter(|&i| self.callouts[i].side == side)
                .collect()
        };
        let row_h = |ids: &[usize]| {
            ids.iter()
                .map(|&i| card_h(&self.callouts[i]))
                .fold(0.0, f32::max)
        };
        let (top_row, bottom_row) = (on(CalloutSide::Top), on(CalloutSide::Bottom));
        let top_h = row_h(&top_row);
        let bottom_h = row_h(&bottom_row);
        // Offsets from the widget's top left: the shown area (the picture and whatever is drawn
        // beside it) centered under the top row, picture unit 0,0 where it falls in it.
        let shown_top = if top_row.is_empty() {
            0.0
        } else {
            top_h + SPACE_L
        };
        let shown_left = (width - shown_size.x) / 2.0;
        let origin = Vec2::new(
            shown_left + margin - extent.min.x * scale,
            shown_top + margin - extent.min.y * scale,
        );

        // Cards stacked per side in the order of their spots, each as near its spot's height
        // as the cards above allow; a card placed by hand stays where it was put and the others
        // go around it.
        let want = |c: &Callout| match c.place {
            Some(y) => (origin.y + y * scale).max(shown_top),
            None => origin.y + c.at.y * scale - card_h(c) / 2.0,
        };
        let mut tops = vec![0.0; self.callouts.len()];
        let mut heading = vec![false; self.callouts.len()];
        let mut bottom = shown_top + shown_size.y + caption_h;
        for side in [CalloutSide::Left, CalloutSide::Right] {
            let mut order = on(side);
            order.sort_by(|&a, &b| {
                let (a, b) = (&self.callouts[a], &self.callouts[b]);
                want(a).total_cmp(&want(b))
            });
            group_runs(&mut order, self.callouts);
            let placed: Vec<(f32, f32)> = order
                .iter()
                .map(|&i| &self.callouts[i])
                .filter(|c| c.place.is_some())
                .map(|c| (want(c), want(c) + card_h(c)))
                .collect();
            let mut next = shown_top;
            let mut last_group: Option<&str> = None;
            for &i in &order {
                let c = &self.callouts[i];
                let group = c.group.as_deref();
                if group.is_some() && group != last_group {
                    heading[i] = true;
                    next += group_h;
                }
                last_group = group;
                let h = card_h(c);
                if c.place.is_some() {
                    tops[i] = want(c);
                    bottom = bottom.max(tops[i] + h);
                    continue;
                }
                let mut top = want(c).max(next);
                while let Some(&(_, end)) = placed
                    .iter()
                    .find(|&&(start, end)| top < end + SPACE_XS && top + h + SPACE_XS > start)
                {
                    top = end + SPACE_XS;
                }
                tops[i] = top;
                next = top + h + SPACE_XS;
            }
            bottom = bottom.max(next);
        }
        // The rows above and below: cards side by side in the order of their spots, each as
        // near over (under) its spot as the cards before allow, narrower when many.
        let bottom_top = bottom + SPACE_L;
        let row_card = |n: usize| {
            column.min((width - n.saturating_sub(1) as f32 * SPACE_XS) / n.max(1) as f32)
        };
        let mut lefts = vec![0.0; self.callouts.len()];
        for ids in [&top_row, &bottom_row] {
            let w = row_card(ids.len());
            let want_x = |c: &Callout| match c.place {
                Some(x) => (origin.x + x * scale).clamp(0.0, (width - w).max(0.0)),
                None => origin.x + c.at.x * scale - w / 2.0,
            };
            let mut order = ids.clone();
            order.sort_by(|&a, &b| want_x(&self.callouts[a]).total_cmp(&want_x(&self.callouts[b])));
            let placed: Vec<f32> = order
                .iter()
                .map(|&i| &self.callouts[i])
                .filter(|c| c.place.is_some())
                .map(want_x)
                .collect();
            let mut next = 0.0f32;
            for &i in &order {
                let c = &self.callouts[i];
                if c.place.is_some() {
                    lefts[i] = want_x(c);
                    continue;
                }
                let mut x = want_x(c).max(next);
                while let Some(&start) = placed
                    .iter()
                    .find(|&&start| x < start + w + SPACE_XS && x + w + SPACE_XS > start)
                {
                    x = start + w + SPACE_XS;
                }
                lefts[i] = x;
                next = x + w + SPACE_XS;
            }
            // Past the right edge: the row moves back left as far as it can.
            let over = next - SPACE_XS - width;
            if over > 0.0 {
                for &i in order.iter().filter(|&&i| self.callouts[i].place.is_none()) {
                    lefts[i] = (lefts[i] - over).max(0.0);
                }
            }
        }
        let height = if bottom_row.is_empty() {
            bottom
        } else {
            bottom_top + bottom_h
        };
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        let picture = Rect::from_min_size(rect.min + origin, self.size * scale);
        let shown = Rect::from_min_size(rect.min + Vec2::new(shown_left, shown_top), shown_size);
        self.image.paint_at(ui, picture);
        let painter = ui.painter_at(rect.expand(SPOT_RADIUS));
        if let Some(caption) = self.caption {
            painter.text(
                Pos2::new(shown.center().x, shown.bottom() + SPACE_XS),
                Align2::CENTER_TOP,
                caption,
                small.clone(),
                ui.visuals().weak_text_color(),
            );
        }

        let visuals = ui.visuals();
        let accent = accent(ui);
        let line = visuals
            .widgets
            .noninteractive
            .fg_stroke
            .color
            .gamma_multiply(0.55);
        let card_fill = visuals.faint_bg_color;
        let text = visuals.text_color();
        let weak = visuals.weak_text_color();
        let pointer = ui.ctx().pointer_hover_pos();

        // The cards and spots first, so the card being dragged can be drawn over the others.
        let grab_id = self.id.with("grab");
        let mut callouts = Vec::with_capacity(self.callouts.len());
        let mut cards = Vec::with_capacity(self.callouts.len());
        let mut sides = Vec::with_capacity(self.callouts.len());
        let mut hovered = None;
        let mut dragging = None;
        let mut moved = None;
        let card_rect = |side: CalloutSide, i: usize, h: f32| match side {
            CalloutSide::Left => {
                Rect::from_min_size(rect.min + Vec2::new(0.0, tops[i]), Vec2::new(column, h))
            }
            CalloutSide::Right => Rect::from_min_size(
                rect.min + Vec2::new(width - column, tops[i]),
                Vec2::new(column, h),
            ),
            CalloutSide::Top => Rect::from_min_size(
                rect.min + Vec2::new(lefts[i], top_h - h),
                Vec2::new(row_card(top_row.len()), h),
            ),
            CalloutSide::Bottom => Rect::from_min_size(
                rect.min + Vec2::new(lefts[i], bottom_top),
                Vec2::new(row_card(bottom_row.len()), h),
            ),
        };
        for (i, c) in self.callouts.iter().enumerate() {
            let mut side = c.side;
            let mut card = card_rect(side, i, card_h(c));
            let spot = picture.min + c.at.to_vec2() * scale;
            let spot_rect = Rect::from_center_size(spot, Vec2::splat(SPOT_RADIUS * 3.0));
            let id = self.id.with(i);
            let card_sense = if self.movable_cards {
                Sense::click_and_drag()
            } else {
                Sense::click()
            };
            let card_response = ui.interact(card, id, card_sense);
            if self.movable_cards {
                if card_response.drag_started()
                    && let Some(p) = card_response.interact_pointer_pos()
                {
                    ui.data_mut(|d| d.insert_temp(grab_id, p - card.min));
                }
                if (card_response.dragged() || card_response.drag_stopped())
                    && let Some(p) = ui.ctx().pointer_latest_pos()
                {
                    let grab = ui.data(|d| d.get_temp::<Vec2>(grab_id)).unwrap_or_default();
                    // Above or below the picture between the columns: a row; else a column.
                    let between = p.x > rect.left() + column && p.x < rect.right() - column;
                    side = if between && p.y < shown.top() {
                        CalloutSide::Top
                    } else if between && p.y > shown.bottom() {
                        CalloutSide::Bottom
                    } else if p.x < rect.center().x {
                        CalloutSide::Left
                    } else {
                        CalloutSide::Right
                    };
                    let w = match side {
                        CalloutSide::Left | CalloutSide::Right => column,
                        CalloutSide::Top | CalloutSide::Bottom => {
                            let row = if side == CalloutSide::Top {
                                &top_row
                            } else {
                                &bottom_row
                            };
                            row_card(row.len() + usize::from(side != c.side))
                        }
                    };
                    let grab_x = grab.x.min(w - SPACE_XS).max(0.0);
                    let x = match side {
                        CalloutSide::Left => rect.left(),
                        CalloutSide::Right => rect.right() - column,
                        CalloutSide::Top | CalloutSide::Bottom => {
                            (p.x - grab_x).clamp(rect.left(), (rect.right() - w).max(rect.left()))
                        }
                    };
                    card = Rect::from_min_size(
                        Pos2::new(x, (p.y - grab.y).max(rect.top())),
                        Vec2::new(w, card.height()),
                    );
                    if card_response.drag_stopped() {
                        let at = match side {
                            CalloutSide::Left | CalloutSide::Right => {
                                (card.top() - picture.top()) / scale
                            }
                            CalloutSide::Top | CalloutSide::Bottom => {
                                (card.left() - picture.left()) / scale
                            }
                        };
                        moved = Some((i, side, at));
                    } else {
                        dragging = Some(i);
                    }
                }
                if card_response.hovered() || card_response.dragged() {
                    ui.ctx().set_cursor_icon(if card_response.dragged() {
                        egui::CursorIcon::Grabbing
                    } else {
                        egui::CursorIcon::Grab
                    });
                }
            }
            let spot_sense = if self.draggable {
                Sense::click_and_drag()
            } else {
                Sense::click()
            };
            let spot_response = ui.interact(spot_rect, id.with("spot"), spot_sense);
            let both = card_response.union(spot_response);
            let hot = both.hovered()
                || dragging == Some(i)
                || pointer.is_some_and(|p| card.contains(p) || spot_rect.contains(p));
            if hot && (hovered.is_none() || dragging == Some(i)) {
                hovered = Some(i);
            }
            callouts.push(both);
            cards.push(card);
            sides.push(side);
        }

        // The card being dragged last, over the others.
        let mut order: Vec<usize> = (0..self.callouts.len())
            .filter(|&i| Some(i) != dragging)
            .collect();
        order.extend(dragging);
        for i in order {
            let c = &self.callouts[i];
            let card = cards[i];
            let spot = picture.min + c.at.to_vec2() * scale;
            let hot = hovered == Some(i);
            let color = if c.lit || hot { accent } else { line };

            if heading[i] && dragging != Some(i) {
                painter.text(
                    Pos2::new(card.left() + pad, card.top() - group_h),
                    Align2::LEFT_TOP,
                    c.group.as_deref().unwrap_or_default(),
                    small.clone(),
                    weak,
                );
            }
            // Leader: out of the card's edge facing the picture to an elbow just outside what
            // is shown, then to the spot.
            let title_y = card.top() + pad + title_h / 2.0;
            let (start, elbow) = match sides[i] {
                CalloutSide::Left => {
                    let start = Pos2::new(card.right(), title_y);
                    let x = shown.left().min(card.right() + SPACE_S) - SPACE_XS;
                    (start, Pos2::new(x, start.y))
                }
                CalloutSide::Right => {
                    let start = Pos2::new(card.left(), title_y);
                    let x = shown.right().max(card.left() - SPACE_S) + SPACE_XS;
                    (start, Pos2::new(x, start.y))
                }
                CalloutSide::Top => {
                    let start = Pos2::new(card.center().x, card.bottom());
                    let y = shown.top().max(card.bottom() + SPACE_S) - SPACE_XS;
                    (start, Pos2::new(start.x, y))
                }
                CalloutSide::Bottom => {
                    let start = Pos2::new(card.center().x, card.top());
                    let y = shown.bottom().min(card.top() - SPACE_S) + SPACE_XS;
                    (start, Pos2::new(start.x, y))
                }
            };
            let width = if c.lit || hot { 1.6 } else { 1.0 };
            painter.line(vec![start, elbow, spot], Stroke::new(width, color));
            painter.circle(
                spot,
                SPOT_RADIUS,
                if c.lit {
                    accent.gamma_multiply(0.45)
                } else {
                    Color32::TRANSPARENT
                },
                Stroke::new(
                    2.0,
                    if c.lit || hot {
                        accent
                    } else {
                        Color32::WHITE.gamma_multiply(0.85)
                    },
                ),
            );
            painter.circle_stroke(
                spot,
                SPOT_RADIUS + 1.5,
                Stroke::new(1.0, Color32::BLACK.gamma_multiply(0.5)),
            );

            painter.rect(
                card,
                CornerRadius::same(RADIUS),
                card_fill,
                Stroke::new(
                    1.0,
                    if c.lit || hot {
                        accent
                    } else {
                        line.gamma_multiply(0.6)
                    },
                ),
                StrokeKind::Inside,
            );
            let clip = painter.with_clip_rect(card.shrink(2.0));
            let mut y = card.top() + pad;
            clip.text(
                Pos2::new(card.left() + pad + 2.0, y),
                Align2::LEFT_TOP,
                &c.title,
                body.clone(),
                if c.lit { accent } else { text },
            );
            y += title_h;
            for l in &c.lines {
                clip.text(
                    Pos2::new(card.left() + pad + 2.0, y),
                    Align2::LEFT_TOP,
                    l,
                    small.clone(),
                    weak,
                );
                y += line_h;
            }
        }
        PictureResponse {
            response,
            callouts,
            hovered,
            picture,
            scale,
            moved,
        }
    }
}

/// Keeps every group's cards together: a run starts where the group's first card would go.
fn group_runs(order: &mut Vec<usize>, callouts: &[Callout]) {
    let mut out: Vec<usize> = Vec::with_capacity(order.len());
    for &i in order.iter() {
        if out.contains(&i) {
            continue;
        }
        out.push(i);
        if let Some(g) = &callouts[i].group {
            out.extend(
                order
                    .iter()
                    .copied()
                    .filter(|&j| j != i && callouts[j].group.as_ref() == Some(g)),
            );
        }
    }
    *order = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn callout(y: f32, group: Option<&str>) -> Callout {
        Callout {
            at: Pos2::new(0.0, y),
            side: CalloutSide::Left,
            title: String::new(),
            lines: Vec::new(),
            group: group.map(Into::into),
            lit: false,
            place: None,
        }
    }

    #[test]
    fn groups_stay_together() {
        let c = [
            callout(10.0, Some("base")),
            callout(20.0, None),
            callout(30.0, Some("base")),
        ];
        let mut order = vec![0, 1, 2];
        group_runs(&mut order, &c);
        assert_eq!(order, [0, 2, 1]);
    }

    /// Where the picture lands in a 1000 points wide panel with `margin`.
    fn placed(margin: f32) -> Rect {
        let ctx = egui::Context::default();
        let mut picture = Rect::NOTHING;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let image = egui::Image::new("file://none.png");
            picture = DevicePicture::new("t", image, Vec2::new(500.0, 500.0), &[])
                .margin(margin)
                .show(ui)
                .picture;
        });
        out.textures_delta.clear();
        picture
    }

    #[test]
    fn the_margin_keeps_room_beside_the_picture() {
        let (plain, kept) = (placed(0.0), placed(40.0));
        // Narrower by the margin on each side, and still centered.
        assert!((plain.width() - kept.width() - 80.0).abs() < 0.5);
        assert!((plain.center().x - kept.center().x).abs() < 0.5);
    }
}
