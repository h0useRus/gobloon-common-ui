//! Icon buttons and toggles: navigation rail, main toolbar, rows of controls.

use egui::{Color32, RichText, Vec2};

use crate::theme::accent;
use crate::tokens::{ICON_SIZE, LARGE_ICON_SIZE, RADIUS, RED, TOOLBAR_BUTTON};

/// Large icon-only toggle of the navigation rail.
pub fn nav_toggle(ui: &mut egui::Ui, selected: bool, glyph: &str, tooltip: &str) -> egui::Response {
    toggle(
        ui,
        selected,
        glyph,
        tooltip,
        LARGE_ICON_SIZE,
        Vec2::new(NAV_ICON_COLUMN, NAV_ITEM_HEIGHT),
    )
}

/// Width of the navigation rail's icon column: a [`nav_item`]'s icon sits in its middle, and
/// a collapsed rail is this wide inside its margins.
pub const NAV_ICON_COLUMN: f32 = 44.0;
const NAV_ITEM_HEIGHT: f32 = 40.0;

/// Entry of the navigation rail: a large icon, and with `expanded` its label beside it, the
/// item then filling the rail's width; collapsed, the label is the tooltip. The icon keeps its
/// place either way ([`nav_icon_center`]). An empty `glyph` leaves the icon to the caller.
pub fn nav_item(
    ui: &mut egui::Ui,
    selected: bool,
    glyph: &str,
    label: &str,
    expanded: bool,
) -> egui::Response {
    let width = if expanded {
        ui.available_width().max(NAV_ICON_COLUMN)
    } else {
        NAV_ICON_COLUMN
    };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, NAV_ITEM_HEIGHT), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        let painter = ui.painter_at(rect);
        if selected {
            painter.rect(
                rect,
                RADIUS,
                visuals.weak_bg_fill,
                visuals.bg_stroke,
                egui::StrokeKind::Inside,
            );
        }
        let color = nav_color(ui, &response, selected);
        painter.text(
            nav_icon_center(rect),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(LARGE_ICON_SIZE),
            color,
        );
        if expanded {
            painter.text(
                egui::pos2(rect.left() + NAV_ICON_COLUMN, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::TextStyle::Body.resolve(ui.style()),
                color,
            );
        }
    }
    if expanded {
        response
    } else {
        response.on_hover_text(label)
    }
}

/// Where a [`nav_item`] of `rect` draws its icon.
pub fn nav_icon_center(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.left() + NAV_ICON_COLUMN / 2.0, rect.center().y)
}

/// The colour of a [`nav_item`]'s icon and label (also for an icon the caller draws).
pub fn nav_color(ui: &egui::Ui, response: &egui::Response, selected: bool) -> Color32 {
    if selected {
        accent(ui)
    } else {
        ui.style().interact(response).fg_stroke.color
    }
}

/// The width a navigation rail needs inside its margins to show these labels beside the icons.
pub fn nav_width(ui: &egui::Ui, labels: &[&str]) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let widest = ui.fonts_mut(|f| {
        labels
            .iter()
            .map(|l| {
                f.layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE)
                    .size()
                    .x
            })
            .fold(0.0, f32::max)
    });
    NAV_ICON_COLUMN + widest + crate::tokens::SPACE_M
}

/// Small arrow of the navigation rail that shows or hides the labels of its [`nav_item`]s.
pub fn nav_expander(ui: &mut egui::Ui, expanded: bool, tooltip: &str) -> egui::Response {
    let glyph = if expanded {
        crate::icon::CARET_DOUBLE_LEFT
    } else {
        crate::icon::CARET_DOUBLE_RIGHT
    };
    ui.add_sized(
        Vec2::new(NAV_ICON_COLUMN, 24.0),
        egui::Button::new(RichText::new(glyph).size(ICON_SIZE)).frame(false),
    )
    .on_hover_text(tooltip)
}

/// Icon-only toggle as tall as text fields and dropdowns.
pub fn icon_toggle(
    ui: &mut egui::Ui,
    selected: bool,
    glyph: &str,
    tooltip: &str,
) -> egui::Response {
    toggle(
        ui,
        selected,
        glyph,
        tooltip,
        ICON_SIZE,
        icon_toggle_size(ui),
    )
}

/// Size of an [`icon_toggle`]: as tall as text fields, a little wider. The keys of the
/// [`keyboard_picker`](crate::keyboard_picker) are this size too.
pub fn icon_toggle_size(ui: &egui::Ui) -> Vec2 {
    let h = ui.spacing().interact_size.y;
    Vec2::new(h + 4.0, h)
}

fn toggle(
    ui: &mut egui::Ui,
    selected: bool,
    glyph: &str,
    tooltip: &str,
    size: f32,
    button: Vec2,
) -> egui::Response {
    let text = if selected {
        RichText::new(glyph).size(size).color(accent(ui))
    } else {
        RichText::new(glyph).size(size)
    };
    let response = ui.add_sized(
        button,
        egui::Button::new(text)
            .selected(selected)
            .corner_radius(RADIUS)
            .frame(selected),
    );
    response.on_hover_text(tooltip)
}

/// Main toolbar push button.
pub fn toolbar_button(
    ui: &mut egui::Ui,
    enabled: bool,
    glyph: &str,
    tooltip: &str,
) -> egui::Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(glyph).size(LARGE_ICON_SIZE))
            .frame(false)
            .min_size(Vec2::splat(TOOLBAR_BUTTON)),
    )
    .on_hover_text(tooltip)
}

/// Main toolbar toggle (activate / stop), same size as [`toolbar_button`].
pub fn toolbar_toggle(
    ui: &mut egui::Ui,
    selected: bool,
    glyph: &str,
    tooltip: &str,
) -> egui::Response {
    toggle(
        ui,
        selected,
        glyph,
        tooltip,
        LARGE_ICON_SIZE,
        Vec2::splat(TOOLBAR_BUTTON),
    )
}

/// [`toolbar_button`] whose icon carries a small `badge` glyph at its lower right, e.g. a
/// joystick with a plus for "add a virtual joystick".
pub fn toolbar_button_badged(
    ui: &mut egui::Ui,
    enabled: bool,
    glyph: &str,
    badge: &str,
    tooltip: &str,
) -> egui::Response {
    let response = toolbar_button(ui, enabled, glyph, tooltip);
    if ui.is_rect_visible(response.rect) {
        let color = item_color(ui, &response, enabled, false);
        paint_badge(ui, response.rect.center(), badge, color);
    }
    response
}

/// The colour of a toolbar item's icon, badge and label.
fn item_color(ui: &egui::Ui, response: &egui::Response, enabled: bool, selected: bool) -> Color32 {
    if !enabled {
        ui.visuals()
            .widgets
            .noninteractive
            .fg_stroke
            .color
            .gamma_multiply(0.5)
    } else if selected {
        accent(ui)
    } else {
        ui.style().interact(response).fg_stroke.color
    }
}

/// A small `badge` glyph at the lower right of an icon drawn around `icon`.
fn paint_badge(ui: &egui::Ui, icon: egui::Pos2, badge: &str, color: Color32) {
    let center = icon + Vec2::splat(LARGE_ICON_SIZE * 0.36);
    let painter = ui.painter();
    // A ring of the background around the badge parts it from the icon below.
    painter.circle_filled(center, ICON_SIZE * 0.5, ui.visuals().panel_fill);
    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        badge,
        egui::FontId::proportional(ICON_SIZE * 0.8),
        color,
    );
}

fn labels_id() -> egui::Id {
    egui::Id::unique("gob-ui-toolbar-labels")
}

/// Toolbar items show their one-word label under the icon (the app's setting, set every frame
/// or when it changes).
pub fn set_toolbar_labels(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(labels_id(), on));
}

/// Whether toolbar items show their labels ([`set_toolbar_labels`]).
pub fn toolbar_labels(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(labels_id())).unwrap_or(false)
}

/// How tall a [`ToolbarItem`] is: taller with labels.
pub fn toolbar_height(ctx: &egui::Context) -> f32 {
    if toolbar_labels(ctx) {
        TOOLBAR_BUTTON + 14.0
    } else {
        TOOLBAR_BUTTON
    }
}

/// A button of the main toolbar: an icon (with an optional badge glyph), a one-word label under
/// it while [`toolbar_labels`] is on, and a tooltip. With [`Self::selected`] it is a toggle.
pub struct ToolbarItem<'a> {
    glyph: &'a str,
    badge: Option<&'a str>,
    label: &'a str,
    tooltip: &'a str,
    enabled: bool,
    selected: Option<bool>,
}

impl<'a> ToolbarItem<'a> {
    pub fn new(glyph: &'a str, label: &'a str, tooltip: &'a str) -> Self {
        Self {
            glyph,
            badge: None,
            label,
            tooltip,
            enabled: true,
            selected: None,
        }
    }

    /// A small glyph at the icon's lower right (a plus for "add", a minus for "remove").
    pub fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A toggle, on or off.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        if !toolbar_labels(ui.ctx()) || self.label.is_empty() {
            return match (self.selected, self.badge) {
                (Some(on), _) => {
                    ui.add_enabled_ui(self.enabled, |ui| {
                        toolbar_toggle(ui, on, self.glyph, self.tooltip)
                    })
                    .inner
                }
                (None, Some(badge)) => {
                    toolbar_button_badged(ui, self.enabled, self.glyph, badge, self.tooltip)
                }
                (None, None) => toolbar_button(ui, self.enabled, self.glyph, self.tooltip),
            }
            // Why it cannot be used now, too (a disabled button says nothing otherwise).
            .on_disabled_hover_text(self.tooltip);
        }
        let font = egui::TextStyle::Small.resolve(ui.style());
        let galley = ui
            .fonts_mut(|f| f.layout_no_wrap(self.label.to_string(), font.clone(), Color32::WHITE));
        let size = Vec2::new(
            (galley.size().x + 8.0).max(TOOLBAR_BUTTON),
            toolbar_height(ui.ctx()),
        );
        let sense = if self.enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(size, sense);
        let selected = self.selected.unwrap_or(false);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, self.enabled, selected, self.label)
        });
        if ui.is_rect_visible(rect) {
            if selected {
                let visuals = ui.style().interact_selectable(&response, true);
                ui.painter().rect(
                    rect,
                    RADIUS,
                    visuals.weak_bg_fill,
                    visuals.bg_stroke,
                    egui::StrokeKind::Inside,
                );
            }
            let color = item_color(ui, &response, self.enabled, selected);
            let icon = egui::pos2(rect.center().x, rect.top() + TOOLBAR_BUTTON / 2.0 - 1.0);
            ui.painter().text(
                icon,
                egui::Align2::CENTER_CENTER,
                self.glyph,
                egui::FontId::proportional(LARGE_ICON_SIZE),
                color,
            );
            if let Some(badge) = self.badge {
                paint_badge(ui, icon, badge, color);
            }
            ui.painter().text(
                egui::pos2(rect.center().x, rect.bottom() - 2.0),
                egui::Align2::CENTER_BOTTOM,
                self.label,
                font,
                color,
            );
        }
        response.on_hover_text(self.tooltip)
    }
}

/// Toolbar button that opens a menu below it.
pub fn toolbar_menu<R>(
    ui: &mut egui::Ui,
    item: ToolbarItem<'_>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    let response = item.show(ui);
    egui::Popup::menu(&response)
        .show(add_contents)
        .map(|inner| inner.inner)
}

/// [`icon_button`] with a colored icon.
pub fn icon_button_colored(
    ui: &mut egui::Ui,
    enabled: bool,
    glyph: &str,
    color: Color32,
    tooltip: &str,
) -> egui::Response {
    let h = ui.spacing().interact_size.y;
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(glyph).size(ICON_SIZE).color(color))
            .frame(false)
            .min_size(Vec2::new(h, h)),
    )
    .on_hover_text(tooltip)
}

/// Icon-only push button with a tooltip, as tall as text fields.
pub fn icon_button(ui: &mut egui::Ui, enabled: bool, glyph: &str, tooltip: &str) -> egui::Response {
    let h = ui.spacing().interact_size.y;
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(glyph).size(ICON_SIZE))
            .frame(false)
            .min_size(Vec2::new(h, h)),
    )
    .on_hover_text(tooltip)
}

/// Color swatch as tall as text fields that opens a color picker below it; `changed` on every
/// frame the picked color moves (a drag in the picker changes it continuously).
pub fn color_button(ui: &mut egui::Ui, rgb: &mut [u8; 3], tooltip: &str) -> egui::Response {
    let h = ui.spacing().interact_size.y;
    ui.scope(|ui| {
        ui.spacing_mut().interact_size = Vec2::new(h * 2.0, h);
        ui.visuals_mut().widgets.inactive.corner_radius = RADIUS.into();
        ui.visuals_mut().widgets.hovered.corner_radius = RADIUS.into();
        ui.visuals_mut().widgets.active.corner_radius = RADIUS.into();
        egui::color_picker::color_edit_button_srgb(ui, rgb)
    })
    .inner
    .on_hover_text(tooltip)
}

/// Icon in the theme's warning color that only explains itself in a tooltip: a phrase the
/// speech model cannot hear, an action shared with other places.
pub fn warn_mark(ui: &mut egui::Ui, glyph: &str, tooltip: &str) -> egui::Response {
    let color = ui.visuals().warn_fg_color;
    ui.label(RichText::new(glyph).size(ICON_SIZE).color(color))
        .on_hover_text(tooltip)
}

/// Icon-only push button like [`icon_button`] whose glyph carries a small `badge` glyph at its
/// lower right: a microphone with a plus ("make a voice command") or an arrow ("go to it")
/// reads as a link, not as a microphone that records.
pub fn icon_badge_button(
    ui: &mut egui::Ui,
    enabled: bool,
    glyph: &str,
    badge: &str,
    tooltip: &str,
) -> egui::Response {
    let h = ui.spacing().interact_size.y;
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(h), sense);
    if ui.is_rect_visible(rect) {
        let color = if enabled {
            ui.style().interact(&response).text_color()
        } else {
            ui.visuals().weak_text_color()
        };
        let painter = ui.painter();
        painter.text(
            rect.center() - Vec2::new(h * 0.1, h * 0.04),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(ICON_SIZE),
            color,
        );
        painter.text(
            rect.center() + Vec2::new(h * 0.27, h * 0.2),
            egui::Align2::CENTER_CENTER,
            badge,
            egui::FontId::proportional(ICON_SIZE * 0.6),
            color,
        );
    }
    response.on_hover_text(tooltip)
}

/// Record button: a ring with a red dot in the middle, as tall as text fields.
pub fn record_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    let h = ui.spacing().interact_size.y;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(h), egui::Sense::click());
    let visuals = ui.style().interact(&response);
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, RADIUS, visuals.bg_fill);
    }
    let c = rect.center();
    let red = if response.hovered() {
        Color32::from_rgb(0xff, 0x4d, 0x4f)
    } else {
        RED
    };
    painter.circle_stroke(
        c,
        h * 0.32,
        egui::Stroke::new(1.5_f32, visuals.fg_stroke.color),
    );
    painter.circle_filled(c, h * 0.18, red);
    response.on_hover_text(tooltip)
}
