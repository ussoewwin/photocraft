//! The Brush Preset picker opened from the options bar's chip hangs under the chip and fits its content up to the
//! dropdown's share. (Fork: the fixed 280 x 360 opening size of #25074 clipped the Japanese head and preset list.)

use crate::app::framework::BuildApp as _;
use egui::accesskit::Role;
use egui::{Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::PhotocraftApp;
use crate::state::Tool;

fn harness() -> Harness<'static, Box<PhotocraftApp>> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 400, "height": 300})).unwrap();
    app.ui.tool = Tool::Brush;
    app.sync_views();
    let mut h = Harness::builder().with_size(vec2(1440.0, 900.0)).with_step_dt(1.0 / 60.0).with_context(app.ctx().clone()).build_app(
        |ui, app: &mut PhotocraftApp| {
            if !ui.ctx().fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                return;
            }
            egui::Panel::top(egui::IdSalt::new("options")).show(ui, |ui| crate::panels::options_bar::options_bar(app, ui));
        },
        app,
    );
    PhotocraftApp::setup_context(&h.ctx, crate::theme::AppTheme::pro());
    h.run_steps(12);
    h
}

fn chip(h: &Harness<'static, Box<PhotocraftApp>>) -> Rect {
    h.get_all_by_role(Role::ComboBox).next().expect("the picker chip").rect()
}

fn popover(h: &Harness<'static, Box<PhotocraftApp>>) -> Rect {
    h.get_all_by_role(Role::Dialog).next().expect("the picker popover").rect()
}

#[test]
fn the_chip_picker_opens_under_the_chip_fitting_its_content() {
    let mut h = harness();
    let chip = chip(&h);
    h.get_all_by_role(Role::ComboBox).next().unwrap().click();
    h.run_steps(12);
    let pop = popover(&h);
    assert!((pop.min.x - chip.min.x).abs() < 2.0, "starts at the chip's start: {pop:?} under {chip:?}");
    assert!(pop.min.y >= chip.max.y - 1.0, "it hangs below the chip: {pop:?} under {chip:?}");
    assert!(pop.width() > 340.0, "wider than the 280 fixed default, fitting the head and preset names: {pop:?}");
    assert!(pop.height() > 361.0, "taller than the fixed 280 x 360 opening, fitting the presets: {pop:?}");
}
