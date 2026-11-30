//! The boundary of a carving (`MillLayer::boundary`): a closed shape picked on the drawing that bounds a 3D shape, a relief or a V-carve.
//! It goes onto the layer it bounds, is drawn dashed and is never cut itself.
use crate::App;
use base_core::geom::{Pt, Polyline};
use base_core::scene::{Kind, Scene, Shape};
use base_ui::editor::EditorHost;
use base_ui::i18n::{tr, trf};
use eframe::egui::{self, Pos2};

/// How near (in points of the screen) the pointer has to be to a line to pick its shape.
const GRAB: f64 = 8.0;

fn seg_dist(a: Pt, b: Pt, p: Pt) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 1e-18 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    p.dist(Pt::new(a.x + t * dx, a.y + t * dy))
}

/// The closed outlines of a shape that can be a boundary (not a picture).
fn rings(s: &Shape) -> Vec<Polyline> {
    if matches!(s.kind, Kind::Image(_)) {
        return vec![];
    }
    s.polys().into_iter().filter(|p| p.closed && p.pts.len() >= 3).collect()
}

/// The shape that can bound a carving at `p` (millimetres of the drawing): the one whose line is nearest within `tol`, otherwise the
/// smallest one round the point. Only the shapes `shown` lets through.
pub(crate) fn shape_at(scene: &Scene, p: Pt, tol: f64, shown: impl Fn(&Shape) -> bool) -> Option<u64> {
    let mut near: Option<(f64, u64)> = None;
    let mut round: Option<(f64, u64)> = None;
    for s in scene.shapes.iter().filter(|s| shown(s)) {
        let rings = rings(s);
        if rings.is_empty() {
            continue;
        }
        let d = rings.iter().flat_map(|r| (0..r.pts.len()).map(move |i| seg_dist(r.pts[i], r.pts[(i + 1) % r.pts.len()], p))).fold(f64::INFINITY, f64::min);
        if d <= tol && near.is_none_or(|(n, _)| d < n) {
            near = Some((d, s.id));
        }
        if rings.iter().filter(|r| r.contains(p)).count() % 2 == 1 {
            let area: f64 = rings.iter().map(|r| r.area().abs()).fold(0.0, f64::max);
            if round.is_none_or(|(a, _)| area < a) {
                round = Some((area, s.id));
            }
        }
    }
    near.or(round).map(|(_, id)| id)
}

impl App {
    /// Make the shape `id` the boundary of the layer `li`: it goes onto that layer (no other layer cuts it) and the boundary it had
    /// before stays on the layer as a shape of its own. Undone with the drawing.
    pub(crate) fn set_boundary(&mut self, li: usize, id: u64) {
        if li >= self.layers.len() || self.scene.shape(id).is_none() {
            return;
        }
        self.checkpoint();
        if let Some(s) = self.scene.shapes.iter_mut().find(|s| s.id == id) {
            s.layer = li;
        }
        // A shape bounds one layer only.
        for (i, l) in self.layers.iter_mut().enumerate() {
            if i != li && l.boundary == Some(id) {
                l.boundary = None;
            }
        }
        self.layers[li].boundary = Some(id);
        self.touch_rev();
    }

    /// While a boundary is being picked, a click on a shape makes it the boundary of the layer; Escape gives up.
    pub(crate) fn boundary_pointer(&mut self, resp: &egui::Response, origin: Pos2, hover: Option<Pos2>) -> bool {
        let Some(li) = self.boundary_pick else { return false };
        if resp.ctx.input(|i| i.key_pressed(egui::Key::Escape)) || li >= self.layers.len() {
            self.boundary_pick = None;
            return true;
        }
        resp.ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        if resp.clicked() {
            if let Some(p) = hover.map(|h| self.s2w(origin, h)) {
                let tol = GRAB / self.ed.view.zoom.max(0.01) as f64;
                let layers = &self.layers;
                match shape_at(&self.scene, p, tol, |s| layers.get(s.layer).is_some_and(|l| l.visible)) {
                    Some(id) => {
                        self.set_boundary(li, id);
                        self.boundary_pick = None;
                        self.status = trf("{}: the boundary is set; it is drawn dashed and is not cut", &[&self.layers[li].name]);
                    }
                    None => self.status = tr("Click a closed shape (a circle, a rectangle, an outline) to bound the carving").to_string(),
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layers::Operation;

    fn circle_and_heart() -> App {
        let mut a = crate::tests::app();
        let mut s = Scene::default();
        let heart = s.add(0, Kind::Rect { w: 20.0, h: 20.0 }, base_core::geom::Xf::translate(40.0, 40.0));
        let ring = s.add(1, Kind::Ellipse { w: 80.0, h: 80.0 }, base_core::geom::Xf::translate(10.0, 10.0));
        a.scene = s;
        a.layers[0].op = Operation::Shape3d;
        a.layers[1].op = Operation::OnPath;
        assert_eq!((heart, ring), (a.scene.shapes[0].id, a.scene.shapes[1].id));
        a
    }

    #[test]
    fn a_shape_is_picked_by_its_line_or_as_the_smallest_one_round_the_point() {
        let a = circle_and_heart();
        let (heart, ring) = (a.scene.shapes[0].id, a.scene.shapes[1].id);
        let all = |_: &Shape| true;
        assert_eq!(shape_at(&a.scene, Pt::new(50.0, 11.0), 2.0, all), Some(ring), "near the line of the circle");
        assert_eq!(shape_at(&a.scene, Pt::new(50.0, 50.0), 2.0, all), Some(heart), "inside both: the smaller one");
        assert_eq!(shape_at(&a.scene, Pt::new(20.0, 50.0), 2.0, all), Some(ring));
        assert_eq!(shape_at(&a.scene, Pt::new(200.0, 200.0), 2.0, all), None);
        assert_eq!(shape_at(&a.scene, Pt::new(20.0, 50.0), 2.0, |s| s.id != ring), None, "a hidden shape is not picked");
    }

    #[test]
    fn the_boundary_goes_onto_its_layer_is_dashed_and_not_counted_and_one_layer_has_it() {
        let mut a = circle_and_heart();
        let ring = a.scene.shapes[1].id;
        a.set_boundary(0, ring);
        assert_eq!((a.scene.shapes[1].layer, a.layers[0].boundary), (0, Some(ring)));
        assert!(a.shape_dashed(&a.scene.shapes[1]) && !a.shape_dashed(&a.scene.shapes[0]));
        assert_eq!(&a.shapes_per_layer()[..2], &[1, 0], "the boundary is not a shape of the layer");
        // Another operation takes no boundary: the shape is one of the layer again (and cut).
        a.layers[0].op = Operation::Pocket;
        assert!(!a.shape_dashed(&a.scene.shapes[1]));
        assert_eq!(a.shapes_per_layer()[0], 2);
        a.layers[0].op = Operation::VCarve;
        assert!(a.shape_dashed(&a.scene.shapes[1]));
        // Made the boundary of another layer: the first one has none.
        a.layers[2].op = Operation::Shape3d;
        a.set_boundary(2, ring);
        assert_eq!((a.layers[0].boundary, a.layers[2].boundary, a.scene.shapes[1].layer), (None, Some(ring), 2));
        // Undone with the drawing: the shape is back on its layer and bounds nothing.
        a.undo();
        assert_eq!(a.scene.shapes[1].layer, 0);
        assert!(!crate::layers::is_boundary(&a.layers, &a.scene.shapes[1]));
    }
}
