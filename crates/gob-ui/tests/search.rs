//! The search box empties by its x and by Esc.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

/// The text and whether the field said it changed.
type State = (String, bool);

fn harness(text: &str) -> Harness<'static, State> {
    let mut h = Harness::builder()
        .with_context_setup(|ctx| {
            let mut fonts = egui::FontDefinitions::default();
            gob_ui::add_icon_font(&mut fonts);
            ctx.set_fonts(fonts);
        })
        .build_ui_state(
            |ui, s: &mut State| {
                if gob_ui::search_field(ui, &mut s.0, "Search", "Clear", 220.0).changed() {
                    s.1 = true;
                }
            },
            (text.to_string(), false),
        );
    h.run();
    h
}

#[test]
fn the_x_empties_the_search() {
    let mut h = harness("throttle");
    h.get_by_label("Clear").click();
    h.run();
    assert_eq!(h.state(), &(String::new(), true));
    assert!(h.query_by_label("Clear").is_none(), "no x while empty");
}

#[test]
fn escape_empties_the_search() {
    let mut h = harness("throttle");
    h.get_by_role(Role::TextInput).focus();
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state(), &(String::new(), true));
}

#[test]
fn an_empty_search_has_no_x() {
    let h = harness("");
    assert!(h.query_by_label("Clear").is_none());
}
