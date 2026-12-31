//! The machine: the link to a GRBL controller (from baseCreator) and the buttons that use it (connect, home, frame, start,
//! stop, pause, start from a line, check the program). The state of the link, the pauses of a job, the probe, the macros
//! and the statistics are in `base_ui::machine_ctl`; here is what depends on the device and the project.
use crate::device::Device;
use crate::toolpath;
use crate::App;
use base_core::control;
use base_core::machine::LinkKind;
use base_ui::i18n::{tr, trf};
use base_ui::link::{self, Target};
use base_ui::machine_ctl::Notice;
use base_ui::theme;
use eframe::egui::{self, Color32, RichText};

pub use base_ui::machine_ctl::Machine as MachineLink;

/// Where the device says to connect, if anywhere.
pub fn target_of(dev: &Device) -> Option<Target> {
    if !dev.has_target() {
        return None;
    }
    Some(match dev.connection.link {
        LinkKind::Serial => Target::Serial { port: link::resolve_port(&dev.connection.port, &dev.connection.usb_id, &link::list_port_info()), baud: dev.connection.baud, release_dtr: dev.connection.release_dtr },
        LinkKind::Tcp => Target::Tcp { host: dev.connection.host.trim().to_string(), port: dev.connection.tcp_port },
    })
}

/// A job that waits for the check run to find nothing wrong.
pub struct AfterCheck {
    pub lines: Vec<String>,
    pub before: Vec<String>,
    pub after: Vec<String>,
}

impl App {
    pub(crate) fn connect_machine(&mut self) {
        let Some(target) = target_of(&self.device) else {
            self.status = tr("Choose a port or a host in the device settings first.").to_string();
            return;
        };
        self.machine.set_grbl_version(self.device.connection.grbl_version);
        self.machine.connect(target, self.device.connection.streaming);
    }

    pub(crate) fn disconnect_machine(&mut self) {
        self.machine.disconnect();
    }

    /// Copy the statistics and the other things the machine changes from the device in use to its entry in the list, so
    /// they are kept with it.
    pub(crate) fn keep_control(&mut self) {
        if let Some(slot) = self.active.and_then(|i| self.devices.get_mut(i)) {
            slot.control = self.device.control.clone();
        }
    }

    /// Take what the machine reports; called every frame.
    pub(crate) fn poll_machine(&mut self) {
        for n in self.machine.poll() {
            match n {
                Notice::Connected => {
                    self.machine.read_all();
                    // A read for a new device: its controller is only read, nothing is homed or unlocked.
                    if self.add_dev_reading() {
                    } else if self.device.connection.unlock_on_connect {
                        self.machine.line("$X");
                    } else if self.device.connection.home_on_connect {
                        self.machine.line("$H");
                    }
                }
                Notice::Disconnected { lost } => {
                    if lost && self.device.connection.auto_reconnect {
                        self.machine.reconnect_at = Some(std::time::Instant::now() + std::time::Duration::from_secs(3));
                    }
                    self.after_check = None;
                }
                Notice::ReconnectDue => self.connect_machine(),
                Notice::Barrier(b) => self.status = trf("The job is paused: {}", &[&b.message()]),
                Notice::PhotoStop { line } => {
                    let m = &mut self.machine;
                    self.trips.stopped(line, &mut |c| m.photo_cmd(c));
                }
                Notice::PhotoReady => self.trips.ready(std::time::Instant::now()),
                Notice::JobFinished { seconds, issues, checked } => {
                    if checked {
                        if let Some(mut f) = self.test_follow.take() {
                            f.finish(self.machine.progress.0, &mut self.view.progress);
                        }
                        self.finish_check(issues);
                    } else {
                        self.trips.stop();
                        for _ in 0..self.layer_watch.finished() {
                            self.rigs.recorders().into_iter().for_each(|r| r.layer_done(std::time::Instant::now()));
                        }
                        self.device.control.stats.job_done(seconds);
                        self.keep_control();
                        self.status = if issues == 0 { tr("The job is finished.").to_string() } else { trf("The job is finished, with {} problems (see the Console).", &[&issues]) };
                    }
                }
                Notice::Alarm(code) => {
                    self.device.control.stats.alarm(code);
                    self.keep_control();
                    self.status = match base_core::grbl_codes::alarm(code) {
                        Some(t) => trf("Alarm {}: {}", &[&code, &tr(t)]),
                        None => trf("Alarm {}", &[&code]),
                    };
                    base_ui::alert_ui::raise_alarm(&mut self.machine, code, &base_core::grbl_codes::alarm(code).map(tr).unwrap_or(""));
                }
                Notice::Error { code, line } => {
                    // The errors a check run finds are the program's, not the machine's.
                    if !self.machine.checking() {
                        self.device.control.stats.error(code);
                        self.keep_control();
                    }
                    let text = base_core::grbl_codes::error(code).map(tr).unwrap_or("");
                    self.status = match line {
                        Some(n) => trf("Error {} in line {}: {}", &[&code, &(n + 1), &text]),
                        None => trf("Error {}: {}", &[&code, &text]),
                    };
                    // An error in the middle of a job stops it: the person must see that.
                    if line.is_some() && !self.machine.checking() {
                        base_ui::alert_ui::raise_job_stopped(&mut self.machine, &self.status.clone());
                    }
                }
                Notice::Stalled { secs, state } => {
                    self.status = trf("No answer from the controller for {} s while a job is running (state: {}).", &[&secs, &state]);
                    base_ui::alert_ui::raise_no_answer(&mut self.machine, &self.status.clone());
                }
                Notice::Read => {
                    // Something changed in the controller since the copy kept with the device? Say so, and make a new copy.
                    if let Some(line) = self.machine.compare_copies(&mut self.device.control.fw_copies) {
                        self.status = line;
                    }
                    self.keep_control();
                }
                Notice::Probed { .. } => {}
                Notice::TlsReference { wz } => {
                    self.device.control.tls.ref_wz = Some(wz);
                    self.keep_control();
                    self.status = trf("The reference tool was measured: Z {} at the sensor.", &[&format!("{:.3}", wz)]);
                }
                Notice::TlsTool { delta } => {
                    self.keep_control();
                    self.status = format!("{} {}", base_ui::tls_ui::describe(delta), tr("Z was set from the reference."));
                }
                Notice::TlsTest { delta, .. } => {
                    self.status = match delta {
                        Some(d) => base_ui::tls_ui::describe(d),
                        None => tr("The tool was measured; there is no reference to compare with yet.").to_string(),
                    };
                }
                Notice::CenterFound { width, height } => {
                    self.keep_control();
                    self.status = trf("The centre of the hole is the zero of X and Y now; the hole is {} x {} mm", &[&format!("{width:.3}"), &format!("{height:.3}")]);
                }
                Notice::CenterFailed => self.status = tr("The centre finder failed: no contact, or an alarm.").to_string(),
                Notice::TlsFailed => self.status = tr("The measurement at the sensor failed: no contact, or an alarm.").to_string(),
            }
        }
        self.clock.follow(self.machine.job_now());
        // The layers of the job that are done by now: a picture each, for the time-lapse of the camera.
        for _ in 0..self.layer_watch.progress(self.machine.progress.0) {
            self.rigs.recorders().into_iter().for_each(|r| r.layer_done(std::time::Instant::now()));
        }
        // The photos aside: a picture that is due stops the job at its next lift.
        let m = &mut self.machine;
        self.trips.frame_all(self.rigs.recorders(), std::time::Instant::now(), &mut |c| m.photo_cmd(c));
        // Test: the preview goes on as the controller answers the lines of the check run.
        if let Some(f) = &mut self.test_follow {
            if !self.machine.checking() || !f.follow(self.machine.progress.0, &mut self.view.progress, self.playback.playing) {
                self.test_follow = None;
            }
        }
    }

    /// How this machine goes aside for a photo: it stops before a rapid move after a lift.
    pub(crate) fn trip_setup(&self) -> base_ui::photo_trip::TripSetup {
        let mut park = self.device.control.park.clone();
        // Only a controller that says when it stands still can stop for a photo.
        park.enabled &= self.machine.controller().stops_for_photos();
        base_ui::photo_trip::TripSetup {
            spindle_off: !park.keep_spindle,
            park,
            kind: base_core::photo_park::StopKind::Lift,
            safe_z: self.device.safe_z,
            spin_up: self.device.spindle.spin_up,
            hpgl_park: false,
            every_lift: false,
        }
    }

    /// Where the bit is on the work area (Y down, as the shapes) and whether it is in the material, when the machine has said it.
    pub(crate) fn live_bit(&self) -> Option<(base_core::geom::Pt, base_ui::live_tool::ToolAt)> {
        use base_ui::live_tool::ToolAt;
        let at = base_ui::editor::EditorHost::work_axes(self).point(self.machine.work_xy()?);
        let z = self.machine.wpos[2] - self.device.with_stock(&self.stock).z_offset;
        let state = if !z.is_finite() { ToolAt::Unknown } else if z < -0.001 { ToolAt::Down } else { ToolAt::Up };
        Some((at, state))
    }

    /// The job is handed to the machine, with its photos aside.
    pub(crate) fn send_job(&mut self, lines: Vec<String>, before: Vec<String>, after: Vec<String>) {
        // A picture after each layer of the time-lapse of the camera, when it is on.
        self.layer_watch.start(link::layer_marks(&lines));
        let setup = self.trip_setup();
        let trip_lines = if setup.park.enabled { lines.clone() } else { vec![] };
        let pace = base_core::job_time::Pace { rapid: self.device.rapid, motion: self.device.motion, dwell: self.device.gcode.flavour.dwell };
        self.clock.start(base_core::job_time::LineTimes::of(&lines, &pace));
        self.machine.start_job(lines, before, after, false);
        let m = &mut self.machine;
        self.trips.start(&trip_lines, Some(setup), &mut |c| m.photo_cmd(c));
    }

    /// The diameter of the first bit in the layers, for probing an edge with a plate.
    pub(crate) fn tool_diameter(&self) -> f64 {
        self.layers.iter().find_map(|l| l.tool.as_deref().and_then(|id| self.tools.get(id))).map_or(0.0, |t| t.dims.diameter)
    }

    /// The windows of the machine: firmware settings, calibration, diagnostics, start from a line, the pause of a job.
    pub(crate) fn machine_windows(&mut self, ctx: &egui::Context) {
        let mut say = None;
        let td = self.tool_diameter();
        say = base_ui::job_ui::barrier_window(ctx, &mut self.machine, Some((&self.device.control, td))).or(say);
        say = base_ui::firmware_ui::window(ctx, &mut self.machine, &mut self.device.control.fw_copies, &mut self.fw_open).or(say);
        self.keep_control();
        say = base_ui::tls_ui::window(ctx, &mut self.tls_ui, &mut self.machine, &mut self.device.control.tls).or(say);
        say = base_ui::tools_ui::calibration_window(ctx, &mut self.cal, &mut self.machine).or(say);
        if self.diag.open {
            let info = base_ui::tools_ui::DiagInfo { title: "MillCreator", version: crate::VERSION, device: base_core::control::Control::default().check().map(|_| serde_json::to_string_pretty(&self.device).unwrap_or_default()).unwrap_or_default(), gcode: self.diag_gcode.as_deref() };
            say = base_ui::tools_ui::diagnostics_window(ctx, &mut self.diag, &mut self.machine, &mut self.device.control, &info).or(say);
            self.keep_control();
        }
        if let Some(from) = base_ui::job_ui::start_from_window(ctx, &mut self.start_from, &self.start_lines, self.device.safe_z, self.device.spindle.spin_up) {
            self.start_job_from(from);
        }
        if let Some(s) = say {
            self.status = s;
        }
    }

    pub(crate) fn can_start(&self) -> bool {
        // LinuxCNC: Start saves the file, there is no link.
        self.device.linuxcnc || (self.machine.connected && !self.machine.job_active() && !self.machine.job_running())
    }

    /// Frame: the tool goes round the box where the work will be done, at the safe height, with the spindle off.
    pub(crate) fn frame_job(&mut self) {
        self.frame_with(false);
    }

    /// Frame round the box of the work, or, with `outline`, round the outline of the cuts (a rubber band round them).
    pub(crate) fn frame_with(&mut self, outline: bool) {
        if !self.machine.connected {
            self.status = tr("Connect to the machine first (Device tab)").to_string();
            return;
        }
        if self.machine.job_running() {
            return;
        }
        let prog = self.make_program();
        let b = prog.bounds.map(|(lo, hi)| [lo[0], lo[1], hi[0], hi[1]]).or_else(|| self.shapes_box());
        let Some(b) = b else {
            self.status = tr("There is nothing to frame: put shapes on layers that have a bit.").to_string();
            return;
        };
        let g = if outline {
            // A rubber band round the cuts: the hull of everything the bit cuts.
            let pts: Vec<(f64, f64)> = prog.moves.iter().filter(|m| m.kind != toolpath::MoveKind::Rapid).flat_map(|m| [(m.from[0], m.from[1]), (m.to[0], m.to[1])]).collect();
            let hull = toolpath::frame_hull_gcode(&pts, &self.device.with_stock(&self.stock));
            if hull.is_empty() { toolpath::frame_gcode(b, &self.device.with_stock(&self.stock)) } else { hull }
        } else {
            toolpath::frame_gcode(b, &self.device.with_stock(&self.stock))
        };
        self.machine.lines([g]);
        self.status = tr("Framing the work area").to_string();
    }

    /// Why there is nothing to cut: nothing is selected (with "Selection only"), or no shape is on a layer that has a bit.
    pub(crate) fn nothing_to_cut(&self) -> String {
        if self.selection_only && self.ed.sel.is_empty() {
            tr("There is nothing to cut: nothing is selected").to_string()
        } else {
            tr("There is nothing to cut: put shapes on layers that have a bit.").to_string()
        }
    }

    /// The lines of the whole program, or `None` (with the reason in the status bar) when there is nothing to cut.
    pub(crate) fn job_lines(&mut self) -> Option<(Vec<String>, f64)> {
        if !self.gcode_variables_ok() {
            return None;
        }
        let prog = self.make_program();
        if prog.is_empty() {
            self.status = self.nothing_to_cut();
            return None;
        }
        let name = self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "untitled".into());
        let lines = link::clean_gcode(&toolpath::to_gcode_info(&prog, &self.device.with_stock(&self.stock), &self.layers, &self.tools, &self.gcode_info(&name)));
        let lines = self.scale_spindle(lines);
        Some((lines, prog.estimate_seconds(&self.device)))
    }

    /// The S values of the program are spindle speeds in rpm; the controller's S runs from 0 to its `$30`. When the controller
    /// is connected and its range is not the speed range of the device, the S values are spread over it (and the console
    /// says so once).
    pub(crate) fn scale_spindle(&mut self, lines: Vec<String>) -> Vec<String> {
        let max = self.device.spindle.max_rpm;
        let mut changed = None;
        let out: Vec<String> = lines
            .into_iter()
            .map(|l| {
                let Some(rest) = l.strip_prefix("M3 S").or_else(|| l.strip_prefix("M4 S")) else { return l };
                let Ok(rpm) = rest.trim().parse::<f64>() else { return l };
                let s = self.machine.spindle_s(rpm, max);
                if (s - rpm).abs() > 0.5 {
                    changed = Some((rpm, s));
                    return format!("{} S{}", &l[..2], s);
                }
                l
            })
            .collect();
        if let Some((rpm, s)) = changed {
            self.machine.info(trf("The spindle speed is sent as S{} for {} rpm: the controller's range ($30) is spread over the top speed of the device ({} rpm).", &[&s, &rpm, &max]));
        }
        out
    }

    /// The G-code the person wrote for the start and the end of every job, with its variables filled in.
    fn hook_lines(&mut self) -> Option<(Vec<String>, Vec<String>)> {
        let vars = self.machine.macro_vars(self.device.safe_z, self.job_box());
        let h = &self.device.control.hooks;
        match (control::expand(&h.before_job, &vars), control::expand(&h.after_job, &vars)) {
            (Ok(b), Ok(a)) => Some((link::clean_gcode(&b.join("\n")), link::clean_gcode(&a.join("\n")))),
            (Err(e), _) | (_, Err(e)) => {
                self.status = trf("The G-code around the job: {}", &[&e]);
                None
            }
        }
    }

    /// The box of the job for the variables of macros (x and y of the shapes, z unknown).
    pub(crate) fn job_box(&self) -> Option<([f64; 3], [f64; 3])> {
        self.shapes_box().map(|b| ([b[0], b[1], f64::NAN], [b[2], b[3], f64::NAN]))
    }

    /// Start the job.
    pub(crate) fn start_job(&mut self) {
        self.start_job_from(0);
    }

    /// Start the job at line `from` of the program (0-based; 0 is the whole program).
    pub(crate) fn start_job_from(&mut self, from: usize) {
        if self.device.linuxcnc {
            self.export_gcode();
            return;
        }
        if !self.can_start() {
            self.status = tr("Connect to the machine first (Device tab)").to_string();
            return;
        }
        // Objects beside the work area: the person is asked first, and nothing is made or sent before *Continue*.
        let (off, partly, several) = self.outside_objects();
        if base_ui::area_note::ask_start(off, partly, several, from, &self.ed.outside_quiet) {
            self.start_job_go(from);
        }
    }

    /// Start the job at line `from`, once the person said so (or there was nothing to ask).
    pub(crate) fn start_job_go(&mut self, from: usize) {
        let Some((all, secs)) = self.job_lines() else { return };
        let lines = match base_core::resume::plan(&all, from, self.device.safe_z, self.device.spindle.spin_up) {
            Ok(l) => l,
            Err(e) => {
                self.status = trf("Cannot start here: {}", &[&tr(e)]);
                return;
            }
        };
        // Long straight cuts in shorter lines, when the device asks for it.
        let lines = base_core::gcode_split::split_long_lines(&lines, &self.device.control.split);
        let Some((before, after)) = self.hook_lines() else { return };
        self.machine.info(trf("Starting job: {} lines, ~{}", &[&lines.len(), &base_ui::widgets::fmt_time(secs)]));
        if self.device.control.check_first && from == 0 {
            // The real job waits for a clean check run.
            self.after_check = Some(AfterCheck { lines: lines.clone(), before, after });
            self.trips.stop();
            self.machine.start_job(lines, vec![], vec![], true);
            self.status = tr("Checking the program first…").to_string();
            return;
        }
        self.send_job(lines, before, after);
        self.status = tr("The job is running.").to_string();
    }

    /// Run the program through the controller's check mode: nothing moves, the lines it does not understand are reported.
    pub(crate) fn check_program(&mut self) {
        if !self.can_start() {
            self.status = tr("Connect to the machine first (Device tab)").to_string();
            return;
        }
        let Some((lines, _)) = self.job_lines() else { return };
        self.after_check = None;
        self.trips.stop();
        self.machine.start_job(lines, vec![], vec![], true);
        self.status = tr("Checking the program…").to_string();
    }

    /// The check run ended: go on with the job if it found nothing, otherwise say where.
    fn finish_check(&mut self, issues: usize) {
        let pending = self.after_check.take();
        if issues == 0 {
            match pending {
                Some(job) => {
                    self.send_job(job.lines, job.before, job.after);
                    self.status = tr("The check found nothing. The job is running.").to_string();
                }
                None => self.status = tr("The check found nothing wrong.").to_string(),
            }
            return;
        }
        let first = self.machine.issues.first().map(|i| i.line + 1).unwrap_or(0);
        self.status = trf("The check found {} problems, the first in line {}. The job was not started.", &[&issues, &first]);
    }

    pub(crate) fn abort_job(&mut self) {
        self.after_check = None;
        self.test_follow = None;
        self.layer_watch.stop();
        self.trips.stop();
        self.machine.stop_job();
    }

    pub(crate) fn pause_job(&mut self) {
        self.machine.pause();
    }

    pub(crate) fn resume_job(&mut self) {
        self.machine.resume();
    }

    pub(crate) fn machine_line(&mut self, line: &str) {
        self.machine.line(line);
    }

    /// START, wide, and TEST beside it (blue): streams the job to the machine, or sends it in the check mode of the controller.
    pub(crate) fn start_button(&mut self, ui: &mut egui::Ui) {
        let can = self.can_start();
        let tip = if can {
            tr("Stream the job to the connected machine")
        } else if self.machine.job_active() || self.machine.job_running() {
            tr("A job is running.")
        } else {
            tr("Connect to the machine first (Device tab)")
        };
        let test_tip = base_ui::test_run::test_tip(self.machine.connected, self.machine.job_active() || self.machine.job_running(), self.has_check_mode());
        let (start, test) = base_ui::test_run::start_and_test(ui, (can, tip), (self.can_test(), test_tip));
        if start {
            self.start_job();
        }
        if test {
            self.test_job();
        }
    }

    /// Does the controller have a check mode? Not a plotter that does not speak G-code, and not LinuxCNC (no link).
    pub(crate) fn has_check_mode(&self) -> bool {
        !self.device.linuxcnc && !self.machine.is_plotter()
    }

    pub(crate) fn can_test(&self) -> bool {
        self.has_check_mode() && self.machine.connected && !self.machine.job_active() && !self.machine.job_running()
    }

    /// Test: the job in the check mode of the controller (nothing moves) and the preview going on as the controller answers.
    pub(crate) fn test_job(&mut self) {
        if !self.can_test() {
            return;
        }
        let Some((lines, _)) = self.job_lines() else { return };
        self.after_check = None;
        self.trips.stop();
        // The preview of the mill goes by the length of the path.
        self.test_follow = Some(base_ui::test_run::TestFollow::new(&lines, false, 0.0));
        self.machine.start_job(lines, vec![], vec![], true);
        self.open_preview();
        self.playback.playing = false;
        self.view.progress = 0.0;
        self.status = tr("Checking the program…").to_string();
    }

    /// Trace outline (always the left one) and Outline frame in a row of two, yellow, with From line… under them.
    pub(crate) fn job_buttons(&mut self, ui: &mut egui::Ui) {
        let half = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0).max(60.0);
        let running = self.machine.job_running();
        let tip = if self.machine.connected { tr("Go round the box where the work will be done") } else { tr("Connect to the machine first (Device tab)") };
        let frame_on = self.machine.connected && !running;
        let from_on = self.can_start();
        let ink = |on: bool| if on { theme::text() } else { theme::text_dim() };
        let tip_outline = if self.machine.connected { tr("Trace the outline that wraps all the shapes, like a rubber band.") } else { tr("Connect to the machine first (Device tab)") };
        // Yellow: the head moves round the work. The outline (a rubber band) is always the left one, as in LightCreator.
        let yellow = |icon: &str, text: &str| egui::Button::image_and_text(base_ui::icons::slot(Some(icon), theme::frame_ink()), RichText::new(text).size(15.0).color(theme::frame_ink())).fill(theme::frame_fill()).min_size(egui::vec2(half, 32.0));
        egui::Grid::new("job_buttons").num_columns(2).show(ui, |ui| {
            if ui.add_enabled(frame_on, yellow("lasso-select", tr("Trace outline"))).on_hover_text(tip_outline).on_disabled_hover_text(tip_outline).clicked() {
                self.frame_with(true);
            }
            if ui.add_enabled(frame_on, yellow("square-dashed", tr("Outline frame"))).on_hover_text(tip).on_disabled_hover_text(tip).clicked() {
                self.frame_with(false);
            }
            ui.end_row();
        });
        let from = egui::Button::image_and_text(base_ui::icons::slot(Some("play"), ink(from_on)), RichText::new(tr("From line…")).size(15.0));
        if ui.add_enabled_ui(from_on, |ui| ui.add_sized([ui.available_width(), 32.0], from)).inner.on_hover_text(tr("Start the job at a line of the program")).clicked() {
            let ctx = ui.ctx().clone();
            base_ui::menu::MenuHost::run_act(self, &ctx, crate::menu::Act::StartFrom);
        }
        // The options of the job, under the buttons that start things: this session only, they change the G-code.
        ui.add_enabled_ui(!running, |ui| {
            ui.checkbox(&mut self.one_by_one, tr("One element at a time")).on_hover_text(tr("The layers keep their order; on each layer its elements (a group, or a shape that is in none) are cut one at a time, all the passes of one before the next, the nearest first. Off: layer after layer, pass after pass."));
            ui.checkbox(&mut self.selection_only, tr("Selection only")).on_hover_text(tr("Only the shapes that are selected on the work area when the G-code is saved or the job is started are cut."));
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
    }

    /// What shows or hides something and stands in the bar over the work area: the toolpaths, the preview and the camera.
    pub(crate) fn view_buttons(&mut self, ui: &mut egui::Ui) {
        // Green while the toolpaths are shown on the work area, grey otherwise.
        let on = self.toolpaths_on;
        let (fill, ink) = if on { (Color32::from_rgb(0x2e, 0xa0, 0x4f), Color32::WHITE) } else { (theme::panel_dark(), theme::text_dim()) };
        let btn = egui::Button::image_and_text(base_ui::icons::slot(Some("route"), ink), RichText::new(tr("Toolpaths")).color(ink)).fill(fill);
        if ui.add(btn).on_hover_text(tr("Show the toolpaths on the work area")).clicked() {
            self.toolpaths_on = !self.toolpaths_on;
        }
        base_ui::editor::dims_button(ui, &mut self.ed);
        if base_ui::widgets::window_toggle(ui, &tr("Preview…"), &tr("Open the preview window"), self.show_3d, self.screen == crate::Screen::Editor) {
            self.toggle_preview(ui.ctx());
        }
        if self.device.camera().is_some() && base_ui::widgets::window_toggle(ui, &tr("Camera view"), &tr("Show the live camera picture of this machine"), self.show_camera, true) {
            self.toggle_camera_view(ui.ctx());
        }
    }

    /// The button of the preview: open it; an open one comes to the front (and is made again), and is closed when it is there already.
    pub(crate) fn toggle_preview(&mut self, ctx: &egui::Context) {
        if self.show_3d {
            if self.panes.close_or_raise(ctx, base_ui::work_panes::Content::Preview) {
                self.preview_close();
            } else {
                self.pv_hold.refresh();
            }
        } else {
            self.open_preview();
        }
    }

    /// Home, Unlock, Pause and Resume, 2 × 2 with icons: in the Device tab under the machine and at the top of the Control tab.
    pub(crate) fn quick_row(&mut self, ui: &mut egui::Ui) {
        use base_ui::control_ui::Quick;
        let moves = self.machine.connected && !self.machine.job_running();
        let held = self.machine.barrier.is_some() || base_ui::control_ui::may_resume(&self.machine.state, self.machine.job_running());
        match base_ui::control_ui::quick_buttons(ui, moves, self.machine.connected, held) {
            Some(Quick::Home) => self.machine.home(),
            Some(Quick::Unlock) => self.machine.unlock(),
            Some(Quick::Pause) => self.pause_job(),
            Some(Quick::Resume) => self.resume_job(),
            None => {}
        }
    }

    /// The Connection part of the Device tab: connect, the state, the positions and the buttons that need the link.
    pub(crate) fn machine_section(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(tr("Machine")).strong());
        ui.horizontal_wrapped(|ui| {
            if self.machine.connected {
                if ui.button(tr("Disconnect")).clicked() {
                    self.disconnect_machine();
                }
            } else if ui.add_enabled(self.device.has_target(), egui::Button::new(tr("Connect"))).on_hover_text(tr("Open the link to the controller set in the device settings")).clicked() {
                self.connect_machine();
            }
            let (text, color) = if self.machine.connected { (tr("Connected"), Color32::from_rgb(0x2e, 0xa0, 0x4f)) } else { (tr("Disconnected"), theme::text_dim()) };
            ui.label(RichText::new(text).color(color));
            if !self.machine.state.is_empty() {
                ui.label(RichText::new(&self.machine.state).strong());
            }
        });
        if self.machine.connected && self.machine.pos.iter().all(|v| v.is_finite()) {
            let p = self.machine.pos;
            ui.label(RichText::new(format!("X {:.3}   Y {:.3}   Z {:.3}", p[0], p[1], p[2])).monospace());
        }
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        self.quick_row(ui);
        if self.machine.job_running() {
            let (d, t) = self.machine.progress;
            ui.add(egui::ProgressBar::new(d as f32 / t.max(1) as f32).text(format!("{d} / {t}")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base_ui::link::Dir;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    /// A GRBL that says `ok` to every line and reports Idle.
    fn fake_grbl(listener: TcpListener) {
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let _ = s.set_read_timeout(Some(Duration::from_millis(10)));
            let start = Instant::now();
            let (mut buf, mut chunk) = (Vec::new(), [0u8; 64]);
            while start.elapsed() < Duration::from_secs(20) {
                match s.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        for &b in &chunk[..n] {
                            match b {
                                b'?' => {
                                    let _ = s.write_all(b"<Idle|MPos:0.000,0.000,0.000|WCO:0.000,0.000,0.000>\n");
                                }
                                0x18 => {
                                    let _ = s.write_all(b"\r\nGrbl 1.1h ['$' for help]\r\n");
                                }
                                b'\n' => {
                                    let line = String::from_utf8_lossy(&buf).to_string();
                                    buf.clear();
                                    let reply: &[u8] = match line.as_str() {
                                        "$I" => b"[VER:1.1h.20190825:]\nok\n",
                                        "$$" => b"$130=300.000\nok\n",
                                        _ => b"ok\n",
                                    };
                                    let _ = s.write_all(reply);
                                }
                                _ => buf.push(b),
                            }
                        }
                    }
                    _ => {}
                }
            }
        });
    }

    fn until(a: &mut App, secs: f64, mut f: impl FnMut(&mut App) -> bool) -> bool {
        let end = Instant::now() + Duration::from_secs_f64(secs);
        while Instant::now() < end {
            a.poll_machine();
            if f(a) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    fn connected_app() -> App {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        fake_grbl(listener);
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.device.connection.link = LinkKind::Tcp;
        a.device.connection.host = "127.0.0.1".into();
        a.device.connection.tcp_port = port;
        a.devices = vec![a.device.clone()];
        a.active = Some(0);
        crate::screenshots::demo_job(&mut a);
        // The tests below look at the first lines of the job in the console, which keeps the last 4000: a short job (no ramps, no tabs).
        for l in a.layers.iter_mut() {
            l.entry = crate::layers::Entry::Plunge;
            l.tabs.enabled = false;
            l.leave = 0.0;
        }
        a.touch_rev();
        a.connect_machine();
        assert!(until(&mut a, 3.0, |a| a.machine.connected), "connected");
        a
    }

    #[test]
    fn a_job_stops_at_the_change_of_the_bit_and_its_time_is_counted_with_the_device() {
        let mut a = connected_app();
        // An object beside the work area: the person is asked before the machine starts, and nothing runs before Continue.
        let (w, _) = a.work_area();
        a.scene.add(0, base_core::scene::Kind::Rect { w: 5.0, h: 5.0 }, base_core::geom::Xf::translate(w + 40.0, 10.0));
        a.touch_rev();
        a.start_job();
        assert_eq!(base_ui::area_note::asked().map(|(o, from)| (o.count, from)), Some((1, 0)));
        assert!(!a.machine.job_active(), "not before the answer");
        let from = base_ui::area_note::answer(true, false, &mut a.ed.outside_quiet).expect("Continue");
        a.start_job_go(from);
        assert!(until(&mut a, 5.0, |a| a.machine.barrier.is_some()), "the demo job changes the bit");
        assert!(a.status.contains("Change the bit"), "{}", a.status);
        a.machine.continue_job();
        // There may be more than one change of bit: go on until the job ends.
        assert!(until(&mut a, 10.0, |a| {
            if a.machine.barrier.is_some() {
                a.machine.continue_job();
            }
            !a.machine.job_active()
        }));
        assert_eq!(a.device.control.stats.jobs, 1);
        assert_eq!(a.devices[0].control.stats.jobs, 1, "kept with the device in the list");
    }

    #[test]
    fn a_time_lapse_after_each_layer_waits_for_a_lift_takes_its_pictures_aside_and_long_cuts_are_split() {
        use base_ui::camera_rec::{LapseMode, RecSettings};
        let dir = std::env::temp_dir().join(format!("mill-park-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut a = connected_app();
        a.device.control.park = base_core::photo_park::ParkSettings { enabled: true, x: 1.0, y: 2.0, settle: 0.0, keep_spindle: false };
        a.device.control.split = base_core::gcode_split::SplitSettings { enabled: true, parts: 2, min_part: 1.0 };
        a.rigs.sync(&[base_core::camimg::CameraSource::url("t", "http://127.0.0.1:1/x", 0)], None);
        *a.rigs.rec(0).unwrap() = base_ui::camera_rec::Recorder::new(RecSettings { dir: Some(dir.clone()), interval: 5.0, mode: LapseMode::PerLayer, format: Default::default() });
        a.rigs.rec(0).unwrap().feed(Instant::now(), 4, 2, vec![90; 24]);
        a.rigs.rec(0).unwrap().start_lapse(Instant::now());
        let all = a.job_lines().unwrap().0;
        a.start_job();
        assert!(until(&mut a, 15.0, |a| {
            // The camera keeps sending pictures; the bit changes are confirmed.
            a.rigs.rec(0).unwrap().feed(Instant::now(), 4, 2, vec![90; 24]);
            if a.machine.barrier.is_some() {
                a.machine.continue_job();
            }
            !a.machine.job_active()
        }), "the job ends: {:?}", a.machine.progress);
        let sent: Vec<&str> = a.machine.console.iter().filter(|l| l.dir == Dir::Tx && !l.poll).map(|l| l.text.as_str()).collect();
        let trips = sent.iter().filter(|l| **l == "G53 G0 X1 Y2").count();
        assert!(trips >= 1, "the head went aside: {sent:?}");
        // A picture for every trip, and the last layer's after the job, in place.
        assert_eq!(a.rigs.rec(0).unwrap().lapse_shots(), Some(trips as u32 + 1), "one picture a trip");
        // More lines than the program: the long cuts went in parts.
        assert!(a.machine.progress.1 > all.len(), "{} lines for a program of {}", a.machine.progress.1, all.len());
        assert!(a.trips.trip.is_none(), "the trip ends with the job");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn the_check_run_comes_first_when_asked_for_and_the_job_follows_it() {
        let mut a = connected_app();
        a.device.control.check_first = true;
        a.start_job();
        assert!(a.after_check.is_some());
        assert!(until(&mut a, 10.0, |a| {
            if a.machine.barrier.is_some() {
                a.machine.continue_job();
            }
            a.after_check.is_none() && !a.machine.job_active() && a.device.control.stats.jobs == 1
        }), "check, then the real job");
        let sent: Vec<&str> = a.machine.console.iter().filter(|l| l.dir == Dir::Tx && !l.poll).map(|l| l.text.as_str()).collect();
        assert_eq!(sent.iter().filter(|l| **l == "$C").count(), 2, "check mode is entered and left: {sent:?}");
    }

    #[test]
    fn test_checks_the_job_without_moving_and_the_preview_follows_the_answers() {
        let mut a = connected_app();
        assert!(a.can_test());
        a.test_job();
        assert!(a.show_3d, "the preview opens");
        assert!(a.test_follow.is_some() && a.after_check.is_none(), "nothing waits for the check");
        let mut seen = vec![];
        assert!(until(&mut a, 10.0, |a| {
            seen.push(a.view.progress);
            if a.machine.barrier.is_some() {
                a.machine.continue_job();
            }
            !a.machine.job_active()
        }), "the check ends");
        assert!(a.test_follow.is_none());
        assert_eq!(a.view.progress, 1.0, "the whole job was answered");
        assert!(seen.windows(2).all(|w| w[0] <= w[1]), "the preview only goes on: {seen:?}");
        assert!(seen.iter().any(|p| *p > 0.0 && *p < 1.0), "it went on step by step: {seen:?}");
        assert_eq!(a.device.control.stats.jobs, 0, "no job was run");
        let checks = |a: &App| a.machine.console.iter().filter(|l| l.dir == Dir::Tx && !l.poll && l.text == "$C").count();
        assert!(until(&mut a, 5.0, |a| checks(a) == 2), "check mode is entered and left: {} times $C", checks(&a));
        assert_eq!(a.status, tr("The check found nothing wrong."));
    }

    #[test]
    fn start_from_a_line_sends_a_preamble_first() {
        let mut a = connected_app();
        // A line a little after the first cut (the comments of the program move the numbers, so it is looked for).
        let (all, _) = a.job_lines().unwrap();
        let from = all.iter().position(|l| l.starts_with("G1 X")).unwrap() + 2;
        a.start_job_from(from);
        let first_lines = |a: &App| a.machine.console.iter().filter(|l| l.dir == Dir::Tx && !l.poll).map(|l| l.text.clone()).collect::<Vec<_>>();
        // Wait for the lines looked at below, not for a count: on a slow machine the seventh line can come before the move.
        assert!(until(&mut a, 5.0, |a| { let s = first_lines(a); s.iter().any(|l| l.starts_with("G0 X")) && s.iter().any(|l| l.starts_with("G0 Z")) }), "{:?}", first_lines(&a));
        let sent = first_lines(&a);
        assert!(sent.iter().any(|l| l.starts_with("G0 X")), "{sent:?}");
        assert!(sent.iter().any(|l| l.starts_with("G0 Z")), "{sent:?}");
        // The first lines of the program (its title, the notes) are not sent again.
        assert!(!sent.iter().any(|l| l.starts_with("(MillCreator") || l.starts_with("(Note")), "{sent:?}");
    }

    #[test]
    fn a_device_without_a_port_or_host_has_no_target_and_a_port_gives_one() {
        let mut d = Device::dummy();
        assert!(target_of(&d).is_none());
        d.connection.port = "/dev/ttyUSB0".into();
        assert!(matches!(target_of(&d), Some(Target::Serial { baud: 115_200, .. })));
        d.connection.link = LinkKind::Tcp;
        assert!(target_of(&d).is_none());
        d.connection.host = "pi.local".into();
        assert!(matches!(target_of(&d), Some(Target::Tcp { port: 3333, .. })));
    }
}
