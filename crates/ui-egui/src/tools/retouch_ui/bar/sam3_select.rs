//! SAM 3.1 Selection's options bar, kept in its own module so the Quick Selection and Object
//! Selection bar stays the upstream file plus the two lines the fork adds to it.

use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Props as _, Show as _, bind_tracked, clicked};
use craft::ui::display::Divider;
use craft::ui::runtime::env::Label;
use craft::ui::text::{RangeAlert, TextField};
use serde_json::json;

use super::heal::check;
use crate::PhotocraftApp;
use crate::option_cells::{hint, number};
use crate::state::Tool;

/// SAM 3.1 Selection's options: operation segments, Sample All Layers, Prompt, Threshold, Refine,
/// Individual Masks, and the Detect button.
pub(super) fn sam3_select(ui: &mut egui::Ui, app: &mut PhotocraftApp) -> Option<RangeAlert> {
    crate::panels::options_bar::selection::operation_segments(app, ui, true);
    Divider::vertical().show(ui);
    let refine_before = app.ui.tool_options.sam3_refine as f32;
    let (sample_all, prompt, threshold, individual) = bind_tracked!(
        app.ui.tool_options => sample_all.sam3_select, sam3_prompt, sam3_threshold, sam3_individual
    );
    check(ui, tl!("Sample All Layers"), sample_all, true, None);
    Divider::vertical().show(ui);
    TextField::new(Label::from(tl!("Prompt")), prompt).show(ui);
    let alert1 = number(tl!("Threshold"), threshold, 0.0..=1.0).show(ui);
    let mut refine = refine_before;
    let alert2 = number(tl!("Refine"), Bind::bound(&mut refine), 0.0..=5.0).whole().show(ui);
    check(ui, tl!("Individual Masks"), individual, true, None);
    Divider::vertical().show(ui);
    let rounded = refine.round().clamp(0.0, 5.0) as u8;
    if app.ui.tool_options.sam3_refine != rounded {
        app.ui.tool_options.sam3_refine = rounded;
    }
    let (prompt, threshold, refine, individual, sample_all) = {
        let o = &app.ui.tool_options;
        (o.sam3_prompt.clone(), o.sam3_threshold, o.sam3_refine, o.sam3_individual, o.sample_all.sam3_select)
    };
    let can_detect = !prompt.trim().is_empty();
    if clicked(&Button::new(tl!("Detect")).enabled(can_detect).show(ui)) {
        let mode = crate::canvas::tool_feedback::mode_name(crate::canvas::tool_feedback::selection_op(
            Tool::Sam3Select,
            app.ui.selection_mode(),
            craft::keymap::Mods::NONE,
            crate::canvas::tool_feedback::has_selection(app),
        ));
        let params = json!({
            "prompt": prompt,
            "threshold": threshold,
            "refine": refine,
            "individual": individual,
            "sampleAllLayers": sample_all,
            "mode": mode,
        });
        let r = app.run("select.sam3", params);
        crate::retouch_ui::report_smart_result(app, r, tl!("Nothing matched the prompt"));
    }
    hint(ui, tl!("or click, or drag a box"));
    alert1.out_of_range.or(alert2.out_of_range)
}
