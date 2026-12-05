//! Looking for a newer release on GitHub: once when the program starts (can be switched off in the program options) and on
//! demand from Help > Check for updates…. The check and its window are in base-ui; this says which program they are about.
use crate::{App, VERSION};
use base_ui::dialogs::UpdateConfig;
use base_ui::i18n::tr;
use eframe::egui;

pub static CONFIG: UpdateConfig = UpdateConfig { app_name: "MillCreator", repo: "michalsarna/MillCreator", version: VERSION };

impl App {
    /// Settings → Program options…: what the program does by itself.
    pub(crate) fn program_options_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_program_options;
        // Cancel gives back the options as they were when the window opened.
        let now = (self.check_updates, self.autosave_opts, self.ed.grid_prefs.units, self.ed.grid_prefs.render_quality, self.ed.grid_prefs.gpu_3d, self.ed.grid_prefs.setup_on_new, self.ed.grid_prefs.other_program_note);
        let end = base_ui::options_ui::window(ctx, "program_options", [460.0, 520.0], &mut open, now, |ui| {
            use base_ui::widgets::{options_grid, options_line};
            options_grid(ui, "program_options_updates", |ui| {
                ui.label(tr("Updates"));
                ui.checkbox(&mut self.check_updates, tr("Look for a newer version when the program starts"));
                ui.end_row();
            });
            options_line(ui);
            options_grid(ui, "program_options_autosave", |ui| base_ui::autosave_ui::options_rows(ui, &mut self.autosave_opts));
            options_line(ui);
            options_grid(ui, "program_options", |ui| {
                base_ui::units_ui::display_units_row(ui, &mut self.ed.grid_prefs.units);
                base_ui::view3d::quality_row(ui, &mut self.ed.grid_prefs.render_quality);
                base_ui::view3d::gpu_row(ui, &mut self.ed.grid_prefs.gpu_3d);
                base_ui::project_setup::options_row(ui, &mut self.ed.grid_prefs.setup_on_new);
                base_ui::other_program::options_row(ui, &mut self.ed.grid_prefs.other_program_note);
            });
            options_line(ui);
            options_grid(ui, "program_options_web", |ui| {
                self.web.options_ui(ui, true);
                ui.end_row();
                self.web.mcp_options_ui(ui);
                ui.end_row();
            });
            base_ui::authorship_ui::options_section(ui);
            // The typeface and size of the G-code tab, the same in every program.
            base_ui::gcode_text_ui::options_section(ui);
        });
        if let base_ui::options_ui::OptionsEnd::Cancelled((check_updates, autosave_opts, units, quality, gpu_3d, setup_on_new, other_program_note)) = end {
            self.check_updates = check_updates;
            self.autosave_opts = autosave_opts;
            self.ed.grid_prefs.units = units;
            self.ed.grid_prefs.render_quality = quality;
            self.ed.grid_prefs.gpu_3d = gpu_3d;
            self.ed.grid_prefs.setup_on_new = setup_on_new;
            self.ed.grid_prefs.other_program_note = other_program_note;
            base_ui::gl3d::set_wanted(gpu_3d);
        }
        self.show_program_options = open;
    }
}
