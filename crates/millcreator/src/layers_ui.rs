//! The Layers tab (what is done with the shapes of each layer) and the Material tab.
use base_ui::units_ui::UnitAfter;
use crate::layers::{Coolant, CutDir, Entry, Inlay, MillLayer, OutlinePass, Operation, PictureMethod, PocketPattern, ReliefPart, TabKind};
use crate::materials::{MaterialKind, MAX_THICKNESS};
use crate::App;
use base_ui::editor::EditorHost;
use base_ui::i18n::{tr, trf};
use base_ui::theme;
use base_ui::units_ui::drag_len;
use eframe::egui::{self, Color32, RichText};


/// The width of the column of the names in the two grids of the feeds, so that their fields stand one under the other.
const FEEDS_LABEL_W: f32 = 150.0;
impl App {
    /// How many shapes lie on each layer (its boundary left out).
    pub(crate) fn shapes_per_layer(&self) -> Vec<usize> {
        let mut n = vec![0; self.layers.len()];
        // The boundary of a layer is not one of its shapes: it is not cut.
        for s in self.scene.shapes.iter().filter(|s| !crate::layers::is_boundary(&self.layers, s)) {
            if let Some(c) = n.get_mut(s.layer) {
                *c += 1;
            }
        }
        n
    }

    /// The layers that hold pictures, from a drawing that was just opened or started: they were set up by the person who made it.
    pub(crate) fn reset_picture_layers(&mut self) {
        self.picture_layers = self.picture_layer_set();
    }

    fn picture_layer_set(&self) -> std::collections::HashSet<usize> {
        self.scene.shapes.iter().filter(|s| matches!(s.kind, base_core::scene::Kind::Image(_))).map(|s| s.layer).collect()
    }

    /// A picture put on a layer switches the layer to the Picture operation (once: afterwards the person decides).
    pub(crate) fn sync_picture_layers(&mut self) {
        let now = self.picture_layer_set();
        for &l in &now {
            if self.picture_layers.insert(l) {
                if let Some(layer) = self.layers.get_mut(l) {
                    layer.op = Operation::Picture;
                }
            }
        }
        self.picture_layers.retain(|l| now.contains(l));
    }

    /// Put the selected shapes on a layer.
    pub(crate) fn assign_selection_to_layer(&mut self, layer: usize) {
        let ids = self.scene.unlocked_ids(&self.ed.sel.iter().copied().collect::<Vec<_>>());
        if ids.is_empty() {
            return;
        }
        self.checkpoint();
        for id in ids {
            if let Some(s) = self.scene.shape_mut(id) {
                s.layer = layer;
            }
        }
        self.touch();
    }

    pub(crate) fn layers_panel(&mut self, ui: &mut egui::Ui) {
        let counts = self.shapes_per_layer();
        let active = self.ed.active_layer.min(self.layers.len().saturating_sub(1));
        let mut pick = None;
        let mut changed = false;
        let show_all = self.show_all_layers;
        let mut move_req: Option<(usize, bool)> = None;
        let order = crate::layers::layer_order(&self.layers);
        base_ui::widgets::list_with_splitter(ui, "layer_list", 190.0, |ui| {
            for i in order {
                // Of 64 layers show the ones with shapes and the one being edited (the colour bar has all of them).
                if !(show_all || counts[i] > 0 || i == active) {
                    continue;
                }
                let l = &mut self.layers[i];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    // The layers are done in the order of this list: from the top down.
                    if ui.add(egui::Button::image(base_ui::icons::slot(Some("chevron-up"), theme::text())).small()).on_hover_text(tr("Earlier in the job")).clicked() {
                        move_req = Some((i, true));
                    }
                    if ui.add(egui::Button::image(base_ui::icons::slot(Some("chevron-down"), theme::text())).small()).on_hover_text(tr("Later in the job")).clicked() {
                        move_req = Some((i, false));
                    }
                    base_ui::widgets::colour_swatch(ui, l.color32());
                    changed |= ui.checkbox(&mut l.enabled, "").on_hover_text(tr("Milled: taken into the toolpaths and the G-code")).changed();
                    if base_ui::widgets::toggle_icon(ui, "eye", &tr("Shown in the work area"), l.visible) {
                        l.visible = !l.visible;
                        changed = true;
                    }
                    let text = format!("{}  ·  {}", l.name, tr(l.op.label()));
                    if base_ui::widgets::layer_button(ui, i == active, &text, counts[i]).clicked() {
                        pick = Some(i);
                    }
                });
            }
        });
        if let Some((i, up)) = move_req {
            crate::layers::move_layer(&mut self.layers, i, up);
            changed = true;
        }
        ui.checkbox(&mut self.show_all_layers, trf("Show all {} layers", &[&self.layers.len()]));
        if let Some(i) = pick {
            self.ed.active_layer = i;
        }
        let units = self.device.units;
        let lib = &self.tools;
        let knives = &self.knives;
        let mut open_knives = false;
        let li = self.ed.active_layer.min(self.layers.len().saturating_sub(1));
        let mut assign = false;
        let mut open_library = false;
        let layer_names: Vec<String> = self.layers.iter().enumerate().map(|(i, l)| if l.name.is_empty() { format!("{}", i + 1) } else { l.name.clone() }).collect();
        let mut edit_tabs = self.tab_edit;
        // The boundary of the layer, as its size, while it is still there; and whether it is being picked.
        let bound_size = self.layers[li].boundary.and_then(|id| self.scene.shape(id)).filter(|s| s.layer == li).and_then(|s| s.bounds()).map(|b| format!("{} × {}", base_ui::units_ui::fmt_len(units, b.max.x - b.min.x, 1), base_ui::units_ui::fmt_len(units, b.max.y - b.min.y, 1)));
        let picking_boundary = self.boundary_pick == Some(li);
        let (mut pick_boundary, mut drop_boundary) = (false, false);
        {
            let presets_ui = &mut self.presets_ui;
            let l = &mut self.layers[li];
            ui.horizontal(|ui| {
                if ui.button(tr("Save preset…")).on_hover_text(tr("Keep the settings of this layer under this name")).clicked() {
                    presets_ui.show();
                }
                if ui.button(tr("Load preset")).on_hover_text(tr("Put these settings on the layer")).clicked() {
                    presets_ui.show();
                }
            });
            ui.add_space(4.0);
            egui::ScrollArea::vertical().id_salt("layer_edit").auto_shrink([false, false]).show(ui, |ui| {
                egui::Grid::new("layer_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    base_ui::widgets::var_label(ui, tr("Name"), "layer_name");
                    changed |= ui.text_edit_singleline(&mut l.name).changed();
                    ui.end_row();
                    ui.label(tr("Colour"));
                    changed |= ui.color_edit_button_srgb(&mut l.color).changed();
                    ui.end_row();
                    ui.label(tr("Operation"));
                    egui::ComboBox::from_id_salt("layer_op").selected_text(tr(l.op.label())).width(200.0).show_ui(ui, |ui| {
                        for op in Operation::ALL {
                            changed |= ui.selectable_value(&mut l.op, op, tr(op.label())).on_hover_text(tr(op.hint())).changed();
                        }
                    });
                    ui.end_row();
                    // A closed shape that bounds the carving, picked on the drawing.
                    if l.op.has_boundary(l.picture) {
                        let hint = tr("A closed shape round the carving (a circle, a rectangle): a 3D shape or a relief is cut only inside it, a V-carve carves between it and the shapes. It is drawn dashed and is not cut.");
                        ui.label(tr("Boundary")).on_hover_text(hint);
                        ui.horizontal(|ui| {
                            ui.label(bound_size.clone().unwrap_or_else(|| tr("None").to_string()));
                            if picking_boundary {
                                ui.label(RichText::new(tr("Click the shape on the drawing (Esc: cancel)")).color(theme::accent()));
                            } else if ui.button(tr("Pick on the drawing")).on_hover_text(hint).clicked() {
                                pick_boundary = true;
                            }
                            if bound_size.is_some() && ui.button(tr("Remove")).on_hover_text(tr("The shape stays on the layer as one of its shapes")).clicked() {
                                drop_boundary = true;
                            }
                        });
                        ui.end_row();
                    }
                    ui.label(tr("Bit"));
                    ui.horizontal(|ui| {
                        let current = l.tool.as_deref().and_then(|id| lib.get(id)).map(|t| t.name.clone()).unwrap_or_else(|| tr("No bit").to_string());
                        let mut chosen = None;
                        egui::ComboBox::from_id_salt("layer_tool").selected_text(current).width(200.0).show_ui(ui, |ui| {
                            // A new bit that is not filled in yet cannot be used.
                            for t in lib.all().filter(|t| t.check().is_ok()) {
                                if ui.selectable_label(l.tool.as_deref() == Some(t.id.as_str()), &t.name).clicked() {
                                    chosen = Some(t.clone());
                                }
                            }
                        });
                        if let Some(t) = chosen {
                            l.use_tool(&t);
                            changed = true;
                        }
                        if ui.button("…").on_hover_text(tr("Bit library")).clicked() {
                            open_library = true;
                        }
                    });
                    ui.end_row();
                    ui.label(tr("Depth"));
                    changed |= drag_len(ui, units, &mut l.depth, 0.1, Some((0.0, 1000.0))).changed();
                    ui.end_row();
                    // Where the layer starts below the top: it is cut after the layers that open that place.
                    if l.op.has_start() {
                        ui.label(tr("Start depth")).on_hover_text(tr("Where the layer starts below the top of the material: its passes go from there down to the depth. It is cut after the layers that open that place (0 = from the top)."));
                        let most = l.depth.max(0.0);
                        changed |= drag_len(ui, units, &mut l.start, 0.1, Some((0.0, most))).on_hover_text(tr("Where the layer starts below the top of the material: its passes go from there down to the depth. It is cut after the layers that open that place (0 = from the top).")).changed();
                        ui.end_row();
                    }
                    // The side of a layer is from projects made before two-sided jobs had sides A and B (File → Project setup…):
                    // it is shown only on such a layer, to put it back on the top.
                    if l.side == crate::layers::Side::Bottom {
                    ui.label(tr("Side"));
                    egui::ComboBox::from_id_salt("layer_side").selected_text(tr(l.side.label())).width(200.0).show_ui(ui, |ui| {
                        for s in crate::layers::Side::ALL {
                            changed |= ui.selectable_value(&mut l.side, s, tr(s.label())).changed();
                        }
                    })
                    .response
                    .on_hover_text(tr("The bottom side is cut after the material is turned over: draw it as seen from the top, through the material."));
                    ui.end_row();
                    }
                    ui.label(tr("Pass depth"));
                    changed |= drag_len(ui, units, &mut l.step_down, 0.05, Some((0.0, 1000.0))).changed();
                    if l.step_down <= 0.0 {
                        ui.label(RichText::new(tr("0 = full depth in one pass")).small().color(theme::text_dim()));
                    }
                    ui.end_row();
                });
                // The settings in sections, as in the other programs: what the bit does, how it goes in, the tabs, and the feeds.
                ui.separator();
                egui::CollapsingHeader::new(tr("Toolpath")).id_salt("layer_sec_path").default_open(true).show(ui, |ui| {
                egui::Grid::new("layer_grid_path").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    if matches!(l.op, Operation::Pocket | Operation::Picture | Operation::Face) && !(l.op == Operation::Picture && l.picture == PictureMethod::PhotoVCarve) {
                        ui.label(tr("Step over"));
                        changed |= ui.add(egui::DragValue::new(&mut l.step_over_pct).range(1.0..=100.0).unit(" %")).changed();
                        ui.end_row();
                    }
                    if l.op == Operation::Picture {
                        ui.label(tr("Picture method"));
                        egui::ComboBox::from_id_salt("layer_picture").selected_text(tr(l.picture.label())).width(200.0).show_ui(ui, |ui| {
                            for m in PictureMethod::ALL {
                                changed |= ui.selectable_value(&mut l.picture, m, tr(m.label())).on_hover_text(tr(m.hint())).changed();
                            }
                        });
                        ui.end_row();
                        if l.picture.dithers() {
                            ui.label(tr("Dithering"));
                            egui::ComboBox::from_id_salt("layer_dither").selected_text(tr(l.dither.label())).width(200.0).show_ui(ui, |ui| {
                                for d in base_core::raster::Dither::ALL {
                                    changed |= ui.selectable_value(&mut l.dither, d, tr(d.label())).on_hover_text(tr(d.hint())).changed();
                                }
                            });
                            ui.end_row();
                        }
                        ui.label(tr("Scan angle"));
                        changed |= ui.add(egui::DragValue::new(&mut l.scan_angle).range(-360.0..=360.0).unit(" °")).on_hover_text(tr("The angle of the rows of the engraving")).changed();
                        ui.end_row();
                    }
                    if l.op == Operation::Shape3d {
                        ui.label(tr("Form"));
                        egui::ComboBox::from_id_salt("layer_form").selected_text(tr(l.model.form.label())).width(200.0).show_ui(ui, |ui| {
                            for f in crate::shape3d::Form::ALL {
                                changed |= ui.selectable_value(&mut l.model.form, f, tr(f.label())).changed();
                            }
                        });
                        ui.end_row();
                        ui.label("");
                        ui.horizontal(|ui| {
                            changed |= ui.selectable_value(&mut l.model.raised, true, tr("Raised")).changed();
                            changed |= ui.selectable_value(&mut l.model.raised, false, tr("Sunk")).changed();
                        });
                        ui.end_row();
                        if l.model.form == crate::shape3d::Form::Slope {
                            ui.label(tr("Width of the slope"));
                            changed |= drag_len(ui, units, &mut l.model.slope, 0.1, Some((0.1, 1000.0))).changed();
                            ui.end_row();
                        }
                        ui.label(tr("Relief part"));
                        egui::ComboBox::from_id_salt("layer_relief_part3").selected_text(tr(l.relief_part.label())).width(200.0).show_ui(ui, |ui| {
                            for k in ReliefPart::ALL {
                                changed |= ui.selectable_value(&mut l.relief_part, k, tr(k.label())).changed();
                            }
                        });
                        ui.end_row();
                    }
                    if matches!(l.op, Operation::Fluting | Operation::Moulding | Operation::Texture) {
                        changed |= decor_rows(ui, units, l.op, &mut l.decor, &mut l.raster_angle);
                    }
                    if l.op == Operation::ThreadMill {
                        changed |= crate::thread::rows(ui, units, &mut l.thread);
                    }
                    if l.op == Operation::DragKnife {
                        changed |= base_ui::knives_ui::library_row(ui, "layer", knives, &mut l.knife, &mut open_knives);
                        ui.label(tr("Offset of the tip"));
                        changed |= drag_len(ui, units, &mut l.knife.offset, 0.01, Some((0.0, 3.0))).on_hover_text(tr("How far the tip of the blade is behind its axis: the maker of the blade gives it")).changed();
                        ui.end_row();
                        ui.label(tr("Turn round corners sharper than"));
                        changed |= ui.add(egui::DragValue::new(&mut l.knife.swivel_deg).range(1.0..=90.0).speed(0.5).unit("°")).changed();
                        ui.end_row();
                        ui.label(tr("Cut on past the start"));
                        changed |= drag_len(ui, units, &mut l.knife.overcut, 0.05, Some((0.0, 5.0))).on_hover_text(tr("A closed outline is cut on this far past its start, so it closes")).changed();
                        ui.end_row();
                    }
                    if l.op == Operation::VCarve {
                        ui.label(tr("Start depth"));
                        changed |= drag_len(ui, units, &mut l.vc_start, 0.05, Some((0.0, 1000.0))).on_hover_text(tr("Nothing is cut shallower than this")).changed();
                        ui.end_row();
                        ui.label(tr("Step over"));
                        changed |= ui.add(egui::DragValue::new(&mut l.step_over_pct).range(1.0..=100.0).unit(" %")).changed();
                        ui.end_row();
                        ui.label(tr("Inlay"));
                        egui::ComboBox::from_id_salt("layer_inlay").selected_text(tr(l.inlay.label())).width(200.0).show_ui(ui, |ui| {
                            for k in Inlay::ALL {
                                changed |= ui.selectable_value(&mut l.inlay, k, tr(k.label())).changed();
                            }
                        });
                        ui.end_row();
                        if l.inlay != Inlay::None {
                            ui.label(tr("Inlay gap"));
                            changed |= drag_len(ui, units, &mut l.inlay_gap, 0.01, Some((0.0, 100.0))).on_hover_text(tr("The play between the plug and the socket")).changed();
                            ui.end_row();
                        }
                    }
                    if l.op == Operation::Picture && l.picture == PictureMethod::PhotoVCarve {
                        ui.label(tr("Line spacing"));
                        changed |= drag_len(ui, units, &mut l.photo_spacing, 0.05, Some((0.1, 50.0))).on_hover_text(tr("The distance between the lines of the carving: closer is finer and takes longer. The deepest groove is as wide as this.")).changed();
                        ui.end_row();
                    }
                    if l.op == Operation::Picture && l.picture == PictureMethod::Sketch {
                        ui.label(tr("Style"));
                        egui::ComboBox::from_id_salt("layer_sketch_style").selected_text(tr(l.sketch_style.label())).width(200.0).show_ui(ui, |ui| {
                            for s in base_core::style_trace::Style::ALL {
                                changed |= ui.selectable_value(&mut l.sketch_style, s, tr(s.label())).changed();
                            }
                        });
                        ui.end_row();
                    }
                    if l.op == Operation::Picture && l.picture == PictureMethod::Relief {
                        ui.label(tr("Relief part"));
                        egui::ComboBox::from_id_salt("layer_relief_part").selected_text(tr(l.relief_part.label())).width(200.0).show_ui(ui, |ui| {
                            for k in ReliefPart::ALL {
                                changed |= ui.selectable_value(&mut l.relief_part, k, tr(k.label())).changed();
                            }
                        });
                        ui.end_row();
                        if l.relief_part == ReliefPart::Rough {
                            ui.label(tr("Stock to leave"));
                            changed |= drag_len(ui, units, &mut l.leave, 0.05, Some((0.0, 100.0))).changed();
                            ui.end_row();
                        }
                        if l.relief_part == ReliefPart::Finish {
                            ui.label(tr("Rest of layer"));
                            let shown = l.rest_of.and_then(|i| layer_names.get(i)).cloned().unwrap_or_else(|| tr("None").to_string());
                            egui::ComboBox::from_id_salt("layer_relief_rest").selected_text(shown).width(200.0).show_ui(ui, |ui| {
                                changed |= ui.selectable_value(&mut l.rest_of, None, tr("None")).changed();
                                for (i, n) in layer_names.iter().enumerate() {
                                    if i != li {
                                        changed |= ui.selectable_value(&mut l.rest_of, Some(i), n).changed();
                                    }
                                }
                            })
                            .response
                            .on_hover_text(tr("A finish with a smaller bit after the finish of that layer: it goes only where the bigger bit could not reach (narrow valleys, sharp corners), so the job takes much less time."));
                            ui.end_row();
                        }
                    }
                    if matches!(l.op, Operation::Pocket | Operation::Face) {
                        ui.label(tr("Pocket pattern"));
                        egui::ComboBox::from_id_salt("layer_pattern").selected_text(tr(l.pattern.label())).width(200.0).show_ui(ui, |ui| {
                            for pt in PocketPattern::ALL {
                                changed |= ui.selectable_value(&mut l.pattern, pt, tr(pt.label())).changed();
                            }
                        });
                        ui.end_row();
                        if l.pattern == PocketPattern::Raster {
                            ui.label(tr("Raster angle"));
                            changed |= ui.add(egui::DragValue::new(&mut l.raster_angle).range(-360.0..=360.0).unit(" °")).changed();
                            ui.end_row();
                        } else if l.op == Operation::Pocket {
                            ui.label("");
                            changed |= ui.checkbox(&mut l.stay_down, tr("Stay down between rings")).on_hover_text(tr("On every depth the rings follow each other and the bit moves to the next ring by a cut in the material, when the whole way lies inside the pocket; otherwise it rises as usual")).changed();
                            ui.end_row();
                        }
                    }
                    if l.op == Operation::Pocket {
                        ui.label(tr("Outline pass"));
                        egui::ComboBox::from_id_salt("layer_outline").selected_text(tr(l.outline.label())).width(200.0).show_ui(ui, |ui| {
                            for o in OutlinePass::ALL {
                                changed |= ui.selectable_value(&mut l.outline, o, tr(o.label())).changed();
                            }
                        });
                        ui.end_row();
                        ui.label(tr("Rest of layer"));
                        let shown = l.rest_of.and_then(|i| layer_names.get(i)).cloned().unwrap_or_else(|| tr("None").to_string());
                        egui::ComboBox::from_id_salt("layer_rest").selected_text(shown).width(200.0).show_ui(ui, |ui| {
                            changed |= ui.selectable_value(&mut l.rest_of, None, tr("None")).changed();
                            for (i, n) in layer_names.iter().enumerate() {
                                if i != li {
                                    changed |= ui.selectable_value(&mut l.rest_of, Some(i), n).changed();
                                }
                            }
                        });
                        ui.end_row();
                    }
                    if l.op == Operation::Face {
                        ui.label(tr("Overhang"));
                        changed |= drag_len(ui, units, &mut l.overhang, 0.1, Some((0.0, 1000.0))).changed();
                        ui.end_row();
                    }
                    if l.op == Operation::Chamfer {
                        ui.label(tr("Chamfer width"));
                        changed |= drag_len(ui, units, &mut l.chamfer, 0.1, Some((0.0, 1000.0))).changed();
                        ui.end_row();
                    }
                    if l.op == Operation::OnPath {
                        ui.label(tr("Trochoids"));
                        changed |= ui.checkbox(&mut l.trochoid.enabled, "").changed();
                        ui.end_row();
                        if l.trochoid.enabled {
                            ui.label(tr("Trochoid diameter"));
                            changed |= drag_len(ui, units, &mut l.trochoid.diameter, 0.1, Some((0.1, 1000.0))).changed();
                            ui.end_row();
                            ui.label(tr("Trochoid step"));
                            changed |= drag_len(ui, units, &mut l.trochoid.step, 0.05, Some((0.05, 1000.0))).changed();
                            ui.end_row();
                            ui.label("");
                            changed |= ui.checkbox(&mut l.trochoid.half, tr("Half circles")).changed();
                            ui.end_row();
                        }
                    }
                    let walls = matches!(l.op, Operation::ProfileOutside | Operation::ProfileInside | Operation::Pocket | Operation::Bore | Operation::DogboneSlot);
                    if walls {
                        ui.label(tr("Direction"));
                        egui::ComboBox::from_id_salt("layer_dir").selected_text(tr(l.direction.label())).width(200.0).show_ui(ui, |ui| {
                            for dir in CutDir::ALL {
                                changed |= ui.selectable_value(&mut l.direction, dir, tr(dir.label())).changed();
                            }
                        });
                        ui.end_row();
                        ui.label(tr("Stock to leave"));
                        ui.horizontal(|ui| {
                            changed |= drag_len(ui, units, &mut l.leave, 0.05, Some((0.0, 100.0))).changed();
                            changed |= ui.checkbox(&mut l.finish, tr("Finishing pass")).changed();
                        });
                        ui.end_row();
                    }
                });
                });
                if !matches!(l.op, Operation::Drill | Operation::ThreadMill) {
                ui.separator();
                egui::CollapsingHeader::new(tr("Entry and lead")).id_salt("layer_sec_entry").default_open(true).show(ui, |ui| {
                egui::Grid::new("layer_grid_entry").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    {
                        ui.label(tr("Entry"));
                        egui::ComboBox::from_id_salt("layer_entry").selected_text(tr(l.entry.label())).width(200.0).show_ui(ui, |ui| {
                            for e in Entry::ALL {
                                changed |= ui.selectable_value(&mut l.entry, e, tr(e.label())).changed();
                            }
                        });
                        ui.end_row();
                        if l.entry != Entry::Plunge {
                            ui.label(tr("Ramp angle"));
                            changed |= ui.add(egui::DragValue::new(&mut l.ramp_angle).range(0.1..=89.0).speed(0.1).unit(" °")).changed();
                            ui.end_row();
                            ui.label(tr("Ramp feed"));
                            changed |= ui.add(egui::DragValue::new(&mut l.ramp_feed).range(0.0..=100000.0).unit(" mm/min")).on_hover_text(tr("0 = the plunge feed")).changed();
                            ui.end_row();
                        }
                    }
                    if matches!(l.op, Operation::ProfileOutside | Operation::ProfileInside) {
                        changed |= base_ui::lead_ui::rows(ui, units, &mut l.lead);
                    }
                });
                });
                }
                if matches!(l.op, Operation::ProfileOutside | Operation::ProfileInside | Operation::OnPath) {
                ui.separator();
                egui::CollapsingHeader::new(tr("Tabs / bridges")).id_salt("layer_sec_tabs").default_open(true).show(ui, |ui| {
                egui::Grid::new("layer_grid_tabs").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    {
                        ui.label(tr("Tabs"));
                        changed |= ui.checkbox(&mut l.tabs.enabled, "").changed();
                        ui.end_row();
                        if l.tabs.enabled {
                            ui.label(tr("Tab type"));
                            egui::ComboBox::from_id_salt("layer_tab_kind").selected_text(tr(l.tabs.kind.label())).width(200.0).show_ui(ui, |ui| {
                                for k in TabKind::ALL {
                                    changed |= ui.selectable_value(&mut l.tabs.kind, k, tr(k.label())).changed();
                                }
                            });
                            ui.end_row();
                            ui.label(tr("Tab width"));
                            changed |= drag_len(ui, units, &mut l.tabs.length, 0.1, Some((0.1, 1000.0))).changed();
                            ui.end_row();
                            if l.tabs.kind != TabKind::Full {
                                ui.label(tr("Tab height"));
                                changed |= drag_len(ui, units, &mut l.tabs.height, 0.1, Some((0.0, 1000.0))).changed();
                                ui.end_row();
                            }
                            if l.tabs.kind == TabKind::Ramp {
                                ui.label(tr("Tab slope"));
                                changed |= ui.add(egui::DragValue::new(&mut l.tabs.slope).range(5.0..=89.0).unit(" °")).changed();
                                ui.end_row();
                            }
                            ui.label(tr("Tab spacing"));
                            changed |= drag_len(ui, units, &mut l.tabs.spacing, 1.0, Some((1.0, 100000.0))).changed();
                            ui.end_row();
                            ui.label(tr("Fewest and most tabs"));
                            ui.horizontal(|ui| {
                                changed |= ui.add(egui::DragValue::new(&mut l.tabs.min).range(0..=100)).changed();
                                changed |= ui.add(egui::DragValue::new(&mut l.tabs.max).range(0..=100)).changed();
                                l.tabs.max = l.tabs.max.max(l.tabs.min);
                            });
                            ui.end_row();
                            ui.label("");
                            changed |= ui.checkbox(&mut l.tabs.skip_inner, tr("No tabs on holes")).changed();
                            ui.end_row();
                            ui.label("");
                            ui.horizontal(|ui| {
                                ui.toggle_value(&mut edit_tabs, tr("Place tabs by hand")).on_hover_text(tr("Click on the outline to add a tab, drag a tab to move it, click a tab to take it away. A ring that has tabs placed by hand gets only those."));
                                if !l.tabs.manual.is_empty() && ui.button(tr("Clear hand-placed tabs")).clicked() {
                                    l.tabs.manual.clear();
                                    changed = true;
                                }
                            });
                            ui.end_row();
                        }
                    }
                });
                });
                }
                ui.separator();
                // Vc and the feed per tooth come from the bit of the layer.
                let (diameter, flutes) = l.tool.as_deref().and_then(|id| self.tools.get(id)).map_or((0.0, 0), |t| (t.dims.diameter, t.cutting.flutes));
                // The spindle speed and the cutting speed stay under the header also when it is folded; then the feeds follow them.
                let id = ui.make_persistent_id("layer_sec_feeds");
                let mut feeds = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
                let head = ui.horizontal(|ui| {
                    feeds.show_toggle_button(ui, egui::collapsing_header::paint_default_icon);
                    if ui.add(egui::Label::new(tr("Feeds and speeds")).sense(egui::Sense::click())).clicked() {
                        feeds.toggle(ui);
                    }
                });
                let folded = !feeds.is_open();
                ui.indent(id.with("speeds"), |ui| {
                    egui::Grid::new("layer_grid_speeds").num_columns(2).spacing([10.0, 6.0]).min_col_width(FEEDS_LABEL_W).show(ui, |ui| {
                        changed |= crate::cutting_calc::speed_rows(ui, diameter, folded, &mut l.rpm, &mut l.feed, &mut l.plunge);
                    });
                });
                feeds.show_body_indented(&head.response, ui, |ui| {
                egui::Grid::new("layer_grid_feeds").num_columns(2).spacing([10.0, 6.0]).min_col_width(FEEDS_LABEL_W).show(ui, |ui| {
                    ui.label(tr("Feed"));
                    changed |= ui.add(egui::DragValue::new(&mut l.feed).range(1.0..=100000.0).unit(" mm/min")).changed();
                    ui.end_row();
                    if l.op.has_short() {
                        changed |= base_ui::short_lines_ui::rows(ui, units, l.feed, &mut l.short);
                    }
                    ui.label(tr("Plunge feed"));
                    changed |= ui.add(egui::DragValue::new(&mut l.plunge).range(1.0..=100000.0).unit(" mm/min")).changed();
                    ui.end_row();
                    changed |= crate::cutting_calc::tooth_rows(ui, true, diameter, flutes, &mut l.rpm, &mut l.feed, &mut l.plunge);
                    ui.label(tr("Coolant"));
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("layer_coolant").selected_text(tr(l.coolant.label())).width(100.0).show_ui(ui, |ui| {
                            for k in Coolant::ALL {
                                changed |= ui.selectable_value(&mut l.coolant, k, tr(k.label())).changed();
                            }
                        });
                        changed |= ui.checkbox(&mut l.dust, tr("Dust collector")).on_hover_text(tr("Switches the dust collector on with the device's own lines (Device settings, G-code)")).changed();
                    });
                    ui.end_row();
                });
                });
                ui.separator();
                ui.add_space(4.0);
                ui.label(RichText::new(tr(l.op.hint())).color(theme::text_dim()));
                ui.add_space(6.0);
                if ui.button(trf("Put the selected shapes on this layer", &[])).clicked() {
                    assign = true;
                }
                let passes = l.passes().len();
                ui.label(RichText::new(trf("{} passes to {} mm", &[&passes, &l.depth])).color(theme::text_dim()));
            });
        }
        self.tab_edit = edit_tabs;
        if pick_boundary {
            self.boundary_pick = Some(li);
            self.status = tr("Click the shape on the drawing (Esc: cancel)").to_string();
        }
        if drop_boundary {
            self.layers[li].boundary = None;
            changed = true;
        }
        if open_library {
            self.tools_win.open = true;
        }
        if open_knives {
            self.knives_win.open = true;
        }
        if assign {
            self.assign_selection_to_layer(li);
        }
        if changed {
            self.touch();
        }
    }

    pub(crate) fn material_panel(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        ui.label(RichText::new(tr("Material of the workpiece")).strong());
        ui.add_space(4.0);
        let units = self.device.units;
        for kind in MaterialKind::ALL {
            let on = self.stock.kind == kind;
            ui.horizontal(|ui| {
                let c = if on { self.stock.color } else { kind.color() };
                let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 4.0, Color32::from_rgb(c[0], c[1], c[2]));
                ui.painter().rect_stroke(rect, 4.0, egui::Stroke::new(1.0, theme::border()), egui::StrokeKind::Inside);
                if ui.add_sized([ui.available_width(), 24.0], egui::Button::selectable(on, tr(kind.label()))).clicked() && !on {
                    self.stock.set_kind(kind);
                    changed = true;
                }
            });
        }
        ui.add_space(8.0);
        egui::Grid::new("material_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Colour"));
            ui.add_enabled_ui(self.stock.kind.colour_is_free(), |ui| {
                changed |= ui.color_edit_button_srgb(&mut self.stock.color).changed();
            });
            ui.end_row();
            ui.label(tr("Thickness"));
            changed |= drag_len(ui, units, &mut self.stock.thickness, 0.5, Some((0.1, MAX_THICKNESS))).changed();
            ui.end_row();
        });
        ui.add_space(8.0);
        ui.label(RichText::new(tr("First pass")).strong());
        changed |= ui.checkbox(&mut self.stock.first_pass, tr("Start with a shallow pass along the edges")).on_hover_text(tr("Every layer first goes once along the edges it will cut, only this deep, which breaks the top of the material cleanly. Pockets get it along their edge only; drilling has none. It works with every bit.")).changed();
        ui.add_enabled_ui(self.stock.first_pass, |ui| {
            ui.horizontal(|ui| {
                ui.label(tr("Depth of the first pass"));
                changed |= drag_len(ui, units, &mut self.stock.first_pass_depth, 0.05, Some((0.01, MAX_THICKNESS))).changed();
            });
        });
        ui.add_space(8.0);
        ui.label(RichText::new(tr("Two sides")).strong());
        ui.horizontal(|ui| {
            ui.label(tr("Turned over"));
            egui::ComboBox::from_id_salt("stock_flip").selected_text(tr(self.stock.flip.label())).show_ui(ui, |ui| {
                for f in crate::materials::FlipAxis::ALL {
                    changed |= ui.selectable_value(&mut self.stock.flip, f, tr(f.label())).changed();
                }
            });
        });
        if ui.button(tr("Add alignment holes")).on_hover_text(tr("Two holes on the line the material is turned over round, drilled through it into the table: put pins in them and the material lies in the same place after it is turned over.")).clicked() {
            self.add_alignment_holes();
        }
        ui.add_space(4.0);
        ui.label(RichText::new(tr("Only the colour of a plastic can be changed. The material and its thickness are shown in the 3D view and saved in the project.")).color(theme::text_dim()));
        if changed {
            // The way it is turned over is one: the one of the two sides follows the material.
            if let Some(t) = self.two.as_mut().filter(|t| !t.is_solid()) {
                t.solid = base_core::faces::Solid::sheet(1.0, 1.0, 1.0, self.stock.flip);
            }
            // A post or a block: the size of the shown face is the size of the object there.
            self.solid_from_stock();
            self.touch();
        }
    }
}

/// A layer's one-line summary, for lists.
#[allow(dead_code)]
pub fn summary(l: &MillLayer) -> String {
    format!("{} · {} · {} mm", l.name, tr(l.op.label()), l.depth)
}

impl App {
    /// The window of the layer presets: the list, search, rename, delete, export and import; a click puts the preset on the active layer.
    pub(crate) fn layer_presets_window(&mut self, ctx: &egui::Context) {
        use base_ui::layer_presets_ui::{window, Library, Pick};
        if !self.presets_ui.open {
            return;
        }
        let lib = self.presets.get_or_insert_with(|| Library::load(crate::layer_presets::FILE, &crate::layer_presets::valid));
        let li = self.ed.active_layer.min(self.layers.len().saturating_sub(1));
        let current = crate::layer_presets::of(&self.layers[li]);
        if let Some(Pick::Apply(i)) = window(ctx, &mut self.presets_ui, lib, &|| current.clone(), &crate::layer_presets::valid) {
            if let Some(p) = lib.items.get(i).map(|p| p.layer.clone()) {
                let tools = &self.tools;
                let had_the_bit = crate::layer_presets::apply(&p, &mut self.layers[li], &|id| tools.get(id).is_some());
                if !had_the_bit {
                    self.status = tr("The bit of the preset is not in the library: the layer has no bit").to_string();
                }
                self.touch();
            }
        }
    }
}

impl App {
    /// Two drilled holes on the line the material is turned over round, 10 mm in from its ends, on the last layer (64; made a Drill
    /// layer of the top side, through the material and 2 mm into the table).
    pub(crate) fn add_alignment_holes(&mut self) {
        use base_core::scene::Kind;
        let (w, h) = if self.stock.width > 0.0 && self.stock.height > 0.0 { (self.stock.width, self.stock.height) } else { (self.device.area.x, self.device.area.y) };
        // The last layer (64), out of the way of the layers of the job.
        let Some(li) = self.layers.len().checked_sub(1) else { return };
        let places = match self.stock.flip {
            crate::materials::FlipAxis::SideToSide => [(w / 2.0, 10.0), (w / 2.0, h - 10.0)],
            crate::materials::FlipAxis::EndToEnd => [(10.0, h / 2.0), (w - 10.0, h / 2.0)],
        };
        base_ui::editor::EditorHost::checkpoint(self);
        let d = 3.0;
        for (x, y) in places {
            self.scene.add(li, Kind::Ellipse { w: d, h: d }, base_core::geom::Xf::translate(x - d / 2.0, y - d / 2.0));
        }
        let drill = self.tools.get("std-drill-3").cloned();
        let l = &mut self.layers[li];
        l.name = tr("Alignment holes").to_string();
        l.op = Operation::Drill;
        l.side = crate::layers::Side::Top;
        l.enabled = true;
        l.visible = true;
        if let Some(t) = drill {
            l.use_tool(&t);
        }
        l.depth = self.stock.thickness + 2.0;
        self.touch();
        self.status = base_ui::i18n::trf("Two alignment holes on layer {}", &[&(li + 1)]);
    }
}

/// The rows of the settings of fluting, moulding and texture. True when something changed.
fn decor_rows(ui: &mut egui::Ui, units: base_core::units::Units, op: Operation, d: &mut crate::special::Decor, angle: &mut f64) -> bool {
    use crate::special::{FluteRamp, Profile};
    let mut changed = false;
    match op {
        Operation::Fluting => {
            ui.label(tr("Ramps"));
            egui::ComboBox::from_id_salt("flute_ramp").selected_text(tr(d.ramp.label())).width(200.0).show_ui(ui, |ui| {
                for r in FluteRamp::ALL {
                    changed |= ui.selectable_value(&mut d.ramp, r, tr(r.label())).changed();
                }
            });
            ui.end_row();
            ui.label(tr("Ramp length"));
            changed |= ui.add(egui::DragValue::new(&mut d.ramp_pct).range(1.0..=50.0).unit(" %")).on_hover_text(tr("Of the length of the line")).changed();
            ui.end_row();
        }
        Operation::Moulding => {
            ui.label(tr("Profile"));
            egui::ComboBox::from_id_salt("moulding_profile").selected_text(tr(d.profile.label())).width(200.0).show_ui(ui, |ui| {
                for p in Profile::ALL {
                    changed |= ui.selectable_value(&mut d.profile, p, tr(p.label())).changed();
                }
            });
            ui.end_row();
            ui.label(tr("Width"));
            changed |= drag_len(ui, units, &mut d.width, 0.1, Some((0.1, 1000.0))).changed();
            ui.end_row();
        }
        _ => {
            ui.label(tr("Stroke length"));
            changed |= drag_len(ui, units, &mut d.stroke, 0.1, Some((0.5, 1000.0))).changed();
            ui.end_row();
            ui.label(tr("Gap between strokes"));
            changed |= drag_len(ui, units, &mut d.gap, 0.1, Some((0.0, 1000.0))).changed();
            ui.end_row();
            ui.label(tr("Variation"));
            changed |= ui.add(egui::Slider::new(&mut d.vary, 0.0..=1.0)).on_hover_text(tr("How much the length and the depth of the strokes vary")).changed();
            ui.end_row();
            ui.label(tr("Pattern number"));
            changed |= ui.add(egui::DragValue::new(&mut d.seed)).on_hover_text(tr("Another number gives other strokes; the same number, the same strokes")).changed();
            ui.end_row();
            ui.label(tr("Angle of the rows"));
            changed |= ui.add(egui::DragValue::new(angle).range(-360.0..=360.0).unit(" °")).changed();
            ui.end_row();
        }
    }
    changed
}
