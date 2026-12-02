//! Text fields with room around their text.

use crate::tokens::TEXT_MARGIN;

/// Single-line text field with room around its text (egui's own has 4 x 2 px).
pub fn text_field(text: &mut dyn egui::TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).margin(TEXT_MARGIN)
}

/// Multi-line text field, like [`text_field`].
pub fn text_area(text: &mut dyn egui::TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::multiline(text).margin(TEXT_MARGIN)
}

/// Search box: a magnifier in front of the text and, while there is text, an x that empties it
/// (Esc in the box too). `hint` shows while it is empty, `clear_tip` on the x. The response is
/// the text field's, `changed()` also when it was emptied.
pub fn search_field(
    ui: &mut egui::Ui,
    text: &mut String,
    hint: &str,
    clear_tip: &str,
    width: f32,
) -> egui::Response {
    use crate::icon;
    use crate::tokens::ICON_SIZE;
    // Room for the magnifier before the text and the x after it.
    let side = ICON_SIZE as i8 + 2 * TEXT_MARGIN.left;
    let margin = egui::Margin {
        left: side,
        right: side,
        ..TEXT_MARGIN
    };
    let mut response = ui.add(
        egui::TextEdit::singleline(text)
            .margin(margin)
            .hint_text(hint)
            .desired_width(width - 2.0 * f32::from(side)),
    );
    let rect = response.rect;
    let glyph = |ui: &egui::Ui, at: egui::Pos2, glyph: &str, color: egui::Color32| {
        ui.painter().text(
            at,
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(ICON_SIZE),
            color,
        );
    };
    let inset = f32::from(side) / 2.0;
    let weak = ui.visuals().weak_text_color();
    glyph(
        ui,
        egui::pos2(rect.left() + inset, rect.center().y),
        icon::MAGNIFYING_GLASS,
        weak,
    );
    let escaped = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape));
    let mut cleared = escaped && !text.is_empty();
    if !text.is_empty() {
        let x = egui::Rect::from_center_size(
            egui::pos2(rect.right() - inset, rect.center().y),
            egui::Vec2::splat(rect.height() - 4.0),
        );
        let clear = ui
            .interact(x, response.id.with("clear"), egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(clear_tip);
        clear.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, clear_tip));
        let color = if clear.hovered() {
            ui.visuals().strong_text_color()
        } else {
            weak
        };
        glyph(ui, x.center(), icon::X, color);
        if clear.clicked() {
            cleared = true;
            response.request_focus();
        }
    }
    if cleared {
        text.clear();
        response.mark_changed();
    }
    response
}
