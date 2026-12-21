//! The toolpaths of the project: the 3D window and the export of G-code.
use crate::toolpath::{self, Program};
use crate::view3d::{self, Region, Scene3d};
use crate::{App, Screen};
use base_ui::i18n::{tr, trf};
use base_ui::theme;
use base_ui::editor::EditorHost;
use eframe::egui::{self, Color32, RichText};

/// What the preview is drawn from, as it was when the preview was made (see `base_ui::preview_hold`).
pub(crate) struct Previewed {
    scene: base_core::scene::Scene,
    sel: Vec<u64>,
    layers: Vec<crate::layers::MillLayer>,
    tools: crate::tools::Library,
    device: crate::device::Device,
    stock: crate::materials::Stock,
    two: Option<crate::sides::Sides>,
    side: crate::layers::Side,
    rev: u64,
    switch_revs: u64,
    one_by_one: bool,
    selection_only: bool,
    prog: Option<std::sync::Arc<Program>>,
    prog_rev: u64,
}

impl App {
    /// The project as it is now, for the preview.
    fn previewed(&self) -> Previewed {
        Previewed {
            scene: self.scene.clone(),
            sel: self.ed.sel.clone(),
            layers: self.layers.clone(),
            tools: self.tools.clone(),
            device: self.device.clone(),
            stock: self.stock.clone(),
            two: self.two.as_ref().map(|t| t.drawings()),
            side: self.side,
            rev: self.rev,
            switch_revs: self.switch_revs,
            one_by_one: self.one_by_one,
            selection_only: self.selection_only,
            prog: self.prog.clone(),
            prog_rev: self.prog_rev,
        }
    }

    /// Put what the preview was made from in the place of the project, to draw the preview; called again it puts the project back.
    fn swap_previewed(&mut self, s: &mut Previewed) {
        std::mem::swap(&mut self.scene, &mut s.scene);
        std::mem::swap(&mut self.ed.sel, &mut s.sel);
        std::mem::swap(&mut self.layers, &mut s.layers);
        std::mem::swap(&mut self.tools, &mut s.tools);
        std::mem::swap(&mut self.device, &mut s.device);
        std::mem::swap(&mut self.stock, &mut s.stock);
        std::mem::swap(&mut self.two, &mut s.two);
        std::mem::swap(&mut self.side, &mut s.side);
        std::mem::swap(&mut self.rev, &mut s.rev);
        std::mem::swap(&mut self.switch_revs, &mut s.switch_revs);
        std::mem::swap(&mut self.one_by_one, &mut s.one_by_one);
        std::mem::swap(&mut self.selection_only, &mut s.selection_only);
        std::mem::swap(&mut self.prog, &mut s.prog);
        std::mem::swap(&mut self.prog_rev, &mut s.prog_rev);
    }
}

impl App {
    /// The toolpaths of the project as it is now: of what lies at least partly on the work area. What lies beside it is never milled,
    /// nor shown in a preview, and a big drawing kept there does not make them slow.
    pub(crate) fn make_program(&self) -> Program {
        let shown = self.job_scene();
        // A post or a block: the shown face alone, on its own material; a sheet: side A, or side B with side A beside it.
        let (a, b) = match &self.two {
            Some(t) if t.is_solid() => (&*shown, None),
            Some(t) if t.shown_b() => (t.other(), Some(&*shown)),
            Some(t) => (&*shown, Some(t.other())),
            None => (&*shown, None),
        };
        let (a, b) = (self.on_area(a), b.map(|b| self.on_area(b)));
        toolpath::generate_sides(&a, b.as_ref(), &self.layers, &self.tools, &self.device, &self.stock, toolpath::JobOptions { one_by_one: self.one_by_one, side: self.side })
    }

    /// The toolpaths of the preview (the 3D view and the toolpaths over the work area): those of the job.
    pub(crate) fn preview_program(&self) -> Program {
        self.make_program()
    }

    /// How many objects of the job lie wholly beside its work area (each face or side beside its own) and how many reach beyond its
    /// edge, on layers that are milled, and whether the job has more than one work area. The first are left out of the preview,
    /// the G-code and the machine.
    pub(crate) fn outside_objects(&self) -> (usize, usize, bool) {
        let made = |l: usize| self.layers.get(l).is_some_and(|l| l.enabled);
        let add = |a: (usize, usize), b: (usize, usize)| (a.0 + b.0, a.1 + b.1);
        let ((off, partly), several) = match &self.two {
            Some(t) if t.is_solid() => {
                let n = (0..t.others.len()).map(|i| {
                    let area = self.face_stock(i).1.area;
                    self.face_scene(i).outside_area(area.x, area.y, made)
                });
                (n.fold((0, 0), add), true)
            }
            Some(_) if !self.selection_only => {
                let (w, h) = self.work_area();
                let (a, b) = self.sides_scenes();
                (add(a.outside_area(w, h, made), b.map_or((0, 0), |b| b.outside_area(w, h, made))), true)
            }
            _ => {
                let (w, h) = self.work_area();
                (self.job_scene().outside_area(w, h, made), false)
            }
        };
        (off, partly, several)
    }

    /// Tell the person what the job leaves out beside its work area (nothing when all of it is on it, or when they asked not to be
    /// told again for this project).
    pub(crate) fn note_outside(&self) {
        let (off, partly, several) = self.outside_objects();
        base_ui::area_note::tell_job(off, partly, several, &self.ed.outside_quiet);
    }

    /// The work area of the drawing that is shown: the face of a post or a block, else the work area of the machine.
    pub(crate) fn work_area(&self) -> (f64, f64) {
        match (self.solid(), &self.two) {
            (Some(s), Some(t)) if t.is_solid() => {
                let f = s.face(t.shown);
                (f.w, f.h)
            }
            _ => (self.device.area.x, self.device.area.y),
        }
    }

    /// The shapes of `s` that lie at least partly on the work area (`Scene::on_area`).
    pub(crate) fn on_area(&self, s: &base_core::scene::Scene) -> base_core::scene::Scene {
        let (w, h) = self.work_area();
        s.on_area(w, h)
    }

    /// What the job is made of: the whole drawing, or with "Selection only" the shapes that are selected now.
    pub(crate) fn job_scene(&self) -> std::borrow::Cow<'_, base_core::scene::Scene> {
        if self.selection_only {
            let (next_id, next_group) = self.scene.counters();
            let shapes = self.scene.shapes.iter().filter(|s| self.ed.sel.contains(&s.id)).cloned().collect();
            std::borrow::Cow::Owned(base_core::scene::Scene::from_parts(shapes, next_id, next_group))
        } else {
            std::borrow::Cow::Borrowed(&self.scene)
        }
    }

    /// Changes whenever the project or what the job makes of it changes: the key of the program that is kept.
    pub(crate) fn job_stamp(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (self.rev, self.one_by_one, self.selection_only, self.side).hash(&mut h);
        if self.selection_only {
            self.ed.sel.hash(&mut h);
        }
        h.finish()
    }

    /// The box of the milled shapes (min x, min y, max x, max y) in the coordinates of the work area, for a project that
    /// has no cuts yet. Only those that lie at least partly on the work area, as in the job.
    pub(crate) fn shapes_box(&self) -> Option<[f64; 4]> {
        let h = self.device.area.y;
        self.on_area(&self.scene).shapes.iter().filter_map(|s| s.bounds()).reduce(base_core::geom::Rect::union).map(|b| [b.min.x, h - b.max.y, b.max.x, h - b.min.y])
    }

    /// The two sides of a two-sided project for the 3D view, as seen from side A: the top and the bottom (made again with the program).
    pub(crate) fn refresh_sides3d(&mut self) {
        let stamp = self.job_stamp();
        if self.two.as_ref().is_some_and(|t| t.is_solid()) {
            self.sides3d = None;
            // The programs of all the faces hang on the project, not on which face is shown: a switch of the face keeps them (and the
            // surfaces made of them), a change makes them again.
            let stamp = (self.rev - self.switch_revs) * 2 + u64::from(self.one_by_one);
            if self.solid3d.as_ref().is_none_or(|(k, _)| *k != stamp) {
                self.solid3d = Some((stamp, self.face_programs().into_iter().map(|(p, _, _)| p).collect()));
            }
            return;
        }
        self.solid3d = None;
        if self.two.is_none() {
            self.sides3d = None;
            return;
        }
        if self.sides3d.as_ref().is_some_and(|(k, _, _)| *k == stamp) {
            return;
        }
        let (a, b) = self.sides_scenes();
        let (a, b) = (self.on_area(a), b.map_or_else(Default::default, |b| self.on_area(b)));
        let opts = toolpath::JobOptions { one_by_one: self.one_by_one, side: crate::layers::Side::Top };
        let top = toolpath::generate_sides(&a, None, &self.layers, &self.tools, &self.device, &self.stock, opts);
        let bottom = toolpath::bottom_seen_from_a(&a, &b, &self.layers, &self.tools, &self.device, &self.stock, opts);
        self.sides3d = Some((stamp, top, bottom));
    }

    /// The pieces that fall out of the material when the job is done, of side A and of side B (turned back over as it lies under side
    /// A), in the coordinates of the program: the insides of closed shapes on a layer that cuts inside the line the whole thickness and
    /// leaves no tabs.
    pub(crate) fn fallen_pieces(&self) -> (Vec<base_core::geom::Polyline>, Vec<base_core::geom::Polyline>) {
        use base_core::geom::{Polyline, Pt};
        let t = self.stock.thickness;
        let falls = |layer: usize| self.layers.get(layer).is_some_and(|l| l.enabled && l.op == crate::layers::Operation::ProfileInside && !l.tabs.enabled && l.depth >= t - 1e-6);
        let h = self.device.area.y;
        let of = |scene: &base_core::scene::Scene, xf: Option<base_core::geom::Xf>| -> Vec<Polyline> {
            scene.shapes.iter().filter(|s| falls(s.layer)).flat_map(|s| {
                let s = match xf {
                    Some(x) => base_core::scene::Shape { xf: s.xf.then(x), ..s.clone() },
                    None => s.clone(),
                };
                s.polys().into_iter().filter(|p| p.closed).map(|p| Polyline::new(p.pts.iter().map(|q| Pt::new(q.x, h - q.y)).collect(), true)).collect::<Vec<_>>()
            }).collect()
        };
        // A post or a block: the windows of the shown face (those of the other faces fall out of them, `solid_view`).
        if self.two.as_ref().is_some_and(|t| t.is_solid()) {
            return (of(&self.scene, None), vec![]);
        }
        let (a, b) = self.sides_scenes();
        let (w, hh) = self.sides_size();
        let turn = base_core::setup::turn(self.stock.flip, w, hh);
        (of(a, None), b.map_or(vec![], |b| of(b, Some(turn))))
    }

    /// The faces of a post or a block for the 3D view: each carved by its program (the shown one is carved by the view itself, up to
    /// the slider), with its windows fallen out, and where it lies to the shown face. Made again when the project changes.
    pub(crate) fn solid_faces(&mut self) -> Option<Vec<(Option<usize>, view3d::Affine3, [f64; 2], f64, char)>> {
        use base_core::faces::Solid;
        use base_core::geom::{Polyline, Pt};
        let solid = self.solid().filter(|_| self.two.as_ref().is_some_and(|t| t.is_solid()))?;
        let shown = self.two.as_ref()?.shown;
        let (stamp, progs) = self.solid3d.as_ref()?;
        let stamp = *stamp;
        let n = solid.count();
        let moved = |from: usize, to: usize| base_ui::view3d::face_move(&solid, from, to);
        // The faces are made again for another quality of the rendering too.
        let detail = base_ui::view3d::quality_detail(self.ed.grid_prefs.render_quality);
        let stamp = stamp ^ (self.ed.grid_prefs.render_quality as u64).rotate_left(56);
        self.face_surfaces.resize_with(n, || None);
        let tool_of = |layer: usize| self.layers.get(layer).and_then(|l| l.tool.as_deref()).and_then(|id| self.tools.get(id)).cloned();
        for j in (0..n).filter(|j| *j != shown) {
            if self.face_surfaces[j].as_ref().is_some_and(|(k, _)| *k == stamp) {
                continue;
            }
            let f = solid.face(j);
            let region = Region { min: [0.0, 0.0], max: [f.w, f.h] };
            let mut s = progs.get(j).and_then(|p| view3d::Surface::of((stamp, j, [0; 5]), &p.moves, tool_of, region, f.depth, detail));
            // The windows of the face, cut round its whole depth without tabs, fall out.
            let falls = |layer: usize| self.layers.get(layer).is_some_and(|l| l.enabled && l.op == crate::layers::Operation::ProfileInside && !l.tabs.enabled && l.depth >= f.depth - 1e-6);
            let pieces: Vec<Polyline> = self.face_scene(j).shapes.iter().filter(|s| falls(s.layer)).flat_map(|s| s.polys().into_iter().filter(|p| p.closed).map(|p| Polyline::new(p.pts.iter().map(|q| Pt::new(q.x, f.h - q.y)).collect(), true)).collect::<Vec<_>>()).collect();
            if let Some(s) = s.as_mut() {
                s.fall_out(&pieces, f.depth);
            }
            self.face_surfaces[j] = Some((stamp, s));
        }
        Some(
            (0..n)
                .map(|j| {
                    let f = solid.face(j);
                    (Some(j).filter(|j| *j != shown), moved(j, shown), [f.w, f.h], f.depth, Solid::letter(j))
                })
                .collect(),
        )
    }

    /// The program is made again when the project changed since it was made.
    pub(crate) fn refresh_program(&mut self) {
        if self.prog.is_none() || self.prog_rev != self.job_stamp() {
            self.prog = Some(std::sync::Arc::new(self.preview_program()));
            self.prog_rev = self.job_stamp();
        }
    }

    /// The toolpaths over the work area (the Toolpaths button): cuts in the colour of their layer, the moves above the
    /// material in grey.
    pub(crate) fn paint_toolpaths(&mut self, v: &base_ui::editor::CanvasView) {
        if !self.toolpaths_on {
            return;
        }
        // Not made again while a shape is being dragged (a big job would be made at every frame of the drag): the old toolpaths
        // stay until the drag ends.
        if self.ed.drag.is_none() || self.prog.is_none() {
            self.refresh_program();
        }
        let Some(prog) = self.prog.as_ref() else { return };
        let h = self.device.area.y;
        let to_screen = |p: toolpath::P3| self.w2s(v.origin, base_core::geom::Pt::new(p[0], h - p[1]));
        // Moves that follow each other are one line, and what is too small or out of sight is left out (see `view3d::Lines`).
        // Only on the work area: the part of a path that reaches past its edge is cut off there.
        let bed = egui::Rect::from_two_pos(self.w2s(v.origin, base_core::geom::Pt::new(0.0, 0.0)), self.w2s(v.origin, base_core::geom::Pt::new(self.device.area.x, h)));
        let on_bed = v.painter.with_clip_rect(v.painter.clip_rect().intersect(bed.expand(1.0)));
        let mut lines = crate::view3d::Lines::new(on_bed.clip_rect());
        let rapid = egui::Stroke::new(0.6, Color32::from_rgb(0x70, 0x90, 0xc0).gamma_multiply(0.8));
        for m in &prog.moves {
            match m.kind {
                toolpath::MoveKind::Cut => {
                    let c = self.layers.get(m.layer).map_or(Color32::RED, |l| l.color32());
                    lines.add(to_screen(m.from), to_screen(m.to), egui::Stroke::new(1.5, c), false);
                }
                toolpath::MoveKind::Rapid => lines.add(to_screen(m.from), to_screen(m.to), rapid, false),
                _ => {}
            }
        }
        lines.paint(&on_bed);
    }

    /// The camera view in the work area, in place of the drawing.
    pub(crate) fn camera_work_panel(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("camera_work_area").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(8).show(ui, |ui| self.camera_tab(ui));
        });
    }

    /// Open the 3D window with a fresh program.
    pub(crate) fn open_preview(&mut self) {
        self.note_outside();
        self.prog = Some(std::sync::Arc::new(self.preview_program()));
        self.prog_rev = self.job_stamp();
        self.pv_hold.refresh();
        self.show_3d = true;
        self.panes.select(base_ui::work_panes::Content::Preview);
    }

    /// The G-code of the drawing as text (with the postprocessors), and the program it was made from. `None` (the reason is in the
    /// status line) when there is nothing to cut or a postprocessor failed.
    pub(crate) fn gcode_text(&mut self, name: &str) -> Option<(String, toolpath::Program)> {
        if !self.gcode_variables_ok() {
            return None;
        }
        let prog = self.make_program();
        if prog.is_empty() {
            self.status = self.nothing_to_cut();
            return None;
        }
        let text = toolpath::to_gcode_info(&prog, &self.device.with_stock(&self.stock), &self.layers, &self.tools, &self.gcode_info(name));
        let text = self.postprocessed(text)?;
        Some((text, prog))
    }

    /// What the variables of the own G-code are made of: the project, the machine and the moment (the box and the layer are filled
    /// in when the program is written).
    pub(crate) fn gcode_info(&self, name: &str) -> base_core::gcode_out::Info {
        base_core::gcode_out::Info { project_name: name.to_string(), project_path: self.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default(), notes: self.description.clone(), ..base_core::gcode_out::Info::now() }
    }

    /// Are the variables in the own G-code of the device all known? When not, the reason goes to the status line and the file is
    /// not made.
    pub(crate) fn gcode_variables_ok(&mut self) -> bool {
        match self.device.gcode.check_variables() {
            Ok(()) => true,
            Err(e) => {
                self.status = trf("The own G-code of the device: {}", &[&e]);
                false
            }
        }
    }

    pub(crate) fn gcode_name(&self) -> String {
        self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "untitled".into())
    }

    /// Ask where to write the G-code and write it.
    pub(crate) fn export_gcode(&mut self) {
        if self.two.is_some() && !self.selection_only {
            // A two-sided project: asked first whether in one file or in two (`export_sides`).
            self.sides_save.ask_save();
            return;
        }
        let name = self.gcode_name();
        let Some((text, prog)) = self.gcode_text(&name) else { return };
        let Some(p) = rfd::FileDialog::new().add_filter("G-code", &["nc", "gcode", "ngc"]).set_file_name(format!("{name}.nc")).save_file() else { return };
        self.status = match std::fs::write(&p, &text) {
            Ok(()) => trf("Saved {}", &[&p.display()]),
            Err(e) => trf("Could not save: {}", &[&e]),
        };
        if let Some(n) = &self.post_note {
            self.status.push_str(&format!(" — {n}"));
        }
        if !prog.warnings.is_empty() {
            self.status.push_str(&format!(" ({})", prog.warnings.iter().map(|w| w.text()).collect::<Vec<_>>().join("; ")));
        }
        if self.ed.grid_prefs.gcode_preview_after_save && p.exists() {
            self.time_gcode_for_device();
            if let Err(e) = base_ui::gcode_view_ui::open(&mut self.gcode_view, p) {
                self.status = e;
            }
        }
    }

    /// The G-code of the project as text in a tab of its own (coloured, open to edits); nothing is written to the disk. A project has
    /// one such tab: when it is open already it is shown (and made again when nothing was changed by hand).
    pub(crate) fn preview_gcode(&mut self) {
        self.note_outside();
        if self.two.is_some() && !self.selection_only {
            // A two-sided job: asked first whether as one text or one for each side (`show_sides`).
            self.sides_save.ask_show();
            return;
        }
        // The name of the project goes into the G-code (as when it is exported); the name of the file is the tab's.
        let stem = self.gcode_name();
        let name = format!("{stem}.nc");
        let slot = self.slot;
        let Some((text, prog)) = self.gcode_text(&stem) else { return };
        match self.gcode_texts.iter_mut().find(|g| g.slot == slot) {
            Some(g) => {
                if !g.dirty() {
                    g.replace(text);
                }
                g.name = name;
                // The G-code made again opens at its first line.
                g.to_start();
                self.panes.select(base_ui::work_panes::Content::GcodeText(slot));
            }
            None => self.gcode_texts.push(base_ui::gcode_text_ui::GcodeText::new(slot, &name, text)),
        }
        let stamp = self.gcode_stamp();
        if let Some(g) = self.gcode_texts.iter_mut().find(|g| g.slot == slot && !g.dirty()) {
            g.stamp = stamp;
        }
        self.status = if prog.warnings.is_empty() { tr("The G-code is shown, nothing is saved").to_string() } else { format!("{} ({})", tr("The G-code is shown, nothing is saved"), prog.warnings.iter().map(|w| w.text()).collect::<Vec<_>>().join("; ")) };
    }

    /// The picture a relief can be made of: the selected one on a layer that engraves it as a relief, else the first such picture.
    pub(crate) fn relief_picture(&self) -> Option<&base_core::scene::Shape> {
        use base_core::scene::Kind;
        let picks = |id: Option<u64>| {
            self.scene.shapes.iter().find(|s| matches!(s.kind, Kind::Image(_)) && id.map_or(true, |i| s.id == i) && self.layers.get(s.layer).is_some_and(|l| l.op == crate::layers::Operation::Picture && l.picture == crate::layers::PictureMethod::Relief))
        };
        self.ed.sel.iter().find_map(|id| picks(Some(*id))).or_else(|| picks(None))
    }

    /// The relief of that picture as an STL model.
    pub(crate) fn relief_model(&self) -> Option<Vec<u8>> {
        use base_core::scene::Kind;
        let shape = self.relief_picture()?;
        let Kind::Image(im) = &shape.kind else { return None };
        let layer = &self.layers[shape.layer];
        let tool = layer.tool.as_deref().and_then(|id| self.tools.get(id))?;
        let step = (tool.dims.diameter * layer.step_over_pct / 100.0).max(0.05);
        // The model is not turned by the scan angle: it is the picture as it lies.
        let map = crate::relief::HeightMap::of(shape, im, step, 0.0, layer.depth)?;
        Some(crate::relief::stl(&map, self.stock.thickness))
    }

    /// File > Import > Import 3D model as relief…
    pub(crate) fn import_model_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("3D model", &["stl", "obj", "3mf"]).pick_file() {
            self.import_model(p);
        }
    }

    /// A 3D model (STL, OBJ, 3MF) seen from above becomes a picture of depths on a layer that cuts a 3D relief: the highest
    /// point of the model is left uncut, the lowest is the full depth (the height of the model, or the thickness of the material).
    pub(crate) fn import_model(&mut self, path: std::path::PathBuf) {
        use crate::layers::{Operation, PictureMethod};
        if self.screen == Screen::Start {
            self.new_design();
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let read = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| crate::model3d::read(&name, &b));
        let tris = match read {
            Ok(t) => t,
            Err(e) => {
                self.status = trf("Could not import the model {}: {}", &[&name, &e]);
                return;
            }
        };
        let [w, h, height] = crate::model3d::size(&tris);
        let Some(im) = crate::model3d::depth_map(&tris, &name, 0.25) else {
            self.status = trf("The model {} has no area seen from above", &[&name]);
            return;
        };
        // A layer that already cuts a relief, else the first layer with nothing on it.
        let used: std::collections::HashSet<usize> = self.scene.shapes.iter().map(|s| s.layer).collect();
        let relief = |l: &crate::layers::MillLayer| l.op == Operation::Picture && l.picture == PictureMethod::Relief;
        let li = self.layers.iter().position(relief).or_else(|| (0..self.layers.len()).find(|i| !used.contains(i))).unwrap_or(self.layers.len() - 1);
        self.checkpoint();
        if !relief(&self.layers[li]) {
            let ball = self.tools.all().find(|t| t.kind == crate::tools::ToolKind::BallNose).cloned();
            let l = &mut self.layers[li];
            l.op = Operation::Picture;
            l.picture = PictureMethod::Relief;
            l.depth = height.min(self.stock.thickness).max(0.1);
            if let Some(t) = ball {
                l.use_tool(&t);
            }
        }
        let id = self.scene.add(li, base_core::scene::Kind::Image(im), base_core::geom::Xf::IDENTITY);
        self.ed.sel = std::iter::once(id).collect();
        self.ed.node_sel.clear();
        self.touch_rev();
        self.ed.view.need_fit = true;
        self.status = trf("Imported the model {} as a relief on layer {}: {} x {} x {} mm", &[&name, &self.layers[li].name, &format!("{w:.1}"), &format!("{h:.1}"), &format!("{height:.1}")]);
        if height > self.stock.thickness + 1e-9 {
            self.status.push_str(&format!(" — {}", tr("the model is higher than the material: the relief is cut only as deep as the layer says")));
        }
    }

    /// Milling > Export relief as STL…
    pub(crate) fn export_relief(&mut self) {
        let Some(bytes) = self.relief_model() else {
            self.status = tr("There is no relief to export: put a picture on a layer with the Picture operation and the 3D relief method.").to_string();
            return;
        };
        self.save_stl(bytes, "relief");
    }

    /// Ask where to put the STL model and write it.
    fn save_stl(&mut self, bytes: Vec<u8>, fallback: &str) {
        // A drawing opened with the open password is not taken out of the program.
        if self.lock.locked() {
            self.status = base_ui::protect_ui::locked_message();
            return;
        }
        let name = self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| fallback.into());
        let Some(p) = rfd::FileDialog::new().add_filter("STL", &["stl"]).set_file_name(format!("{name}.stl")).save_file() else { return };
        self.status = match std::fs::write(&p, bytes) {
            Ok(()) => trf("Saved {}", &[&p.display()]),
            Err(e) => trf("Could not save: {}", &[&e]),
        };
    }

    /// The milled piece as the 3D view shows it (the cuts done up to the slider) as an STL model: the stock with the grooves of
    /// the bits in it. `None` when no cut has been made yet.
    pub(crate) fn view_model(&self) -> Option<Vec<u8>> {
        let prog = self.prog.as_ref()?;
        let region = self.within_area(Region::of(prog, self.shapes_box())?)?;
        let (done, _) = view3d::position_at(prog, self.view.progress);
        let moves = &prog.moves[..done.min(prog.moves.len())];
        let tool_of = |layer: usize| self.layers.get(layer).and_then(|l| l.tool.as_deref()).and_then(|id| self.tools.get(id)).cloned();
        let (cols, rows, step, z) = crate::relief::carved_surface(moves, tool_of, (region.min, region.max), self.stock.thickness, crate::relief::Limits::EXPORT);
        if z.iter().all(|h| *h == 0.0) {
            return None;
        }
        Some(crate::relief::stl_of(cols, rows, step, |c, r| z[r * cols + c], self.stock.thickness))
    }

    /// The part of `r` on the work area (with a rotary attachment the way round is not cut). `None` when nothing of it is.
    pub(crate) fn within_area(&self, r: Region) -> Option<Region> {
        if self.device.rotary.enabled {
            return Some(r);
        }
        let (w, h) = (self.device.area.x, self.device.area.y);
        let min = [r.min[0].max(0.0), r.min[1].max(0.0)];
        let max = [r.max[0].min(w), r.max[1].min(h)];
        (max[0] > min[0] && max[1] > min[1]).then_some(Region { min, max })
    }

    /// With a rotary attachment the block is the cylinder round the workpiece: the whole way round, centred on the job.
    pub(crate) fn rotary_view(&self, region: Option<Region>) -> (Option<Region>, Option<view3d::Cyl>) {
        let Some(r) = region else { return (None, None) };
        let rot = &self.device.rotary;
        if !rot.enabled || rot.diameter <= 0.0 {
            return (Some(r), None);
        }
        let (round, cy) = r.round(rot.circumference());
        (Some(round), Some(view3d::Cyl { r: rot.diameter / 2.0, cy }))
    }

    /// The button of the preview: Export the milled piece as STL.
    pub(crate) fn export_view(&mut self) {
        if self.device.rotary.enabled {
            // The model is a plate with the cuts on it; wrapped round a workpiece it would be wrong.
            self.status = tr("The milled piece cannot be exported as STL while a rotary attachment is chosen.").to_string();
            return;
        }
        match self.view_model() {
            Some(bytes) => self.save_stl(bytes, "milled"),
            None => self.status = tr("Nothing to export: the job has no cuts yet.").to_string(),
        }
    }

    pub(crate) fn preview_window(&mut self, _ctx: &egui::Context) {
        if !self.show_3d {
            self.pv_tab_seen = false;
            self.pv_tab_shown = false;
            return;
        }
        // The preview is a tab of the work area (drawn by `preview_work_panel`); it is shown the first time it opens. A window of its
        // own is the tab that the person took out (`work_panes`), never a second copy.
        if !self.pv_tab_seen {
            self.pv_tab_shown = true;
            self.cam_ws_shown = false;
        }
        self.pv_tab_seen = true;
    }

    /// The options, totals and the picture (the same in the window and in the tab).
    /// The side or face chosen in it, when another one than the shown was.
    pub(crate) fn preview_body(&mut self, ui: &mut egui::Ui) -> Option<usize> {
        self.refresh_sides3d();
        // A post or a block: all its faces round the shown one, which lies as the machine sees it.
        let solid_faces = self.solid_faces();
        let shown_face = self.two.as_ref().map(|t| t.shown);
        let solid = self.solid();
        let mut want_face = None;
        self.view.under = self.two.is_some();
        let prog: &Program = self.prog.as_ref().expect("the program was made above");
        // A two-sided project shows both sides on one block: side A from the top, side B from the bottom (the side shown in the
        // editor plays, the other is done).
        let sides = self.sides3d.as_ref().map(|(_, top, bottom)| (top, bottom));
        let shown_b = self.two.as_ref().is_some_and(|t| t.shown_b());
        let top_prog = sides.map_or(prog, |(t, _)| t);
        let region = match sides {
            Some((t, b)) => Region::of_two(t, b, self.shapes_box()),
            None => Region::of(prog, self.shapes_box()),
        };
        // Never past the work area: what lies beside it is not shown.
        let region = region.and_then(|r| self.within_area(r));
        // The whole shown face of a post or a block (its work area is the face).
        let region = if solid_faces.is_some() { Some(Region { min: [0.0, 0.0], max: [self.stock.width.max(1.0), self.stock.height.max(1.0)] }) } else { region };
        let (region, rotary) = self.rotary_view(region);
        // The depth the cuts can go: the thickness of the material, or the radius of a workpiece on a rotary.
        let depth = rotary.map_or(self.stock.thickness, |c| c.r);
        let mut stl = false;
        ui.horizontal_wrapped(|ui| {
            // A job on more than one side: the side or the face to look at and to play, the same as the one of the work area.
            if let (Some(solid), Some(shown)) = (solid.as_ref(), shown_face) {
                for i in 0..solid.count() {
                    let r = ui.selectable_label(shown == i, base_ui::two_sided::face_label(solid, i));
                    let r = if solid.count() > 2 { r.on_hover_text(base_ui::two_sided::face_tip(solid, i)) } else { r };
                    if r.clicked() && shown != i {
                        want_face = Some(i);
                    }
                }
                ui.separator();
            }
            ui.selectable_value(&mut self.view.top, false, "3D");
            ui.selectable_value(&mut self.view.top, true, tr("From above"));
            ui.separator();
            base_ui::widgets::toggle(ui, &mut self.view.show_stock, tr("Material"), "");
            let c = self.stock.color;
            base_ui::widgets::area_colour(ui, tr("Material colour"), &mut self.ed.grid_prefs.preview_color, egui::Color32::from_rgb(c[0], c[1], c[2]));
            ui.separator();
            base_ui::widgets::toggle(ui, &mut self.view.show_cuts, tr("Cuts"), "");
            base_ui::widgets::toggle(ui, &mut self.view.show_rapids, tr("Moves at the safe height"), "");
            base_ui::widgets::toggle(ui, &mut self.view.show_project, tr("Project on the material"), tr("The shapes of the drawing over the top of the material, in the colour of their layer"));
            base_ui::widgets::toggle(ui, &mut self.view.show_dims, tr("Dimensions"), tr("Show the sizes of the job as on a technical drawing"));
            ui.separator();
            // Only the icon: what it does is in the tooltip.
            stl = !self.lock.locked() && Self::preview_stl_button(ui);
        });
        // While the job plays or the slider is dragged the pictures are made coarser, so they follow; when it stops they are made
        // again at the quality of the program options.
        let slid = ui.horizontal(|ui| self.playback.show(ui, &mut self.view.progress)).inner;
        self.view.busy = slid || self.playback.playing;
        let secs = prog.estimate_seconds(&self.device);
        ui.label(RichText::new(trf("Time {} / {}", &[&base_ui::widgets::fmt_time(secs * self.view.progress as f64), &base_ui::widgets::fmt_time(secs)])).strong());
        ui.label(RichText::new(trf("Cuts: {} m, about {} min", &[&format!("{:.2}", prog.cut_length() / 1000.0), &format!("{:.1}", secs / 60.0)])).color(theme::text_dim()));
        for w in &prog.warnings {
            ui.label(RichText::new(format!("• {}", w.text())).color(egui::Color32::from_rgb(0xd0, 0x70, 0x20)));
        }
        match region {
            Some(region) => {
                // The carved stock is made again only when the program, the slider or the stock changed.
                let done = if sides.is_some() && shown_b { top_prog.moves.len() } else { view3d::position_at(top_prog, self.view.progress).0.min(top_prog.moves.len()) };
                let bits = |v: f64| v.to_bits();
                // The quality of the rendering is in the key: another one makes the surface again.
                let quality = if self.view.busy { self.ed.grid_prefs.render_quality.min(2) } else { self.ed.grid_prefs.render_quality };
                let detail = base_ui::view3d::quality_detail(quality);
                let key = (self.prog_rev, done, [bits(region.min[0]), bits(region.min[1]), bits(region.max[0]), bits(region.max[1]), bits(depth) ^ (quality as u64).rotate_left(56)]);
                let tool_of = |layer: usize| self.layers.get(layer).and_then(|l| l.tool.as_deref()).and_then(|id| self.tools.get(id)).cloned();
                // The bottom face of a two-sided project, carved by side B the same way.
                // The windows cut round the whole thickness fall out once their side is done, out of both faces.
                let a_done = done == top_prog.moves.len();
                let (fallen_a, fallen_b) = if rotary.is_none() { self.fallen_pieces() } else { (vec![], vec![]) };
                if let (Some((_, b)), true) = (sides, self.view.show_stock) {
                    let b_done = if shown_b { view3d::position_at(b, self.view.progress).0.min(b.moves.len()) } else { b.moves.len() };
                    let b_key = (self.prog_rev, b_done, key.2);
                    if self.surface_b.as_ref().map(|(k, _)| *k) != Some(b_key) {
                        let mut s = view3d::Surface::of(b_key, &b.moves[..b_done], tool_of, region, depth, detail);
                        if let Some(s) = s.as_mut() {
                            s.fall_out(if b_done == b.moves.len() { &fallen_b } else { &[] }, depth);
                            s.fall_out(if a_done { &fallen_a } else { &[] }, depth);
                        }
                        self.surface_b = Some((b_key, s));
                    }
                }
                let b_complete = sides.is_some_and(|(_, b)| !shown_b || view3d::position_at(b, self.view.progress).0 >= b.moves.len());
                if self.view.show_stock && self.surface.as_ref().map(|s| s.key) != Some(key) {
                    self.surface = view3d::Surface::of(key, &top_prog.moves[..done], tool_of, region, depth, detail);
                    if let Some(s) = self.surface.as_mut() {
                        s.fall_out(if a_done { &fallen_a } else { &[] }, depth);
                        s.fall_out(if b_complete { &fallen_b } else { &[] }, depth);
                    }
                    if self.surface.is_none() {
                        // Nothing is cut: remember that by a surface that is not there (no key to compare), so it is not tried again each frame.
                        self.surface_none = Some(key);
                    }
                }
                let surface = if self.surface_none == Some(key) { None } else { self.surface.as_ref() };
                if self.view.show_project {
                    let key = (self.rev, self.device.area.y.to_bits(), self.layers.iter().map(|l| l.visible).collect::<Vec<_>>());
                    if self.project_lines.as_ref().map(|(k, _)| k) != Some(&key) {
                        self.project_lines = Some((key, view3d::project_lines(&self.scene, &self.layers, self.device.area.y)));
                    }
                }
                let project = self.project_lines.as_ref().map_or(&[][..], |(_, l)| &l[..]);
                // The material in the colour chosen for the preview, or its own.
                let mut stock = self.stock.clone();
                if let Some(c) = self.ed.grid_prefs.preview_color {
                    stock.color = [c[0], c[1], c[2]];
                }
                let area_h = self.device.area.y;
                let parts = if self.view.show_dims {
                    let milled = self.scene.shapes.iter().filter(|s| self.layers.get(s.layer).is_some_and(|l| l.enabled && l.visible) && !crate::layers::is_boundary(&self.layers, s));
                    base_ui::dims::Features::of(milled, &|p| base_core::geom::Pt::new(p.x, area_h - p.y))
                } else {
                    base_ui::dims::Features::default()
                };
                let bottom = sides.map(|(_, b)| view3d::Bottom { prog: b, surface: self.surface_b.as_ref().and_then(|(_, s)| s.as_ref()), animated: shown_b });
                // The shown face is carved by the view itself (up to the slider), the others by their whole jobs.
                let solid_view = solid_faces.as_ref().zip(shown_face).map(|(faces, shown)| view3d::SolidView {
                    faces: faces
                        .iter()
                        .map(|(j, to_view, size, depth, letter)| {
                            let carved = match j {
                                Some(j) => self.face_surfaces.get(*j).and_then(|s| s.as_ref()).and_then(|(_, s)| s.as_ref()),
                                None => surface,
                            };
                            view3d::SolidFace { carved: carved.map(|c| c as &dyn view3d::Carved), to_view: *to_view, size: *size, depth: *depth, letter: *letter }
                        })
                        .collect(),
                    shown,
                    colour: stock.color,
                    key: {
                        use std::hash::{Hash, Hasher};
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        (self.solid3d.as_ref().map_or(0, |(k, _)| *k), surface.map(|s| s.key)).hash(&mut h);
                        h.finish()
                    },
                    cache: &self.solid_pic,
                });
                let sc = Scene3d { surface, prog: top_prog, region, stock: &stock, dev: &self.device, layers: &self.layers, project, rotary, parts: &parts, units: base_ui::editor::EditorHost::units(self), bottom, solid: solid_view, quality, back: Some(base_ui::editor::EditorHost::workspace_fill(self)) };
                view3d::show(ui, &mut self.view, &sc);
            }
            None => {
                ui.add_space(30.0);
                ui.label(RichText::new(tr("There is nothing to show yet: draw shapes and put them on layers that have a bit.")).color(theme::text_dim()));
            }
        }
        if stl {
            self.export_view();
        }
        want_face
    }

    /// The button that exports the view as an STL model.
    fn preview_stl_button(ui: &mut egui::Ui) -> bool {
        base_ui::widgets::icon_button(ui, "download", &tr("Export the milled piece as STL…"), true, 22.0)
    }

    /// The preview as a tab of the work area, in place of the drawing.
    pub(crate) fn preview_work_panel(&mut self, ui: &mut egui::Ui) {
        // The whole tab has the colour under the work area (of the theme, or the one of the view options), not the black of the window.
        let fill = base_ui::editor::EditorHost::workspace_fill(self);
        ui.painter().rect_filled(ui.max_rect(), 0.0, fill);
        // A click beside the preview (or in another window) stops the animation.
        if self.playback.playing && base_ui::playback::clicked_away(ui, ui.max_rect()) {
            self.playback.playing = false;
        }
        // Made when the tab is opened or gone to, not while the project changes: until then it is drawn from what it was made from.
        let stale = self.hold_preview(ui.ctx());
        self.pv_hold.title(ui, stale);
        let mut held = if stale { self.pv_hold.take() } else { None };
        if let Some(s) = held.as_mut() {
            self.swap_previewed(s);
        }
        let want = egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 3 }).show(ui, |ui| self.preview_body(ui)).inner;
        if let Some(mut s) = held {
            self.swap_previewed(&mut s);
            self.pv_hold.give_back(s);
        }
        if let Some(want) = want {
            // The side or the face chosen in the preview: shown in the work area too.
            self.show_face(want);
            self.pv_hold.refresh();
            ui.ctx().request_repaint();
        }
    }

    /// Make the preview when it is due; `true` when the project has changed since it was made.
    fn hold_preview(&mut self, ctx: &egui::Context) -> bool {
        if self.pv_hold.begin(ctx, self.slot) {
            self.refresh_program();
            self.pv_hold.keep(self.slot, self.job_stamp(), self.previewed());
        }
        let stamp = self.job_stamp();
        let stale = self.pv_hold.stale(stamp);
        // The toolpaths over the work area may have made the program of another moment in the meantime.
        if !stale && (self.prog.is_none() || self.prog_rev != stamp) {
            if let Some(s) = self.pv_hold.state() {
                (self.prog, self.prog_rev) = (s.prog.clone(), s.prog_rev);
            }
        }
        stale
    }

    /// Is the preview a tab of the work area (so that the bar of the tabs has one for it)?
    pub(crate) fn preview_work_tab(&self) -> bool {
        // The preview is a tab (or a window of its own that the person took the tab out into); it is not a floating window of the program.
        self.show_3d
    }

    /// The tab was closed with its cross.
    pub(crate) fn preview_close(&mut self) {
        self.show_3d = false;
        self.pv_tab_shown = false;
        self.playback.playing = false;
    }
}

#[cfg(test)]
mod tests {
    use crate::App;
    use base_core::geom::Xf;
    use base_core::scene::Kind;

    #[test]
    fn the_preview_never_holds_what_lies_beside_the_work_area() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        let (w, h) = (a.device.area.x, a.device.area.y);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        let on = a.preview_program().moves.len();
        assert!(on > 0);
        // Beside the work area, right and below: neither in the preview nor in the G-code.
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(w + 50.0, 20.0));
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, h + 50.0));
        a.touch_rev();
        assert_eq!(a.preview_program().moves.len(), on);
        assert_eq!(a.make_program().moves.len(), on);
        a.open_preview();
        assert!(a.show_3d);
        assert_eq!(a.prog.as_ref().unwrap().moves.len(), on);
    }

    /// A click on the drawing beside the preview (or in another window) stops the animation; a click on the preview does not.
    #[test]
    fn a_click_beside_the_preview_stops_its_animation() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.open_preview();
        let mut t = 0.0;
        let mut frame = |a: &mut App, events: Vec<egui::Event>| {
            t += 0.05;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0));
            let mut out = ctx.run_ui(egui::RawInput { events, time: Some(t), screen_rect: Some(screen), ..Default::default() }, |ui| {
                a.preview_window(ui.ctx());
                egui::Panel::left("drawing").exact_size(400.0).resizable(false).show(ui, |ui| { ui.allocate_space(ui.available_size()); });
                egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
            });
            out.textures_delta.clear();
        };
        let click = |x: f32| {
            let pos = egui::pos2(x, 690.0);
            vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }, egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }]
        };
        frame(&mut a, vec![]);
        a.playback.playing = true;
        a.view.progress = 0.0;
        frame(&mut a, click(900.0));
        assert!(a.playback.playing, "a click on the preview leaves it playing");
        frame(&mut a, click(100.0));
        assert!(!a.playback.playing, "a click on the drawing stops it");
        a.playback.playing = true;
        a.view.progress = 0.0;
        frame(&mut a, vec![egui::Event::WindowFocused(false)]);
        assert!(!a.playback.playing, "a click in another window stops it");
    }

    #[test]
    fn the_preview_is_made_again_when_it_is_asked_for_and_is_drawn() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.open_preview();
        assert!(a.show_3d && a.prog.as_ref().unwrap().is_empty());
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        for asked in [false, true] {
            if asked {
                a.pv_hold.refresh();
            }
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                a.preview_window(ui.ctx());
                egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
            });
            out.textures_delta.clear();
            assert_eq!(!a.prog.as_ref().unwrap().is_empty(), asked, "the new shape is milled once it is asked for");
        }
        assert_eq!(a.prog_rev, a.job_stamp());
        // The two fits: the whole work area shows more than the small shape, so it zooms less.
        let mut zoom_of = |fit| {
            a.view.fit = Some(fit);
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
            out.textures_delta.clear();
            assert!(a.view.fit.is_none(), "the request is done by the picture");
            a.view.zoom
        };
        let area = zoom_of(crate::view3d::Fit::Area);
        let elements = zoom_of(crate::view3d::Fit::Elements);
        assert!(elements > area, "{elements} > {area}");
    }

    /// The preview in a pane beside the drawing: the changes of the drawing make no preview; a click on its button goes to the tab and
    /// makes it, and the next one closes it.
    #[test]
    fn a_preview_beside_the_drawing_waits_until_it_is_gone_to_and_its_button_brings_it_to_the_front_first() {
        use base_ui::work_panes::Content;
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.new_design();
        a.toolpaths_on = false;
        let doc = Content::Doc(a.slot);
        let frame = |a: &mut App| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                a.preview_window(ui.ctx());
                egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
            });
            out.textures_delta.clear();
        };
        let moves = |a: &App| a.pv_hold.state().unwrap().prog.as_ref().unwrap().moves.len();
        a.toggle_preview(&ctx);
        frame(&mut a);
        a.panes.move_to(Content::Preview, 1, None);
        a.panes.select(doc);
        frame(&mut a);
        assert_eq!(moves(&a), 0);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        for _ in 0..3 {
            frame(&mut a);
        }
        assert!(moves(&a) == 0 && a.pv_hold.stale(a.job_stamp()), "not while the drawing is worked on");
        assert_eq!(a.scene.shapes.len(), 1, "the drawing is back in its place");
        a.toggle_preview(&ctx);
        frame(&mut a);
        assert!(a.show_3d && moves(&a) > 0 && !a.pv_hold.stale(a.job_stamp()), "gone to: made now");
        a.toggle_preview(&ctx);
        frame(&mut a);
        assert!(!a.show_3d, "it was in use: closed");
        // As a tab behind the drawing: to the front first.
        a.toggle_preview(&ctx);
        frame(&mut a);
        a.panes.select(doc);
        frame(&mut a);
        a.toggle_preview(&ctx);
        assert!(a.show_3d && a.panes.panes[a.panes.focus].shown() == Some(Content::Preview));
        a.toggle_preview(&ctx);
        assert!(!a.show_3d);
    }

    /// While the project is worked on beside a preview nothing of the preview is made again, also when the toolpaths over the work area
    /// follow the drawing.
    #[test]
    fn nothing_of_a_preview_is_made_while_the_project_changes() {
        use base_ui::work_panes::Content;
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.new_design();
        a.stock.width = 200.0;
        a.stock.height = 100.0;
        a.layers[0].tool = Some("std-flat-3".into());
        a.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, Xf::translate(20.0, 20.0));
        a.make_two_sided(crate::materials::FlipAxis::SideToSide);
        a.toolpaths_on = true;
        a.touch_rev();
        let frame = |a: &mut App| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                a.preview_window(ui.ctx());
                egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
            });
            out.textures_delta.clear();
        };
        a.toggle_preview(&ctx);
        frame(&mut a);
        a.panes.move_to(Content::Preview, 1, None);
        a.panes.select(Content::Doc(a.slot));
        frame(&mut a);
        frame(&mut a);
        let made = |a: &App| (a.pv_hold.state().unwrap().prog.clone().unwrap(), a.sides3d.as_ref().map(|s| s.0), a.surface.as_ref().map(|s| s.key), a.surface_b.as_ref().map(|s| s.0));
        let before = made(&a);
        assert!(before.1.is_some() && before.2.is_some(), "the block is in the picture");
        for k in 0..3 {
            a.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(60.0 + 20.0 * k as f64, 20.0));
            a.touch_rev();
            frame(&mut a);
            assert_eq!(a.prog_rev, a.job_stamp(), "the toolpaths follow the drawing");
            let now = made(&a);
            assert!(std::sync::Arc::ptr_eq(&now.0, &before.0) && (now.1, now.2, now.3) == (before.1, before.2, before.3), "the preview is left alone");
        }
        a.pv_hold.refresh();
        frame(&mut a);
        let now = made(&a);
        assert!(!std::sync::Arc::ptr_eq(&now.0, &before.0) && now.1 != before.1 && now.2 != before.2);
    }

    /// The frame of a project without cuts goes round its shapes: only those on the work area, as the job.
    #[test]
    fn the_box_of_the_shapes_leaves_out_what_lies_beside_the_work_area() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.new_design();
        a.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0, 20.0));
        let on = a.shapes_box().unwrap();
        a.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(a.device.area.x + 50.0, 20.0));
        assert_eq!(a.shapes_box(), Some(on));
        a.layers[0].tool = Some("std-flat-3".into());
        let (lo, hi) = a.make_program().bounds.unwrap();
        assert!(lo[0] > 10.0 && hi[0] < 40.0, "the cuts, and so both frames, are of the shape on the work area");
    }

    #[test]
    fn the_preview_is_always_a_tab_of_the_work_area_and_draws_there() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        assert!(!a.preview_work_tab(), "closed to begin with");
        a.open_preview();
        assert!(a.preview_work_tab(), "a tab, not a floating window");
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        a.preview_close();
        assert!(!a.preview_work_tab() && !a.show_3d);
    }

    #[test]
    fn the_tab_opens_shown_again_after_it_was_closed_and_the_camera_tab_gives_way() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.open_preview();
        a.cam_ws_shown = true;
        a.preview_close();
        assert!(!a.show_3d && !a.pv_tab_shown);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        // Opened again: it is still a tab, and the shown one.
        a.open_preview();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        assert!(a.preview_work_tab() && a.pv_tab_shown && !a.cam_ws_shown);
    }

    #[test]
    fn with_a_rotary_the_block_is_the_cylinder_round_the_workpiece_and_the_stl_is_not_made() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.new_design();
        a.scene.add(0, base_core::scene::Kind::Rect { w: 40.0, h: 20.0 }, base_core::geom::Xf::translate(50.0, 60.0));
        a.layers[0].tool = Some("std-flat-3".into());
        a.open_preview();
        let prog = a.make_program();
        let r = crate::view3d::Region::of(&prog, None);
        let (plain, none) = a.rotary_view(r);
        assert!(none.is_none() && plain == r);
        a.device.rotary.enabled = true;
        a.device.rotary.diameter = 40.0;
        let (round, cyl) = a.rotary_view(r);
        let cyl = cyl.expect("a cylinder");
        assert_eq!(cyl.r, 20.0);
        assert!((round.unwrap().size()[1] - a.device.rotary.circumference()).abs() < 1e-9, "the whole way round");
        // The window is drawn, and the STL is refused with a word.
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            a.preview_window(ui.ctx());
            egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
        });
        out.textures_delta.clear();
        a.export_view();
        assert!(a.status.contains("rotary"), "{}", a.status);
    }

    #[test]
    fn the_view_is_exported_as_a_closed_stl_with_the_cuts_done_up_to_the_slider() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        a.open_preview();
        assert!(!a.prog.as_ref().unwrap().is_empty());
        a.view.progress = 0.0;
        assert!(a.view_model().is_none(), "nothing is cut at the start");
        a.view.progress = 1.0;
        let stl = a.view_model().expect("the whole job is cut");
        let n = u32::from_le_bytes([stl[80], stl[81], stl[82], stl[83]]) as usize;
        assert!(n > 100 && stl.len() == 84 + 50 * n);
        a.view.progress = 0.5;
        assert!(a.view_model().is_some(), "half of the job has cuts too");
    }

    #[test]
    fn the_material_takes_the_colour_chosen_in_the_bar_of_the_preview() {
        fn colours(shapes: &[egui::epaint::ClippedShape], out: &mut Vec<egui::Color32>) {
            fn walk(s: &egui::epaint::Shape, out: &mut Vec<egui::Color32>) {
                match s {
                    egui::epaint::Shape::Path(p) => out.push(p.fill),
                    egui::epaint::Shape::Mesh(m) => out.extend(m.vertices.iter().map(|v| v.color)),
                    egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                    _ => {}
                }
            }
            shapes.iter().for_each(|c| walk(&c.shape, out));
        }
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(20.0, 20.0));
        a.touch_rev();
        a.open_preview();
        let own = a.stock.color;
        // Pure blue: the shades of the faces keep red and green at nothing.
        let blue = |c: &egui::Color32| c.r() == 0 && c.g() == 0 && c.b() > 40;
        let draw = |a: &mut App| {
            let mut found = vec![];
            let mut label = false;
            for _ in 0..2 {
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    a.preview_window(ui.ctx());
                    egui::CentralPanel::no_frame().show(ui, |ui| a.preview_work_panel(ui));
                });
                out.textures_delta.clear();
                label |= out.shapes.iter().any(|s| matches!(&s.shape, egui::epaint::Shape::Text(t) if t.galley.text() == "Material colour"));
                colours(&out.shapes, &mut found);
            }
            assert!(label, "the colour is in the bar of the preview");
            found
        };
        assert!(!draw(&mut a).iter().any(blue));
        a.ed.grid_prefs.preview_color = Some([0, 0, 0xff, 0xff]);
        assert!(draw(&mut a).iter().any(blue), "the material is drawn blue");
        assert_eq!(a.stock.color, own, "the material of the project keeps its colour");
    }
}
