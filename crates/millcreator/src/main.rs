//! MillCreator: design and prepare CNC milling jobs. It looks like LightCreator (the window frame, the menus, the
//! control and status bars, the tool palette, the Properties tab, the colour schemes and the languages come from
//! baseCreator). It adds devices (with cameras), milling layers, a library of bits, a simple material, toolpaths with a
//! 3D view and G-code.
mod add_device_ui;
mod autosave_glue;
mod camera_glue;
mod boundary;
mod clear;
mod backup_ui;
mod cutting_calc;
mod wcs_pick;
mod device;
mod device_ui;
mod duet_glue;
mod layers;
mod control_devices_glue;
mod layer_presets;
mod layers_ui;
mod machine_ui;
mod materials;
mod model3d;
mod passes;
mod gcode_view_glue;
mod panes_glue;
mod handtabs;
#[cfg(test)]
mod grbl_sim_tests;
#[cfg(test)]
mod perf_tests;
mod guide;
mod menu;
mod plugins_glue;
mod preview_ui;
mod relief;
mod section;
mod setup_ui;
mod sides;
mod drawing_ui;
mod toolpath;
mod ugs_import;
mod web_glue;
mod update_glue;
mod view3d;
mod workspaces;
mod texts;
mod shape3d;
mod special;
mod thread;
mod warn;
mod tools;
mod tools_ui;
#[cfg(test)]
mod screenshots;
#[cfg(target_os = "macos")]
mod native_menu;

use base_ui::editor::EditorBackground;
use base_core::geom::Xf;
use base_core::project::{self, Project};
use base_core::scene::{Kind, Scene};
use base_core::units::Units;
use base_ui::clipart_ui::{self, ClipGallery, ClipHost, ClipState};
use base_ui::control_ui::{self, ControlCtx, ControlUi};
use base_ui::dialogs::AboutInfo;
use base_ui::job_ui::StartFrom;
use base_ui::tls_ui::TlsUi;
use base_ui::tools_ui::{CalUi, DiagUi};
use base_ui::editor::{EditorCommands, EditorHost, EditorImages, EditorShapeOps, EditorState};
#[cfg(test)]
use base_ui::editor::Tool;
#[cfg(test)]
use base_ui::editor::EditorCanvas;
use base_ui::i18n::{self, tr, Lang};
use base_ui::menu::{MenuHost, Menus};
use base_ui::theme::{self, Scheme};
use base_ui::widgets::icon_button_ink;
use device::Device;
use device_ui::{CamState, DeviceEdit};
use layers::MillLayer;
use machine_ui::MachineLink;
use materials::Stock;
use toolpath::Program;
use tools::Library;
use tools_ui::ToolsWindow;
use view3d::View3d;
use base_ui::window::{NEW_BLUE, OPEN_ORANGE, SAVE_GREEN};
use eframe::egui::{self, Color32, RichText};
use menu::{menus, Act, MAX_RECENT};
use std::path::PathBuf;

const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
/// How many steps of undo are kept.
const UNDO_STEPS: usize = 100;
const ICON_256: &[u8] = include_bytes!("../../../assets/icons/icon-256.png");
const ICON_512: &[u8] = include_bytes!("../../../assets/icons/icon-512.png");

// Easter egg: around a holiday the program wears a festive icon (see `base_ui::seasonal`).
const FESTIVE: base_ui::seasonal::Variants = base_ui::seasonal::Variants {
    christmas: (include_bytes!("../../../assets/icons/seasonal/christmas-256.png"), include_bytes!("../../../assets/icons/seasonal/christmas-512.png")),
    new_years_eve: (include_bytes!("../../../assets/icons/seasonal/newyear-256.png"), include_bytes!("../../../assets/icons/seasonal/newyear-512.png")),
    halloween: (include_bytes!("../../../assets/icons/seasonal/halloween-256.png"), include_bytes!("../../../assets/icons/seasonal/halloween-512.png")),
    easter: (include_bytes!("../../../assets/icons/seasonal/easter-256.png"), include_bytes!("../../../assets/icons/seasonal/easter-512.png")),
    chinese_new_year: (include_bytes!("../../../assets/icons/seasonal/chinesenewyear-256.png"), include_bytes!("../../../assets/icons/seasonal/chinesenewyear-512.png")),
};

/// The 256 px and 512 px logo of the day; the tests (and so the screenshots) always get the normal one.
fn app_icon() -> base_ui::seasonal::Icon {
    let normal = (ICON_256, ICON_512);
    if cfg!(test) { normal } else { base_ui::seasonal::icon_today(&FESTIVE, normal) }
}

/// Read an SVG, PDF or Illustrator file (by its content) into a new scene: every outline one shape on layer 0, with the pictures of an SVG.
fn read_scene(data: &[u8]) -> Result<Scene, String> {
    base_core::svg::read_scene(data)
}

/// The shapes of a DXF drawing as a scene: every layer of the DXF goes to a layer of the project that has no shapes yet (in the order
/// of the DXF); when there are more layers than free ones, the rest goes to the last layer. The second value says where they went.
fn dxf_scene(outlines: Vec<base_core::svg::Outline>, used: &std::collections::HashSet<usize>) -> (Scene, Option<String>) {
    let mut free: Vec<usize> = (0..layers::LAYER_COUNT).filter(|i| !used.contains(i)).collect();
    if free.is_empty() {
        free.push(layers::LAYER_COUNT - 1);
    }
    let names = base_core::svg::layer_names(&outlines);
    let mut scene = Scene::default();
    for o in outlines {
        let at = o.layer.as_ref().and_then(|l| names.iter().position(|n| n == l)).unwrap_or(0);
        let layer = free[at.min(free.len() - 1)];
        scene.add(layer, Kind::Bezier(o.contours), Xf::IDENTITY);
    }
    let note = (names.len() > 1).then(|| {
        let spread = names.iter().enumerate().map(|(i, n)| format!("{n} → {}", free[i.min(free.len() - 1)] + 1)).collect::<Vec<_>>().join(", ");
        format!("layers: {spread}")
    });
    (scene, note)
}

/// Undo and redo of whole scenes.
#[derive(Default)]
struct History {
    undo: Vec<Scene>,
    redo: Vec<Scene>,
}

impl History {
    /// Remember `before`, the state before a change.
    fn push(&mut self, before: Scene) {
        self.undo.push(before);
        if self.undo.len() > UNDO_STEPS {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    /// The state to go back to, given the current one (which becomes the redo state).
    fn back(&mut self, now: &Scene) -> Option<Scene> {
        let s = self.undo.pop()?;
        self.redo.push(now.clone());
        Some(s)
    }
    fn forward(&mut self, now: &Scene) -> Option<Scene> {
        let s = self.redo.pop()?;
        self.undo.push(now.clone());
        Some(s)
    }
}

/// The icon of each action in the menus.
pub fn act_icon(a: Act) -> Option<&'static str> {
    match a {
        Act::Std(s) => Some(s.icon()),
        Act::New => Some("file-plus"),
        Act::Open => Some("folder-open"),
        Act::Save | Act::SaveAs => Some("save"),
        Act::ProjectInfo => Some("info"),
        Act::ProjectSetup => Some("sliders-horizontal"),
        Act::ImportSvg | Act::ImportAi | Act::ImportLightburn | Act::ImportDxf | Act::ImportUgsd | Act::ImportModel | Act::ImportPlugin => Some("file-input"),
        Act::ViewGcode => Some("eye"),
        Act::Plugins => Some("package-open"),
        Act::GenerateShape => Some("shapes"),
        Act::OnlineClipart => Some("globe"),
        Act::ToolLibrary => Some("package"),
        Act::KnifeLibrary => Some("scissors"),
        Act::DeviceSettings => Some("settings"),
        Act::Firmware => Some("settings"),
        Act::ToolSensor => Some("target"),
        Act::Calibration => Some("sliders-horizontal"),
        Act::Diagnostics => Some("zap"),
        Act::ControlDevices | Act::ControlDeviceOfMachine => Some("settings"),
        Act::StartFrom => Some("play"),
        Act::CheckProgram => Some("check"),
        Act::Preview3d => Some("eye"),
        Act::TechnicalDrawing | Act::ToggleDrawing => Some("ruler"),
        Act::TogglePreview => Some("eye"),
        Act::ExportGcode => Some("file-code"),
        Act::ExportRelief | Act::ExportSvg | Act::ExportCam | Act::ExportDrawing(_) => Some("file-output"),
        Act::OpenRecent(_) | Act::ClearRecent => None,
        Act::Quit => Some("x"),
        Act::ViewOptions => Some("sliders-horizontal"),
        Act::ProgramOptions => Some("settings"),
        Act::CheckUpdates => Some("download"),
        Act::DownloadBackup => Some("package"),
        Act::RestoreBackup => Some("package-open"),
        Act::OpenGithub => Some("github"),
        Act::About => Some("info"),
        Act::Print => Some("printer"),
        Act::QuickGuide => Some("book-open"),
        Act::ExportDiagnostics => Some("file-output"),
        Act::SwitchDevice => Some("refresh-cw"),
        Act::ShareSer2net => Some("wifi"),
        Act::Frame => Some("square-dashed"),
        Act::StartJob => Some("play"),
        Act::ToggleOverlay => Some("layers"),
        Act::ToggleZones => Some("eye"),
        Act::ZoneSettings => Some("ban"),
        Act::PreviewGcode => Some("file-code"),
        Act::LayerPresets => Some("layers"),
        Act::TabsByHand => Some("square-dashed"),
        Act::AlignmentHoles => Some("target"),
        Act::PickZero => Some("target"),
        Act::FindCentre => Some("target"),
        Act::SavedPositions => Some("save"),
        Act::SetOp(_) => None,
        Act::SetLang(_) | Act::SetScheme(_) => None,
    }
}

/// The tabs of the side panel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SideTab {
    Properties,
    Layers,
    Material,
    Device,
    Control,
    Console,
    Clipart,
    Description,
    /// The recording of every camera, the photos aside and the long lines.
    Recording,
    Camera,
    /// The no-go zones of the device, while it has any.
    Zones,
    /// The styles of a picture, while one is selected.
    PictureStyles,
    /// The tree of the groups, while a grouped shape is selected.
    Groups,
    /// The tab of a plugin with settings (which one: `App::plugin_tab`).
    Plugin,
}

impl SideTab {
    /// The tabs that are always there, in their first order (the camera comes last and only when the device has one).
    const IDS: [&'static str; 9] = ["properties", "layers", "material", "device", "control", "console", "clipart", "description", "recording"];

    fn id(self) -> &'static str {
        match self {
            SideTab::Properties => "properties",
            SideTab::Layers => "layers",
            SideTab::Material => "material",
            SideTab::Device => "device",
            SideTab::Control => "control",
            SideTab::Console => "console",
            SideTab::Clipart => "clipart",
            SideTab::Description => "description",
            SideTab::Recording => "recording",
            SideTab::Camera => "camera",
            SideTab::Zones => "zones",
            SideTab::PictureStyles => base_ui::editor::style_gallery::TAB_ID,
            SideTab::Groups => base_ui::editor::group_tree::TAB_ID,
            SideTab::Plugin => "plugin",
        }
    }

    fn from_id(id: &str) -> Option<SideTab> {
        [SideTab::Properties, SideTab::Layers, SideTab::Material, SideTab::Device, SideTab::Control, SideTab::Console, SideTab::Clipart, SideTab::Description, SideTab::Recording, SideTab::Camera, SideTab::Zones, SideTab::PictureStyles, SideTab::Groups].into_iter().find(|t| t.id() == id)
    }

    fn label(self) -> String {
        match self {
            SideTab::Properties => tr("Properties").to_string(),
            SideTab::Layers => tr("Layers").to_string(),
            SideTab::Material => tr("Material").to_string(),
            SideTab::Device => tr("Device").to_string(),
            SideTab::Control => tr("Control").to_string(),
            SideTab::Console => tr("Console").to_string(),
            SideTab::Clipart => clipart_ui::tab_label().to_string(),
            SideTab::Description => base_ui::description_ui::tab_label().to_string(),
            SideTab::Recording => tr("Recording").to_string(),
            SideTab::Camera => tr("Camera").to_string(),
            SideTab::Zones => tr(base_ui::zones_ui::PAGE).to_string(),
            SideTab::PictureStyles => base_ui::editor::style_gallery::tab_label().to_string(),
            SideTab::Groups => base_ui::editor::group_tree::tab_label().to_string(),
            SideTab::Plugin => String::new(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    Start,
    Editor,
}

/// The purpose of a password question for a recovery file: this plus its slot.
pub(crate) const RECOVER: u32 = 1000;

struct App {
    /// Was a picture selected the frame before (a picture that becomes selected shows the tab of its styles)?
    picture_was_selected: bool,
    /// The password protection of the shown drawing (and the guard of a drawing opened with the open password).
    lock: base_ui::protect_ui::DocLock,
    /// Protected files waiting for their password, and the one just unlocked (its path, JSON and protection) for `open`.
    unlock: Vec<base_ui::protect_ui::Prompt>,
    unlocked: Option<(PathBuf, String, base_core::protect::Protection)>,
    /// A project created in another of the programs, before it opens (see `base_ui::other_program`).
    other_program: base_ui::other_program::OtherProgram,
    scene: Scene,
    ed: EditorState,
    history: History,
    scheme: Scheme,
    lang: Lang,
    status: String,
    screen: Screen,
    path: Option<PathBuf>,
    recent: Vec<PathBuf>,
    logo: Option<egui::TextureHandle>,
    side_tab: SideTab,
    /// The order of the tabs of the side panel and whether it is collapsed.
    tabs: base_ui::side_tabs::SideTabs,
    clip: ClipState,
    /// The free text of the project, kept for the next save.
    description: String,
    /// The parts of the project file that are not ours (laser, pen...), kept as they were read and written back.
    kept: Project,
    /// The devices that are kept between runs, the one the project is made for, and which of the list it is.
    devices: Vec<Device>,
    device: Device,
    active: Option<usize>,
    start_sel: usize,
    dev_edit: Option<DeviceEdit>,
    /// The window for a new device (`add_device_ui`).
    add_dev: Option<add_device_ui::AddDev>,
    confirm_delete: bool,
    /// The bits (ready-made and the user's own, which are kept for every device) and the window of the library.
    tools: Library,
    tools_win: ToolsWindow,
    /// The drag knives (ready-made and the person's) and the window that edits them.
    knives: base_core::knife_lib::KnifeLibrary,
    knives_win: base_ui::knives_ui::KnivesWindow,
    layers: Vec<MillLayer>,
    stock: Stock,
    view: View3d,
    /// The tabs of the layer being edited are placed on the work area by hand (not saved), and what a press is doing.
    tab_edit: bool,
    hand_tab_drag: handtabs::Editing,
    /// The stock with the cuts as the 3D view draws it, and the key for which it was found empty.
    surface: Option<view3d::Surface>,
    surface_none: Option<(u64, usize, [u64; 5])>,
    /// The bottom face of a two-sided project in the 3D view, carved by side B (with the key it was made for).
    surface_b: Option<((u64, usize, [u64; 5]), Option<view3d::Surface>)>,
    /// The two sides of a two-sided project for the 3D view, seen from side A: (the program stamp, top, bottom).
    sides3d: Option<(u64, toolpath::Program, toolpath::Program)>,
    /// A post or a block: the programs of all its faces for the 3D view, made for the project as it was then.
    solid3d: Option<(u64, Vec<toolpath::Program>)>,
    /// How many of the steps of `rev` were switches of the shown face (or side): `rev` less these counts the changes of the project
    /// itself, which the programs of all the faces of a block hang on.
    switch_revs: u64,
    /// The faces of a post or a block carved by their programs (the shown face is `surface`), by face.
    face_surfaces: Vec<Option<(u64, Option<view3d::Surface>)>>,
    /// The picture of a post or a block in the 3D view that was made last (made again when the object or the view changes).
    solid_pic: std::cell::RefCell<Option<(u64, egui::TextureHandle)>>,
    /// The lines of the drawing for the 3D window, kept while the drawing, the work area and the shown layers stay as they are.
    project_lines: Option<((u64, u64, Vec<bool>), Vec<view3d::ProjectLine>)>,
    show_3d: bool,
    prog: Option<std::sync::Arc<Program>>,
    /// What the preview shows: the project as it was when the preview was opened or gone to.
    pv_hold: base_ui::preview_hold::PreviewHold<preview_ui::Previewed>,
    /// Counts the changes of the project; the program is made again when `job_stamp` differs from `prog_rev`.
    rev: u64,
    /// The layers that hold pictures and were switched to the Picture operation already (so that a person who changes the
    /// operation of such a layer is not overruled).
    picture_layers: std::collections::HashSet<usize>,
    /// The list of layers shows all of them (not only those with shapes).
    show_all_layers: bool,
    autosave: base_core::autosave::Timer,
    /// Auto-save on or off and how often (Settings → Program options).
    autosave_opts: base_core::autosave::Options,
    /// The revision at the last save by hand, open or new; `rev` differing from it is unsaved work (see `is_dirty`).
    saved_rev: u64,
    /// The tabs of open drawings (the shown one is the live fields above), and the number of the recovery file of the shown one.
    tabs_state: workspaces::Tabs,
    /// The next click on the work area sets the zero of the program (the button in the device settings).
    pick_origin: bool,
    /// The next click on a shape makes it the boundary of this layer (the button in the panel of the layer).
    boundary_pick: Option<usize>,
    /// The icon of the work coordinate system is being dragged.
    wcs_drag: bool,
    /// The zero before the last pick or drag, for one step of undo (forgotten when something else is changed).
    wcs_undo: Option<device::Wcs>,
    /// The central area in panes (one pane unless the person split the view).
    panes: base_ui::work_panes::Panes,
    /// The G-code of the projects as text that can be edited (one for a project), and the one whose tab is being closed.
    gcode_texts: Vec<base_ui::gcode_text_ui::GcodeText>,
    closing_text: Option<usize>,
    slot: usize,
    /// The program is being closed: every tab with unsaved work is asked about in turn.
    quitting: bool,
    /// The last tab was closed: the program closes too.
    close_program: bool,
    /// Draw the no-go zones on the work area (kept between runs).
    zones_visible: bool,
    /// The web server and API (Program options).
    web: base_ui::web_api::WebApi,
    /// When the running job started and how long it was thought to take (for the web page).
    clock: base_ui::job_clock::JobClock,
    /// The last tab was closed: asking whether to close the program or to go back to the start screen.
    ask_quit: bool,
    /// Saves the projects in the background.
    pub(crate) saver: base_ui::save_bg::Saver,
    unseen: base_ui::unseen::Unseen,
    allow_close: bool,
    /// When the tabs that are not shown were last written.
    parked_saved_at: std::time::Instant,
    /// An unsaved project left by an earlier run (offered on the start screen).
    recovery: Vec<base_core::autosave::Found>,
    prog_rev: u64,
    /// Options of a job, in the Control tab (this session only): cut the elements one after the other, and cut only what is
    /// selected when the G-code is saved or the job started.
    one_by_one: bool,
    /// The project setup window (material, zero, Z from the bottom).
    setup: setup_ui::Setup,
    /// The question how the G-code of a two-sided project is saved.
    sides_save: base_ui::two_sided::SaveDialog,
    /// The window of the technical drawing is open.
    drawing_open: bool,
    /// The technical drawing is a tab of the work area, not a window.
    drawing_docked: bool,
    /// The kind of the technical drawing (ISO, ASME, JIS).
    drawing_standard: drawing_ui::Standard,
    /// The zoom and the shift of the technical drawing.
    drawing_view: (f32, egui::Vec2),
    /// The answer of a request to a Duet board that runs in a thread.
    duet_rx: Option<std::sync::mpsc::Receiver<(duet_glue::DuetJob, Result<String, String>)>>,
    /// The library of layer settings (read from its file when first needed) and the name typed for the next one.
    presets: Option<base_ui::layer_presets_ui::Library<layers::MillLayer>>,
    presets_ui: base_ui::layer_presets_ui::PresetsUi,
    selection_only: bool,
    /// The side of a two-sided job that is cut now (this session only).
    side: layers::Side,
    /// A two-sided project: the side that is not shown, and how the two lie (File → Project setup…).
    two: Option<sides::Sides>,
    cam: Option<CamState>,
    /// Was the camera picture drawn in the last frame? A stream nobody looks at is stopped (its frames would pile up).
    cam_drawn: bool,
    /// Photos, video and time-lapse of the camera (the folder and the interval are remembered).
    /// The recorder of every camera of the device.
    rigs: base_ui::camera_rec::Rigs,
    /// Where the layers of the job being sent end, for a picture after each layer.
    layer_watch: base_ui::camera_rec::LayerWatch,
    /// The photos of the time-lapse taken with the head moved aside, for the job that runs.
    trips: base_ui::photo_trip::Trips,
    /// The camera window shrinks to the picture.
    cam_fit: base_ui::window::FitWindow,
    /// The way the camera view is shown, its zoom and shift, the size of its window of its own as it was last seen, and the device and
    /// camera they were taken from (`camera_glue`).
    stream_mode: base_ui::camera_view::StreamMode,
    cam_zoom: f32,
    cam_pan: egui::Vec2,
    cam_win: Option<([f32; 2], std::time::Instant)>,
    cam_view_for: Option<(String, usize)>,
    machine: MachineLink,
    control_ui: ControlUi,
    control_devices: base_ui::control_devices_ui::ControlDevicesUi,
    cam_test: Option<base_ui::camera_feed::CamTest>,
    cam_test_wanted: Option<base_core::camimg::CameraSource>,
    fw_open: bool,
    tls_ui: TlsUi,
    cal: CalUi,
    diag: DiagUi,
    diag_gcode: Option<String>,
    plugins: base_ui::plugins_ui::PluginsUi,
    /// The id of the plugin tab that is shown while `side_tab` is `SideTab::Plugin`.
    plugin_tab: &'static str,
    /// What the postprocessor of the last export said, for the status bar.
    post_note: Option<String>,
    /// The G-code file shown in place of the work area (File > View G-code file…).
    gcode_view: Option<base_ui::gcode_view_ui::GcodeViewer>,
    start_from: StartFrom,
    start_lines: Vec<String>,
    /// A job that waits for the check run to find nothing wrong.
    after_check: Option<machine_ui::AfterCheck>,
    /// Test: the preview follows the check run.
    test_follow: Option<base_ui::test_run::TestFollow>,
    playback: base_ui::playback::Playback,
    /// The toolpaths are drawn over the work area.
    toolpaths_on: bool,
    show_camera: bool,
    /// The camera view is a tab of the work area, and that tab is the one shown (in place of the drawing).
    cam_ws_shown: bool,
    /// The preview is a tab of the work area (and not a window) while it is open, and that tab is the shown one.
    pv_tab_shown: bool,
    pv_tab_seen: bool,
    show_options: bool,
    /// When the last Escape was pressed (a second one within half a second selects the select tool).
    /// Look for a newer release when the program starts.
    check_updates: bool,
    update: base_ui::dialogs::UpdateState,
    show_program_options: bool,
    /// File → Project information.
    show_project_info: bool,
    show_about: bool,
    show_guide: bool,
    guide_filter: String,
    print: Option<base_ui::print_ui::PrintDlg>,
    ser2net: Option<base_ui::ser2net_ui::Ser2NetDlg>,
    #[cfg(target_os = "macos")]
    native_menu: Option<native_menu::NativeMenu>,
}

/// A file that is imported into the drawing: a LightBurn project, a UGS design or a DXF drawing.
fn is_import(p: &std::path::Path) -> bool {
    p.extension().is_some_and(|e| base_core::lightburn::EXTENSIONS.iter().chain(&["ugsd", "dxf"]).any(|x| e.eq_ignore_ascii_case(x)))
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> App {
        // The name recorded in the projects that are saved (Program options), shared by all the programs.
        base_ui::authorship_ui::init(&data_paths().base);
        base_ui::gcode_text_ui::init(&data_paths().base);
        let mut app = App::build(&cc.egui_ctx, cc.storage, cfg!(target_os = "macos"));
        if app.check_updates {
            app.update.start(&cc.egui_ctx, &update_glue::CONFIG, false);
        }
        app
    }

    /// Build the app without a window: used by `new` and by the tests.
    fn build(ctx: &egui::Context, storage: Option<&dyn eframe::Storage>, native_menu: bool) -> App {
        static TEXTS: std::sync::Once = std::sync::Once::new();
        TEXTS.call_once(|| i18n::register(&base_ui::texts::TEXTS));
        texts::register();
        let saved = |k: &str| storage.and_then(|st| st.get_string(k));
        let lang = saved("lang").and_then(|c| Lang::from_code(&c)).unwrap_or(Lang::En);
        let scheme = Scheme::from_saved(saved("scheme").as_deref());
        i18n::set_lang(lang);
        base_ui::fonts::install(ctx);
        base_ui::icons::install(ctx);
        theme::apply(ctx, scheme);
        let on = |k: &str, default: bool| saved(k).map(|v| v == "1").unwrap_or(default);
        let ed = EditorState { show_grid: on("grid_main_on", true), snap: on("snap", false), snap_objects: on("snap_objects", false), grid_prefs: saved("grid_prefs").and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default(), grid: saved("grid_main_mm").and_then(|v| v.parse::<f64>().ok()).filter(|g| *g >= 0.1).unwrap_or(EditorState::new().grid), ..EditorState::new() };
        let mut tools = Library::new();
        if let Some(t) = saved("tools") {
            tools.load_text(&t);
        }
        let devices = saved("devices").map(|t| device::load_all(&t)).unwrap_or_default();
        let recent = saved("recent_files").map(|s| s.lines().map(PathBuf::from).take(MAX_RECENT).collect()).unwrap_or_default();
        #[cfg(not(target_os = "macos"))]
        let _ = native_menu;
        let mut app = App {
            scene: Scene::default(),
            ed,
            history: History::default(),
            scheme,
            lang,
            status: tr("Ready").into(),
            screen: Screen::Start,
            path: None,
            recent,
            logo: base_ui::start::load_logo(ctx, app_icon().0, "millcreator-logo"),
            side_tab: SideTab::Properties,
            tabs: base_ui::side_tabs::SideTabs::new(&SideTab::IDS, &saved("tab_order").unwrap_or_default(), saved("side_collapsed").is_some_and(|v| v == "1")),
            clip: ClipState::new(base_core::clipart::Library::open(data_paths().gallery.clone())),
            description: String::new(),
            kept: Project::default(),
            lock: Default::default(),
            unlock: vec![],
            unlocked: None,
            other_program: Default::default(),
            device: devices.first().cloned().unwrap_or_else(Device::dummy),
            active: (!devices.is_empty()).then_some(0),
            devices,
            start_sel: 0,
            dev_edit: None,
            add_dev: None,
            confirm_delete: false,
            layers: layers::default_layers(&tools),
            tools,
            tools_win: ToolsWindow::default(),
            knives: {
                let mut lib = base_core::knife_lib::KnifeLibrary::default();
                if let Some(t) = saved("knives") {
                    lib.load_text(&t);
                }
                lib
            },
            knives_win: Default::default(),
            stock: Stock::default(),
            view: View3d::default(),
            tab_edit: false,
            hand_tab_drag: handtabs::Editing::default(),
            surface: None,
            surface_none: None,
            surface_b: None,
            sides3d: None,
            solid3d: None,
            switch_revs: 0,
            face_surfaces: vec![],
            solid_pic: Default::default(),
            project_lines: None,
            show_3d: false,
            prog: None,
            pv_hold: Default::default(),
            rev: 0,
            picture_layers: Default::default(),
            show_all_layers: false,
            autosave: Default::default(),
            picture_was_selected: false,
            autosave_opts: base_core::autosave::Options::from_settings(|k| saved(k)),
            saved_rev: 0,
            tabs_state: Default::default(),
            pick_origin: false,
            boundary_pick: None,
            wcs_drag: false,
            wcs_undo: None,
            gcode_texts: vec![],
            closing_text: None,
            panes: base_ui::work_panes::Panes::from_json(&saved("panes").unwrap_or_default()),
            slot: 0,
            quitting: false,
            close_program: false,
            ask_quit: false,
            saver: Default::default(),
            unseen: Default::default(),
            allow_close: false,
            parked_saved_at: std::time::Instant::now(),
            recovery: base_core::autosave::find_all(&data_paths().base, "millcreator"),
            prog_rev: 0,
            one_by_one: false,
            setup: setup_ui::Setup::default(),
            sides_save: Default::default(),
            drawing_open: false,
            drawing_docked: false,
            drawing_view: (1.0, egui::Vec2::ZERO),
            drawing_standard: drawing_ui::Standard::Iso,
            duet_rx: None,
            // The tests never touch the presets of whoever runs them.
            presets: cfg!(test).then(|| base_ui::layer_presets_ui::Library::from_path(None, &crate::layer_presets::valid)),
            presets_ui: Default::default(),
            selection_only: false,
            side: layers::Side::Top,
            two: None,
            cam: None,
            cam_drawn: false,
            rigs: base_ui::camera_rec::Rigs::default(),
            layer_watch: base_ui::camera_rec::LayerWatch::default(),
            trips: base_ui::photo_trip::Trips::default(),
            cam_fit: Default::default(),
            stream_mode: base_ui::camera_view::StreamMode::Tab,
            cam_zoom: 1.0,
            cam_pan: egui::Vec2::ZERO,
            cam_win: None,
            cam_view_for: None,
            machine: {
                let mut m = MachineLink::new(ctx);
                m.fw.backup_dir = data_paths().settings.parent().map(|p| p.join("firmware-backups"));
                m
            },
            control_ui: ControlUi::default(),
            control_devices: if cfg!(test) { Default::default() } else { base_ui::control_devices_ui::ControlDevicesUi::from_file() },
            cam_test: None,
            cam_test_wanted: None,
            fw_open: false,
            tls_ui: TlsUi::default(),
            cal: CalUi::default(),
            diag: DiagUi::default(),
            diag_gcode: None,
            plugin_tab: "",
            plugins: base_ui::plugins_ui::PluginsUi::new("millcreator", &data_paths().base),
            post_note: None,
            gcode_view: None,
            start_from: StartFrom::default(),
            start_lines: vec![],
            after_check: None,
            test_follow: None,
            playback: base_ui::playback::Playback::default(),
            toolpaths_on: false,
            show_camera: false,
            cam_ws_shown: false,
            pv_tab_shown: false,
            pv_tab_seen: false,
            show_options: false,
            check_updates: on("check_updates", true),
            zones_visible: on("zones_visible", true),
            web: base_ui::web_api::WebApi::from_saved("MillCreator", base_ui::web_api::PORT_MILLCREATOR, &|k| saved(k)),
            clock: Default::default(),
            update: Default::default(),
            show_program_options: false,
            show_project_info: false,
            show_about: false,
            show_guide: false,
            guide_filter: String::new(),
            print: None,
            ser2net: None,
            #[cfg(target_os = "macos")]
            native_menu: native_menu.then(|| native_menu::install(ctx)),
        };
        app.after_plugins_changed();
        app
    }

    /// What is kept between runs.
    fn settings_pairs(&self) -> Vec<(&'static str, String)> {
        let flag = |b: bool| if b { "1" } else { "0" }.to_string();
        vec![
            ("lang", self.lang.code().to_owned()),
            ("scheme", self.scheme.id().to_owned()),
            ("grid_main_on", flag(self.ed.show_grid)),
            ("snap", flag(self.ed.snap)),
            ("snap_objects", flag(self.ed.snap_objects)),
            ("grid_prefs", serde_json::to_string(&self.ed.grid_prefs).unwrap_or_default()),
            ("grid_main_mm", self.ed.grid.to_string()),
            ("devices", self.devices_text()),
            ("tools", self.tools.save_text()),
            ("knives", self.knives.save_text()),
            ("check_updates", flag(self.check_updates)),
            ("zones_visible", flag(self.zones_visible)),
            ("tab_order", self.tabs.order_string()),
            ("panes", self.panes.to_json()),
            ("side_collapsed", flag(self.tabs.collapsed)),
            ("recent_files", self.recent.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join("\n")),
        ]
        .into_iter()
        .chain(self.autosave_opts.settings())
        .chain(self.web.settings_pairs())
        .collect()
    }

    fn add_recent(&mut self, p: &std::path::Path) {
        let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        self.recent.retain(|r| *r != p);
        self.recent.insert(0, p);
        self.recent.truncate(MAX_RECENT);
    }

    /// A new, empty design.
    pub(crate) fn new_design(&mut self) {
        if self.screen == Screen::Start {
            self.take_selected_device();
        }
        self.scene = Scene::default();
        self.history = History::default();
        self.path = None;
        self.description.clear();
        self.kept = Project::default();
        self.background_from_project(&Project::default());
        self.layers = layers::default_layers(&self.tools);
        self.stock = Stock::default();
        self.two = None;
        self.side = layers::Side::Top;
        // A new project has the work area of the machine, not the one an earlier project made of it.
        (self.device.area.x, self.device.area.y) = self.machine_area();
        self.touch_rev();
        self.reset_picture_layers();
        self.autosave_in_sync();
        self.ed.sel.clear();
        self.ed.node_sel.clear();
        // Asked and told again about objects beside the work area: a new project, or one opened again.
        self.ed.outside_quiet = Default::default();
        self.ed.view.need_fit = true;
        self.lock = Default::default();
        self.ed.locked = false;
        self.screen = Screen::Editor;
        self.status = tr("Ready").into();
    }

    fn open(&mut self, path: PathBuf) {
        // A picture goes on the page of the drawing (the import dialog adjusts it, and it can be traced into outlines).
        if base_ui::editor::is_image_file(&path) {
            if self.screen == Screen::Start {
                self.new_design();
            }
            return self.open_image_dialog(path);
        }
        // A 3D model becomes the depth map of a relief.
        if model3d::is_model_file(&path) {
            return self.import_model(path);
        }
        // A LightBurn project or a UGS design is imported into the drawing, not opened.
        if is_import(&path) {
            return self.import_file(path);
        }
        // A G-code file is shown, not opened (unless a plugin reads that extension).
        if base_ui::gcode_view_ui::is_gcode(&path) && !self.plugin_reads(&path) {
            return self.open_gcode(path);
        }
        if self.try_plugin_import(&path) {
            return;
        }
        if self.screen == Screen::Start {
            self.take_selected_device();
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let is_project = path.extension().is_some_and(|e| e.eq_ignore_ascii_case(project::EXTENSION));
        // A protected project: its password first (`dialogs` comes back here with what it unlocked).
        let unlocked = self.unlocked.take().filter(|(p, ..)| *p == path);
        let protection = unlocked.as_ref().map(|(_, _, p)| p.clone());
        if is_project && unlocked.is_none() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                if base_core::protect::is_sealed(&text) {
                    self.unlock.push(base_ui::protect_ui::Prompt::new(path, text, 0));
                    return;
                }
            }
        }
        let read = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|d| {
            if let Some((_, json, _)) = &unlocked {
                return Project::from_json(json).map(|p| (p.scene.clone(), Some(p)));
            }
            if is_project {
                let text = String::from_utf8(d).map_err(|_| "this is not a project file".to_string())?;
                Project::from_json(&text).map(|p| (p.scene.clone(), Some(p)))
            } else {
                read_scene(&d).map(|s| (s, None))
            }
        });
        match read {
            Ok((scene, file)) => {
                // A project created in another of the programs: the window says so first (and offers that program).
                let creator = file.as_ref().and_then(|p| p.authorship.creator.as_ref()).map(|c| c.program.as_str());
                if self.other_program.hold(&path, creator, "MillCreator", self.ed.grid_prefs.other_program_note) {
                    self.unlocked = unlocked;
                    return;
                }
                // A drawing goes into a tab of its own (a blank tab is used as it is); a project that is open is shown.
                if !self.tab_for_file(&path, is_project) {
                    return;
                }
                // The milling part of the project: layers, material and the bits it uses (they join the library).
                let loaded = match &file {
                    Some(p) => section::load(p, &mut self.tools),
                    None => section::load(&Project::default(), &mut self.tools),
                };
                let loaded = match loaded {
                    Ok(l) => l,
                    Err(e) => {
                        self.status = format!("Could not open {name}: {e}");
                        return;
                    }
                };
                self.layers = loaded.layers;
                self.stock = loaded.stock;
                self.touch_rev();
                // Sections of other programs wait here until the next save; a drawing from SVG or PDF has none.
                self.description = file.as_ref().map(|p| p.description.clone()).unwrap_or_default();
                self.kept = file.unwrap_or_default();
                self.kept.scene = Scene::default();
                let mut kept = std::mem::take(&mut self.kept);
                self.background_from_project(&kept);
                self.sides_from_project(&mut kept);
                self.kept = kept;
                self.status = format!("Opened {name}: {} shapes", scene.shapes.len());
                if let Some(m) = loaded.machine.as_ref().and_then(|m| m.differences(&self.device)) {
                    self.status.push_str(&format!(" — {}", tr("this project was made for a different machine: {}").replace("{}", &m)));
                }
                if !loaded.added_tools.is_empty() {
                    self.status.push_str(&format!(" — {}: {}", tr("bits added to the library"), loaded.added_tools.join(", ")));
                    self.tools_win.changed = true;
                }
                self.scene = scene;
                self.lock = base_ui::protect_ui::DocLock::new(protection, &self.scene);
                self.ed.locked = self.lock.locked();
                if self.sides_from_bottom_layers() {
                    self.status.push_str(&format!(" — {}", tr("the shapes of the layers for the bottom are now side B")));
                }
                self.reset_picture_layers();
                self.history = History::default();
                self.ed.sel.clear();
                self.ed.node_sel.clear();
                // Asked and told again about objects beside the work area: a new project, or one opened again.
                self.ed.outside_quiet = Default::default();
                self.ed.view.need_fit = true;
                self.screen = Screen::Editor;
                self.add_recent(&path);
                // An SVG or PDF is not saved over: the next save asks for a project name.
                self.path = is_project.then_some(path);
                self.autosave_in_sync();
            }
            Err(e) => self.status = format!("Could not open {name}: {e}"),
        }
    }

    /// Import a LightBurn project or a UGS design into the drawing: its shapes are added, selected, and undoable. The ways
    /// of cutting of a UGS design become the settings of the layers that have no shapes yet; the other layers keep theirs.
    fn import_file(&mut self, path: PathBuf) {
        if self.screen == Screen::Start {
            self.new_design();
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let is_ugsd = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ugsd"));
        let is_dxf = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("dxf"));
        let area_h = self.work_size().1;
        let max_rpm = self.device.spindle.max_rpm;
        let last = layers::LAYER_COUNT - 1;
        // A DXF drawing: its layers go to the layers of the project that have no shapes yet, one after the other.
        let used_layers: std::collections::HashSet<usize> = self.scene.shapes.iter().map(|s| s.layer).collect();
        let read = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|d| {
            if is_dxf {
                let dxf = base_core::dxf::parse(&d, area_h)?;
                let (scene, note) = dxf_scene(dxf.outlines, &used_layers);
                let mut warnings = dxf.warnings;
                warnings.extend(note);
                return Ok((scene, warnings, None));
            }
            let text = String::from_utf8(d).map_err(|_| "this is not a text file".to_string())?;
            if is_ugsd {
                let imp = base_core::ugsd::import(&text, area_h, layers::LAYER_COUNT)?;
                let ls = ugs_import::layers(&imp, &mut self.tools, max_rpm);
                Ok((imp.scene, imp.warnings, Some((ls, imp.cuts.iter().map(|c| c.index).collect::<Vec<_>>()))))
            } else {
                let imp = base_core::lightburn::import(&text, area_h)?;
                Ok((imp.scene, imp.warnings, None))
            }
        });
        match read {
            Ok((scene, warnings, ugs)) => {
                self.checkpoint();
                let used: std::collections::HashSet<usize> = self.scene.shapes.iter().map(|s| s.layer).collect();
                if let Some(((new_layers, added), cut_layers)) = ugs.map(|(l, c)| (l, c)) {
                    for i in cut_layers.into_iter().filter(|i| !used.contains(i)) {
                        self.layers[i] = new_layers[i].clone();
                    }
                    if let Some(a) = added {
                        self.status = format!("{}: {a}", tr("bits added to the library"));
                        self.tools_win.changed = true;
                    }
                }
                let n = scene.shapes.len();
                let ids = self.scene.append(scene, last);
                self.ed.sel = ids.into_iter().collect();
                self.ed.node_sel.clear();
                self.touch_rev();
                self.ed.view.need_fit = true;
                self.status = format!("Imported {n} shapes from {name}");
                if !warnings.is_empty() {
                    self.status.push_str(&format!(" (some parts could not be used: {})", warnings.join("; ")));
                }
            }
            Err(e) => self.status = format!("Could not import {name}: {e}"),
        }
    }

    /// The project as it is saved: the drawing, the description and the milling part, with the sections of other
    /// programs as they were read.
    fn to_project(&self) -> Project {
        let mut p = Project::new(self.scene.clone());
        p.description = self.description.clone();
        p.authorship = self.kept.authorship.clone();
        p.set_section(section::SECTION, &section::MillSection::new(&self.layers, &self.stock, &self.device, &self.tools));
        p.restore_sections(&self.kept.other_sections(section::SECTION));
        p.restore_extra(self.kept.extra());
        self.background_to_project(&mut p);
        self.sides_to_project(&mut p);
        p
    }

    /// Save: to the file the project has in the background, told only when it fails; to a new one (asked for) at once.
    fn save(&mut self, as_new: bool) {
        if let Some(p) = self.path.clone().filter(|_| !as_new) {
            self.add_recent(&p);
            self.save_behind(&p, base_ui::save_bg::Kind::ByHand);
            return;
        }
        let Some(path) = rfd::FileDialog::new().add_filter("Project", &[project::EXTENSION]).set_file_name("untitled.cre").save_file() else { return };
        self.settle_saves();
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        // Who saves it, and when: kept with the project for the next save too.
        base_ui::authorship_ui::stamp(&mut self.kept.authorship, "MillCreator", VERSION, false);
        match std::fs::write(&path, self.lock.seal(self.to_project().to_json())) {
            Ok(()) => {
                self.status = format!("Saved {name}");
                self.add_recent(&path);
                base_ui::start::set_file_icon(&path);
                self.path = Some(path);
                // The project has a name now: what was kept for it while it had none is not needed.
                self.autosave_saved_by_hand();
            }
            Err(e) => self.saver.failed(&path, &e.to_string()),
        }
    }

    fn open_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Project, SVG, PDF, Illustrator, EPS, VectorCraft, DXF, 3D model", &[project::EXTENSION, "svg", "pdf", "ai", "eps", "vectorcraft", "ugsd", "dxf", "stl", "obj", "3mf"]).pick_file() {
            self.open(p);
        }
    }

    /// File > Import > Import LightBurn / MillMage project…: the shapes of the project come over as a new, unsaved drawing.
    fn import_lightburn_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("LightBurn / MillMage", &base_core::lightburn::EXTENSIONS).pick_file() {
            self.open(p);
        }
    }

    /// File > Import > Import SVG… and Import Adobe Illustrator / PDF / EPS / VectorCraft…: the paths are added to the drawing. (*Open…* makes a new tab of them.)
    fn import_drawing_dialog(&mut self, what: &str, extensions: &[&str]) {
        if let Some(p) = rfd::FileDialog::new().add_filter(what, extensions).pick_file() {
            if self.screen == Screen::Start {
                self.new_design();
            }
            self.import_drawing_path(p);
        }
    }

    /// The first name of an exported file: that of the project.
    fn file_stem(&self) -> String {
        self.path.as_ref().and_then(|p| p.file_stem()).map_or("drawing".to_string(), |s| s.to_string_lossy().into_owned())
    }

    /// File > Import > Import DXF…: the lines, arcs and curves of the drawing are added to the drawing.
    fn import_dxf_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("DXF", &["dxf"]).pick_file() {
            self.open(p);
        }
    }

    /// File > Import > Import UGS design…: the shapes and the ways of cutting of a UGS Designer file come over as a new,
    /// unsaved drawing.
    fn import_ugsd_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("UGS Designer", &["ugsd"]).pick_file() {
            self.open(p);
        }
    }

    /// The size of the work area of the device in mm.
    fn work_size_mm(&self) -> (f64, f64) {
        (self.device.area.x, self.device.area.y)
    }

    /// Something in the project changed: the toolpaths are out of date.
    fn touch_rev(&mut self) {
        self.rev += 1;
    }

    fn undo(&mut self) {
        // While the photo editor is open, its own strokes are undone, not the drawing.
        if base_ui::editor::photo_edit::take_undo(self, false) {
            return;
        }
        if self.undo_wcs() {
            return;
        }
        if let Some(s) = self.history.back(&self.scene) {
            self.scene = s;
            self.forget_missing();
            self.touch_rev();
        }
    }

    fn redo(&mut self) {
        // While the photo editor is open, its own strokes are undone, not the drawing.
        if base_ui::editor::photo_edit::take_undo(self, true) {
            return;
        }
        if let Some(s) = self.history.forward(&self.scene) {
            self.scene = s;
            self.forget_missing();
            self.touch_rev();
        }
    }

    /// Drop selected shapes that the undo took away.
    fn forget_missing(&mut self) {
        let scene = &self.scene;
        self.ed.sel.retain(|id| scene.shape(*id).is_some());
        self.ed.node_sel.retain(|(id, _, _)| scene.shape(*id).is_some());
        self.ed.active_seg = None;
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        // The Ctrl/Cmd keys of the menus. The native bar of macOS has only the keys of the entries it owns (New, Open, Save, Save as); the
        // others are taken here, on every system.
        #[cfg(target_os = "macos")]
        let native_bar = self.native_menu.is_some();
        #[cfg(not(target_os = "macos"))]
        let native_bar = false;
        // The native menu module exists only on macOS.
        #[cfg(target_os = "macos")]
        let owned = |a: Act| native_bar && native_menu::owns_shortcut(a);
        #[cfg(not(target_os = "macos"))]
        let owned = |_: Act| native_bar;
        if let Some(a) = base_ui::menu::shortcut_act(ctx, &crate::menu::menus(), |a| base_ui::menu::MenuHost::act_enabled(self, a) && !owned(a)) {
            base_ui::menu::MenuHost::run_act(self, ctx, a);
            return;
        }
        // Ctrl+1 … Ctrl+0 show a tab, Ctrl+W closes the shown one.
        match base_ui::doc_tabs::shortcut(ctx) {
            Some(base_ui::doc_tabs::TabKey::Select(i)) => self.switch_to(i),
            Some(base_ui::doc_tabs::TabKey::Close) => self.close_tab_request(),
            None => {}
        }
        let (cmd, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        let pressed = |k: egui::Key| ctx.input(|i| i.key_pressed(k));
        if cmd {
            #[cfg(target_os = "macos")]
            let native = self.native_menu.is_some();
            #[cfg(not(target_os = "macos"))]
            let native = false;
            if pressed(egui::Key::Z) {
                if shift {
                    self.redo();
                } else {
                    self.undo();
                }
            } else if pressed(egui::Key::Y) {
                self.redo();
            } else if pressed(egui::Key::A) {
                self.select_all();
            } else if pressed(egui::Key::C) {
                self.copy();
            } else if pressed(egui::Key::V) {
                self.paste();
            } else if pressed(egui::Key::D) {
                self.duplicate();
            } else if pressed(egui::Key::G) {
                if shift {
                    self.ungroup_selection();
                } else {
                    self.group_selection();
                }
            } else if !native && pressed(egui::Key::N) {
                self.new_tab();
            } else if !native && pressed(egui::Key::S) {
                self.save(shift);
            } else if !native && pressed(egui::Key::O) {
                self.open_dialog();
            } else if !native && pressed(egui::Key::Q) {
                self.request_close(ctx);
            }
        } else {
            // The arrows move the selected shapes, unless they move the machine (the Keyboard switch of the Control tab).
            let arrows = !self.machine.keyboard_jog;
            base_ui::editor::plain_keys(self, ctx, arrows);
        }
    }

    #[cfg(target_os = "macos")]
    fn native_menu_frame(&mut self, ctx: &egui::Context) {
        let Some(mut nm) = self.native_menu.take() else { return };
        for a in nm.take_actions() {
            self.run_act(ctx, a);
        }
        nm.sync(|a| self.act_checked(a), |a| self.act_enabled(a), &self.recent);
        self.native_menu = Some(nm);
    }

    /// A file dropped on the window is opened.
    fn handle_drops(&mut self, ctx: &egui::Context) {
        let files: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if let Some(p) = files.into_iter().next() {
            self.open(p);
        }
    }

    /// The bar across the top of the window.
    fn title_bar(&mut self, ui: &mut egui::Ui) {
        let mut title = format!("MillCreator {VERSION}");
        if let Some(name) = self.path.as_ref().and_then(|p| p.file_name()) {
            title.push_str(&format!("  —  {}", name.to_string_lossy()));
        }
        if base_ui::window::title_bar(ui, &title, self.logo.as_ref()) {
            let ctx = ui.ctx().clone();
            self.request_close(&ctx);
        }
    }

    /// The bar under the menu: the tool, new and open, the grid, and the size of the selection.
    fn control_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            base_ui::editor::control_name(self, ui);
            ui.separator();
            let ctx = ui.ctx().clone();
            for (act, icon, tip, ink) in [(Act::New, "file-plus", "New", NEW_BLUE), (Act::Open, "folder-open", "Open…", OPEN_ORANGE), (Act::Save, "save", "Save", SAVE_GREEN)] {
                if icon_button_ink(ui, icon, &tr(tip), true, 28.0, ink) {
                    self.run_act(&ctx, act);
                }
            }
            ui.separator();
            base_ui::editor::grid_toggles(self, ui);
            ui.separator();
            self.view_buttons(ui);
            // Beside the buttons that show things: the G-code, shown without saving it, and written to a file.
            if ui.button(tr("Preview G-code")).on_hover_text(tr("Show the G-code without saving it")).clicked() {
                self.preview_gcode();
            }
            if base_ui::window::save_button(ui, &tr("Save G-code")).clicked() {
                self.export_gcode();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                base_ui::editor::selection_size(self, ui);
            });
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            base_ui::widgets::message(ui, self.status.as_str());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                base_ui::editor::zoom_and_cursor(self, ui);
                ui.separator();
                if let Some((word, colour)) = self.web.status_word() {
                    ui.label(RichText::new(word).color(colour));
                    ui.separator();
                }
                ui.label(RichText::new(&self.device.name).color(theme::text_dim())).on_hover_text(tr("The device of this project"));
                ui.separator();
                let (text, color) = if self.machine.connected {
                    let state = if self.machine.state.is_empty() { tr("Connected").to_string() } else { self.machine.state.clone() };
                    (state, Color32::from_rgb(0x2e, 0xa0, 0x4f))
                } else {
                    (tr("Disconnected").to_string(), theme::text_dim())
                };
                ui.label(RichText::new(text).color(color));
                base_ui::job_clock::show(ui, self.machine.progress, &self.clock);
            });
        });
    }

    /// The ids of the tabs that exist only sometimes: the camera view, and the tab of every plugin that has settings.
    fn extra_tabs(&self) -> Vec<&'static str> {
        self.camera_side_tab().then_some("camera").into_iter().chain(base_ui::editor::group_tree::group_selected(self).then_some(base_ui::editor::group_tree::TAB_ID)).chain((!self.device.zones.is_empty()).then_some("zones")).chain(self.plugins.side_tabs().into_iter().map(|(id, _)| id)).chain(base_ui::editor::style_gallery::picture_selected(self).then_some(base_ui::editor::style_gallery::TAB_ID)).collect()
    }

    /// The label of a tab, also of a tab of a plugin.
    fn tab_label(&self, id: &str) -> String {
        if base_ui::plugins_ui::PluginsUi::is_side_tab(id) {
            return self.plugins.side_tab_label(id);
        }
        SideTab::from_id(id).map(SideTab::label).unwrap_or_default()
    }

    /// The id of the tab that is shown (of the plugin tab, when one is).
    fn shown_tab_id(&self) -> &'static str {
        if self.side_tab == SideTab::Plugin {
            self.plugin_tab
        } else {
            self.side_tab.id()
        }
    }

    /// A click on the tab `id`.
    fn pick_side_tab(&mut self, id: &'static str) {
        if base_ui::plugins_ui::PluginsUi::is_side_tab(id) {
            self.plugin_tab = id;
            self.side_tab = SideTab::Plugin;
        } else if let Some(t) = SideTab::from_id(id) {
            self.side_tab = t;
        }
    }

    /// The collapsed side panel: a narrow strip with the names of the tabs; a click on one opens the panel on it.
    fn side_strip(&mut self, ui: &mut egui::Ui) {
        let extra = self.extra_tabs();
        let labels: std::collections::HashMap<&str, String> = SideTab::IDS.iter().copied().chain(extra.iter().copied()).map(|id| (id, self.tab_label(id))).collect();
        let label = |id: &str| labels.get(id).cloned().unwrap_or_default();
        if let Some(t) = self.tabs.strip(ui, self.shown_tab_id(), &extra, &label) {
            self.pick_side_tab(t);
        }
    }

    /// The tabs of the right panel.
    fn side_panel(&mut self, ui: &mut egui::Ui) {
        let extra = self.extra_tabs();
        // A tab that is gone (no camera, the plugin removed or switched off) gives way to the first one.
        if self.side_tab == SideTab::Camera && !extra.contains(&"camera") || self.side_tab == SideTab::Zones && !extra.contains(&"zones") || self.side_tab == SideTab::Plugin && !extra.contains(&self.plugin_tab) || self.side_tab == SideTab::PictureStyles && !extra.contains(&base_ui::editor::style_gallery::TAB_ID) {
            self.side_tab = SideTab::Properties;
        }
        // The tab of the groups comes forward with a group that is selected or made, and goes with the last one.
        if let Some(id) = base_ui::editor::group_tree::follow(self, self.shown_tab_id()) {
            self.pick_side_tab(id);
        }
        // A picture that becomes selected shows the tab of its styles (a picture picked in the tree of the groups leaves the tree open).
        let picture = base_ui::editor::style_gallery::picture_selected(self);
        if picture && !self.picture_was_selected && self.side_tab != SideTab::Groups {
            self.side_tab = SideTab::PictureStyles;
        }
        self.picture_was_selected = picture;
        let labels: std::collections::HashMap<&str, String> = SideTab::IDS.iter().copied().chain(extra.iter().copied()).map(|id| (id, self.tab_label(id))).collect();
        let label = |id: &str| labels.get(id).cloned().unwrap_or_default();
        if let Some(t) = self.tabs.bar(ui, self.shown_tab_id(), &extra, &label) {
            self.pick_side_tab(t);
        }
        ui.separator();
        match self.side_tab {
            SideTab::Properties => {
                egui::ScrollArea::vertical().id_salt("tab_props").auto_shrink([false, false]).show(ui, |ui| {
                    if base_ui::editor::properties_sections(self, ui) {
                        ui.separator();
                        base_ui::editor::layer_section(self, ui);
                    } else {
                        ui.label(RichText::new(tr("Nothing selected")).color(theme::text_dim()));
                    }
                });
            }
            SideTab::Layers => self.layers_panel(ui),
            SideTab::Material => self.material_panel(ui),
            SideTab::Device => {
                egui::ScrollArea::vertical().id_salt("tab_device").auto_shrink([false, false]).show(ui, |ui| {
                    self.device_tab(ui);
                    ui.separator();
                    self.machine_section(ui);
                });
            }
            SideTab::Control => {
                let td = self.tool_diameter();
                let job_box = self.job_box();
                let travel = [self.device.area.x, self.device.area.y, self.device.area.z];
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    if self.device.duet.enabled {
                        self.duet_buttons(ui);
                    }
                    self.quick_row(ui);
                    ui.add_space(4.0);
                    self.start_button(ui);
                    ui.add_space(4.0);
                    // STOP is live only while the machine works (a job, a jog, homing, a held move).
                    if control_ui::stop_button(ui, self.machine.working()) {
                        self.abort_job();
                    }
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                    self.job_buttons(ui);
                    let c = ControlCtx { control: &self.device.control, safe_z: self.device.safe_z, tool_diameter: td, job_box, probe: true, travel, spindle: Some(control_ui::SpindleCtx { min_rpm: self.device.spindle.min_rpm, max_rpm: self.device.spindle.max_rpm }), zeroing: true, z_axis: true, hold_to_move: self.device.connection.grbl_version == base_core::machine::GrblVersion::Grbl11 };
                    if let Some(s) = control_ui::panel(ui, &mut self.machine, &mut self.control_ui, &c) {
                        self.status = s;
                    }
                });
            }
            SideTab::Console => {
                if let Some(line) = self.machine.console.show(ui, self.machine.connected, &self.ed.grid_prefs.console) {
                    self.machine_line(&line);
                }
            }
            SideTab::Clipart => self.clipart_panel(ui),
            SideTab::Description => {
                if base_ui::description_ui::panel(ui, &mut self.description) {
                    self.touch_rev();
                }
            }
            SideTab::Plugin => {
                let id = self.plugin_tab;
                egui::ScrollArea::vertical().id_salt("tab_plugin").auto_shrink([false, false]).show(ui, |ui| {
                    self.plugins.side_tab_ui(ui, id);
                });
            }
            SideTab::Recording => {
                egui::ScrollArea::vertical().id_salt("tab_recording").auto_shrink([false, false]).show(ui, |ui| self.recording_tab(ui));
            }
            SideTab::PictureStyles => base_ui::editor::style_gallery::panel(self, ui),
            SideTab::Groups => base_ui::editor::group_tree::panel(self, ui),
            SideTab::Zones => {
                let units = base_ui::editor::EditorHost::units(self);
                let mut zones = self.device.zones.clone();
                if base_ui::zones_ui::panel(ui, units, &mut zones, true, &tr(device_ui::ZONE_HEIGHTS)) {
                    self.set_zones(zones);
                }
            }
            SideTab::Camera => {
                egui::ScrollArea::vertical().id_salt("tab_camera").auto_shrink([false, false]).show(ui, |ui| self.camera_tab(ui));
            }
        }
    }

    fn start_screen(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                base_ui::start::start_header(ui, self.logo.as_ref(), "MillCreator", VERSION);
                ui.add_space(18.0);
                if !self.recovery.is_empty() {
                    if let Some(choice) = base_ui::autosave_ui::banner_all(ui, &self.recovery.clone(), 460.0) {
                        self.recovery_choice(choice);
                    }
                    ui.add_space(12.0);
                }
                let frame = egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(12));
                frame.show(ui, |ui| {
                    ui.set_width(460.0);
                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| self.device_section(ui));
                });
                ui.add_space(12.0);
                ui.label(RichText::new(tr("Start")).size(16.0).strong());
                ui.label(RichText::new(tr("Open a drawing or start an empty design.")).color(theme::text_dim()));
                ui.add_space(8.0);
                let frame = egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(12));
                frame.show(ui, |ui| {
                    ui.set_width(460.0);
                    let new = egui::Button::image_and_text(base_ui::icons::slot(Some("file-plus"), Color32::WHITE), RichText::new(tr("New")).color(Color32::WHITE).strong()).fill(theme::accent());
                    if ui.add_sized([ui.available_width(), 30.0], new).clicked() {
                        self.run_act(&ctx, Act::New);
                    }
                    ui.add_space(4.0);
                    let open = egui::Button::image_and_text(base_ui::icons::slot(Some("folder-open"), theme::text()), tr("Open…"));
                    if ui.add_sized([ui.available_width(), 30.0], open).clicked() {
                        self.run_act(&ctx, Act::Open);
                    }
                    ui.add_space(4.0);
                    let view = egui::Button::image_and_text(base_ui::icons::slot(Some("eye"), theme::text()), tr(base_ui::gcode_view_ui::MENU_VIEW));
                    if ui.add_sized([ui.available_width(), 30.0], view).clicked() {
                        self.run_act(&ctx, Act::ViewGcode);
                    }
                    if !self.recent.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new(tr("Open recent")).color(theme::text_dim()));
                        let mut chosen = None;
                        for (i, p) in self.recent.iter().enumerate().take(5) {
                            if base_ui::start::recent_button(ui, p).clicked() {
                                chosen = Some(i as u8);
                            }
                        }
                        if let Some(i) = chosen {
                            self.run_act(&ctx, Act::OpenRecent(i));
                        }
                    }
                });
                ui.add_space(14.0);
                let (l, s) = base_ui::start::start_prefs(ui, self.lang, self.scheme);
                if let Some(l) = l {
                    self.run_act(&ctx, Act::SetLang(l));
                }
                if let Some(s) = s {
                    self.run_act(&ctx, Act::SetScheme(s));
                }
            });
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        // Files the system handed over while the program runs (macOS).
        for p in base_ui::open_files::take() {
            self.open(p);
        }
        if let Some(p) = base_ui::other_program::window(ctx, &mut self.other_program, &mut self.ed.grid_prefs.other_program_note) {
            self.open(p);
        }
        // A protected file waiting for its password.
        if let Some(base_ui::protect_ui::Unlocked::Opened { path, json, protection, purpose }) = base_ui::protect_ui::prompt_window(ctx, &mut self.unlock) {
            self.unlocked = Some((path.clone(), json, protection));
            match purpose.checked_sub(RECOVER) {
                Some(slot) => self.recover_one(path, slot as usize),
                None => self.open(path),
            }
            if self.lock.locked() {
                self.status = base_ui::protect_ui::locked_message();
            }
        }
        // A drawing opened with the open password stays as it was.
        if self.lock.check(&mut self.scene) {
            self.status = base_ui::protect_ui::locked_message();
            self.touch_rev();
        }
        // The owner password (asked for from the menu of the tab, or typed in the Protection part of the setup): everything again.
        let name = base_ui::doc_tabs::title_of(self.path.as_deref());
        let mut unlocked = self.lock.owner_window(ctx, &name);
        unlocked |= base_ui::protect_ui::setup_unlock(&mut self.setup.protect, &mut self.lock);
        if unlocked {
            self.ed.locked = false;
            self.status = base_ui::protect_ui::unlocked_message();
        }
        self.close_dialogs(ctx);
        self.image_dialogs(ctx);
        let mut show = self.show_options;
        base_ui::editor::view_options_window(self, ctx, &mut show);
        self.clip_dialogs(ctx);
        self.online_clipart_window(ctx);
        self.layer_presets_window(ctx);
        self.control_devices_windows(ctx);
        self.refresh_gcode_text(ctx);
        self.closing_text_dialog(ctx);
        self.plugin_windows(ctx);
        tools_ui::tools_window(ctx, &mut self.tools_win, &mut self.tools);
        base_ui::knives_ui::knives_window(ctx, &mut self.knives_win, &mut self.knives);
        self.device_window(ctx);
        self.add_device_window(ctx);
        self.machine_windows(ctx);
        self.camera_window(ctx);
        self.shared_windows(ctx);
        self.setup_window(ctx);
        self.sides_save_window(ctx);
        self.drawing_window(ctx);
        self.preview_window(ctx);
        self.show_options = show;
        self.update.tick(ctx, &update_glue::CONFIG);
        base_ui::alert_ui::window(ctx, &mut self.machine);
        self.program_options_window(ctx);
        // Objects beside the work area: told when the preview or the G-code opens, asked about before a job starts.
        if let Some(from) = base_ui::area_note::show(ctx, &mut self.ed.outside_quiet) {
            if self.can_start() {
                self.start_job_go(from);
            }
        }
        if self.show_project_info {
            let info = base_ui::authorship_ui::Info { path: self.path.as_deref(), authorship: &self.kept.authorship };
            base_ui::authorship_ui::window(ctx, &mut self.show_project_info, &info);
        }
        let about = AboutInfo {
            title: "About MillCreator",
            name: "MillCreator",
            version: VERSION,
            lines: vec!["Open-source CNC mill design and preparation software: layers, bits, toolpaths, 3D view and G-code.".into(), "Written in Rust with egui.".into()],
            url: "https://github.com/michalsarna/MillCreator",
            site: "https://michalsarna.github.io/creatorapps/",
            licence: "MIT OR Apache-2.0",
            credits: include_str!("../../../CREDITS.md"),
        };
        base_ui::dialogs::about_window(ctx, &mut self.show_about, &about, self.logo.as_ref());
    }

    /// The recordings of the cameras. One goes on when no view shows its camera (`drawn_last`: a view showed the one in use).
    fn rigs_tick(&mut self, ctx: &egui::Context, drawn_last: bool) {
        // Every camera records on its own; the one of the view gets its pictures from the view, the others read their own.
        self.rigs.lift_mode = true;
        self.rigs.sync(&self.device.cameras, self.path.as_deref());
        let view = self.device.camera().map(|_| self.device.active_camera);
        self.rigs.pump(ctx, &self.device.cameras, view, std::time::Instant::now());
        if self.rigs.reading() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if !drawn_last && view.is_some_and(|i| self.rigs.active(i)) {
            self.camera_pump(ctx);
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// Before every frame, and instead of it while the window is not drawn (the screen is off, the window is minimised or covered):
    /// the machine, the recordings, the web page and the saving go on then. Nothing may be shown here.
    pub(crate) fn unseen_tick(&mut self, ctx: &egui::Context) {
        let busy = self.machine.connected || self.web.on || self.saver.busy() || self.rigs.recorders().iter().any(|r| r.active());
        if !self.unseen.logic(ctx, busy) {
            return;
        }
        self.web_tick(ctx);
        // The web page shows the camera while the view is open.
        let shown = self.web.on && self.cam.is_some();
        self.rigs_tick(ctx, shown);
        if shown {
            self.camera_pump(ctx);
        }
        for s in self.saver.poll(ctx) {
            self.save_done(s);
        }
        self.autosave_tick(ctx, false);
        self.sync_picture_layers();
        self.poll_machine();
        self.poll_duet(ctx);
        if self.close_requested_tick(ctx) {
            base_ui::unseen::stay_and_ask(ctx);
        }
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        self.unseen.drawn();
        let drawn_last = self.drop_idle_camera();
        let ctx = ui.ctx().clone();
        self.web_tick(&ctx);
        // Before the editor: a key of the control device is not also a key of the editor.
        self.control_devices_frame(&ctx);
        self.rigs_tick(&ctx, drawn_last);
        self.saves_tick(&ctx);
        self.autosave_tick(&ctx, false);
        self.sync_picture_layers();
        self.poll_machine();
        self.poll_duet(&ctx);
        if self.machine.wants_repaint() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        #[cfg(target_os = "macos")]
        self.native_menu_frame(&ctx);
        self.title_bar(ui);
        base_ui::window::window_edges(&ctx);
        #[cfg(target_os = "macos")]
        base_ui::window::window_edge_drag(&ctx);
        self.handle_drops(&ctx);
        self.close_requested_tick(&ctx);
        if self.screen == Screen::Start {
            // A G-code file opened from the start screen takes the whole window; closing it returns here.
            if self.gcode_view.is_some() {
                egui::CentralPanel::no_frame().show(ui, |ui| {
                    self.gcode_view_panel(ui);
                });
            } else {
                self.start_screen(ui);
            }
            self.dialogs(&ctx);
            return;
        }
        base_ui::editor::hold_space(self, &ctx);
        self.shortcuts(&ctx);
        let chrome = egui::Frame::new().fill(theme::panel()).stroke(egui::Stroke::new(1.0, theme::border())).inner_margin(egui::Margin::symmetric(8, 4));
        #[cfg(target_os = "macos")]
        let in_window_menu = self.native_menu.is_none();
        #[cfg(not(target_os = "macos"))]
        let in_window_menu = true;
        if in_window_menu {
            egui::Panel::top("menu").frame(chrome).show(ui, |ui| base_ui::menu::menu_bar(self, ui));
        }
        egui::Panel::top("controls").frame(chrome).exact_size(36.0).show(ui, |ui| self.control_bar(ui));
        egui::Panel::bottom("status").frame(chrome).exact_size(26.0).show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("tools").frame(chrome).exact_size(52.0).resizable(false).show(ui, |ui| base_ui::editor::tool_palette(self, ui));
        let side = if self.tabs.collapsed {
            egui::Panel::right("side_strip").frame(chrome.inner_margin(egui::Margin::same(3))).exact_size(base_ui::side_tabs::STRIP_W).resizable(false).show(ui, |ui| self.side_strip(ui))
        } else {
            egui::Panel::right("side").frame(chrome.inner_margin(egui::Margin::same(8))).default_size(410.0).resizable(!base_ui::window::pointer_over_window(ui.ctx())).show(ui, |ui| self.side_panel(ui))
        };
        base_ui::widgets::panel_edge_highlight(ui.ctx(), side.response.rect, base_ui::widgets::Edge::Left);
        egui::Panel::right("arrange_bar").frame(chrome.inner_margin(egui::Margin::symmetric(2, 4))).exact_size(40.0).resizable(false).show(ui, |ui| base_ui::editor::arrange_bar(self, ui));
        egui::Panel::bottom("layer_bar").frame(chrome).exact_size(36.0).show(ui, |ui| base_ui::layer_bar::layer_bar(self, ui));
        egui::CentralPanel::no_frame().show(ui, |ui| self.central_panes(ui));
        self.dialogs(&ctx);
        self.pane_windows(&ctx);
    }
}

impl ClipHost for App {
    fn clip(&self) -> &ClipState {
        &self.clip
    }
    fn clip_mut(&mut self) -> &mut ClipState {
        &mut self.clip
    }
}

impl App {
    /// What goes on paper: the shapes and the look of their layers.
    fn print_source(&self) -> base_core::print::PrintSource<'_> {
        let layers: Vec<base_core::print::PrintLayer> = self.layers.iter().map(|l| base_core::print::PrintLayer { rgb: l.color, filled: matches!(l.op, layers::Operation::Pocket | layers::Operation::Face), visible: l.visible }).collect();
        let order = (0..layers.len()).collect();
        base_core::print::PrintSource { shapes: &self.scene.shapes, layers, order, work: self.work_size(), program: "MillCreator", device: &self.device.name }
    }

    /// The zip of diagnostics, from the Help menu and from the window of diagnostics.
    fn export_diagnostics(&mut self) {
        let info = base_ui::tools_ui::DiagInfo { title: "MillCreator", version: crate::VERSION, device: serde_json::to_string_pretty(&self.device).unwrap_or_default(), gcode: self.diag_gcode.as_deref() };
        if let Some(s) = base_ui::tools_ui::export_diagnostics(&self.machine, &self.device.control, &info) {
            self.status = s;
        }
    }

    /// The windows every program has: print, the quick guide, sharing the port.
    fn shared_windows(&mut self, ctx: &egui::Context) {
        let mut print = self.print.take();
        if print.is_some() {
            base_ui::print_ui::window(ctx, &mut print, &self.print_source());
        }
        self.print = print;
        let footer = tr("This guide is available in English and Polish; other languages show the English text.");
        base_ui::dialogs::guide_window(ctx, &mut self.show_guide, &mut self.guide_filter, &guide::sections(), &["Getting started", "Pierwsze kroki"], "https://github.com/michalsarna/MillCreator", footer);
        let ports: Vec<String> = self.machine.ports.iter().map(|p| p.name.clone()).collect();
        if base_ui::ser2net_ui::window(ctx, &mut self.ser2net, &ports) {
            self.machine.refresh_ports();
        }
    }
}

impl EditorHost for App {
    fn export_stem(&self) -> String {
        self.file_stem()
    }
    fn view_options_extra(&mut self, ui: &mut egui::Ui) {
        self.camera_mode_options(ui);
    }
    fn show_properties_tab(&mut self) {
        self.side_tab = SideTab::Properties;
    }
    fn panes_mut(&mut self) -> Option<&mut base_ui::work_panes::Panes> {
        Some(&mut self.panes)
    }
    fn overlay_camera(&mut self) -> Option<&mut base_core::camimg::CameraSource> {
        let at = self.device.active_camera;
        self.device.camera()?;
        self.device.cameras.get_mut(at)
    }
    fn overlay_camera_changed(&mut self) {
        if let Some(slot) = self.active.and_then(|i| self.devices.get_mut(i)) {
            slot.cameras = self.device.cameras.clone();
        }
    }
    fn live_camera(&mut self, ctx: &egui::Context) -> Option<u64> {
        self.device.camera()?;
        self.cam_drawn = true;
        self.camera_pump(ctx);
        self.cam.as_ref().map(|f| f.frames)
    }
    fn camera_error(&self) -> String {
        self.cam.as_ref().map(|f| f.error.clone()).unwrap_or_default()
    }
    fn background_camera_image(&self) -> Option<(egui::ColorImage, String)> {
        let cam = self.device.camera()?;
        let (w, h, rgb) = self.cam.as_ref()?.last.as_ref()?;
        Some((egui::ColorImage::from_rgb([*w, *h], rgb), cam.name.clone()))
    }
    fn bone_radius_default(&self) -> f64 {
        // The radius of the bit of the layer that is being edited.
        self.layers.get(self.ed.active_layer).and_then(|l| l.tool.as_deref()).and_then(|id| self.tools.get(id)).map_or(1.5, |t| t.radius())
    }
    fn ed(&self) -> &EditorState {
        &self.ed
    }
    fn ed_mut(&mut self) -> &mut EditorState {
        &mut self.ed
    }
    fn scene(&self) -> &Scene {
        &self.scene
    }
    fn scene_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }
    /// Tests never read the clipboard of the system: there is one for the whole machine, and parallel tests that read it at once
    /// crash in AppKit.
    #[cfg(test)]
    fn clipboard_image(&self) -> Option<base_ui::clip_image::ClipImage> {
        None
    }
    fn ghost_shapes(&self) -> Vec<base_core::scene::Shape> {
        self.ghosts()
    }
    fn layer_visible(&self, layer: usize) -> bool {
        self.layers.get(layer).is_none_or(|l| l.visible)
    }
    fn checkpoint(&mut self) {
        self.wcs_undo = None;
        let before = self.scene.clone();
        self.history.push(before);
    }
    fn touch(&mut self) {
        self.touch_rev();
    }
    fn undo(&mut self) {
        App::undo(self)
    }
    fn redo(&mut self) {
        App::redo(self)
    }
    fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }
    fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }
    fn drop_checkpoint(&mut self) {
        self.history.undo.pop();
    }
    fn open_shape_generators(&mut self) {
        self.plugins.gen_open = true;
    }
    fn open_online_clipart_search(&mut self, ctx: &egui::Context) {
        self.side_tab = SideTab::Clipart;
        base_ui::clipart_ui::ClipGallery::open_online_clipart(self, ctx);
    }
    fn say(&mut self, msg: String) {
        self.status = msg;
    }
    fn can_add_sheets(&self) -> bool {
        true
    }
    fn can_add_zones(&self) -> bool {
        true
    }
    fn add_zones(&mut self, zones: Vec<base_core::zones::Zone>) {
        let mut all = self.device.zones.clone();
        all.extend(zones);
        all.truncate(100);
        self.set_zones(all);
        self.side_tab = SideTab::Zones;
    }
    fn add_sheets(&mut self, sheets: Vec<Vec<base_core::scene::Shape>>) -> usize {
        self.open_sheets(sheets)
    }
    fn said(&self) -> &str {
        &self.status
    }
    fn work_size(&self) -> (f64, f64) {
        self.work_size_mm()
    }
    /// The rulers, the grid and X and Y count as the G-code does: from the zero of the machine, or of the project setup.
    fn work_axes(&self) -> base_ui::editor::WorkAxes {
        let d = self.device.with_stock(&self.stock);
        base_ui::editor::WorkAxes::from_machine(|p| crate::toolpath::machine_xy(&d, p.x, d.area.y - p.y))
    }
    /// The units of the program (Settings → Program options), or those of the device.
    fn units(&self) -> Units {
        self.ed.grid_prefs.display_units(self.device.units)
    }
    fn machine_units(&self) -> Units {
        self.device.units
    }
    /// A click on a face of a post or a block unfolded beside the shown one shows that face.
    fn click_empty(&mut self, p: base_core::geom::Pt) -> bool {
        let (Some(solid), Some(shown)) = (self.solid(), self.two.as_ref().map(|t| t.shown)) else { return false };
        match solid.face_at(shown, p).filter(|_| solid.count() > 2) {
            Some(j) => {
                self.show_face(j);
                true
            }
            None => false,
        }
    }
    fn workspace_fill(&self) -> egui::Color32 {
        self.ed.grid_prefs.workspace_fill()
    }
    fn bed_fill(&self) -> egui::Color32 {
        self.ed.grid_prefs.bed_fill(self.scheme.is_dark())
    }
    /// The colour of the layer; a layer that is not made (switched off for the output) is faded.
    fn shape_color(&self, layer: usize) -> Option<egui::Color32> {
        let c = self.layer_color(layer);
        let made = self.layers.get(layer).is_none_or(|l| l.enabled);
        self.layer_visible(layer).then(|| if made { c } else { base_ui::editor::faded_colour(c, self.bed_fill()) })
    }
    fn shape_dashed(&self, s: &base_core::scene::Shape) -> bool {
        crate::layers::is_boundary(&self.layers, s)
    }
    fn layer_color(&self, layer: usize) -> egui::Color32 {
        self.layers.get(layer).map_or(egui::Color32::from_rgb(0x20, 0x20, 0x30), |l| l.color32())
    }
    fn layer_count(&self) -> usize {
        self.layers.len()
    }
    fn layer_name(&self, layer: usize) -> String {
        self.layers.get(layer).map_or_else(|| format!("Layer {}", layer + 1), |l| l.name.clone())
    }
    /// The lines of a style trace are engraved: an empty layer that follows the line (Engrave), else any empty one.
    fn line_layer(&self, picture_layer: usize) -> usize {
        let empty = |l: usize| l != picture_layer && !self.scene.shapes.iter().any(|s| s.layer == l);
        let n = self.layers.len();
        (0..n).find(|&l| empty(l) && self.layers[l].op == layers::Operation::OnPath).or_else(|| (0..n).find(|&l| empty(l))).unwrap_or(picture_layer)
    }
    fn make_line_layer(&mut self, layer: usize) {
        if let Some(l) = self.layers.get_mut(layer) {
            l.op = layers::Operation::OnPath;
        }
    }
    fn paint_under_shapes(&mut self, v: &base_ui::editor::CanvasView) {
        self.paint_sides(v);
    }
    fn paint_over_shapes(&mut self, v: &base_ui::editor::CanvasView) {
        self.paint_toolpaths(v);
        self.paint_hand_tabs(v);
        self.paint_wcs_icon(v);
        if self.zones_visible {
            base_ui::zones_ui::paint(v.painter, &|p| self.w2s(v.origin, p), self.ed.view.zoom, &self.device.zones);
        }
        if let Some((p, bit)) = self.live_bit() {
            base_ui::live_tool::paint(v.painter, self.w2s(v.origin, p), bit);
        }
        let units = base_ui::editor::EditorHost::units(self);
        base_ui::rotary_ui::paint(v.painter, &|p| self.w2s(v.origin, p), v.bed, units, &self.device.rotary, self.device.area.y);
    }
    fn pointer_claimed(&mut self, resp: &egui::Response, origin: egui::Pos2, _press: Option<egui::Pos2>, hover: Option<egui::Pos2>) -> bool {
        self.boundary_pointer(resp, origin, hover) || self.wcs_pointer(resp, origin, hover) || self.hand_tabs_pointer(resp, origin, hover)
    }
}

impl MenuHost for App {
    type Act = Act;
    fn menus(&self) -> Menus<Act> {
        menus()
    }
    fn act_enabled(&self, a: Act) -> bool {
        // A drawing opened with the open password: nothing that adds to it or takes it out of the program as a drawing.
        if self.lock.locked() && matches!(a, Act::ExportSvg | Act::ExportCam | Act::ExportDrawing(_) | Act::ExportRelief | Act::ImportModel | Act::Print | Act::ImportSvg | Act::ImportAi | Act::ImportDxf | Act::ImportLightburn | Act::ImportUgsd | Act::ImportPlugin | Act::GenerateShape | Act::OnlineClipart) {
            return false;
        }
        match a {
            Act::Std(s) => self.screen == Screen::Editor && s.enabled(self),
            Act::Print | Act::SwitchDevice => self.screen == Screen::Editor,
            Act::Frame => self.screen == Screen::Editor && self.machine.connected && !self.machine.job_running(),
            Act::StartJob => self.screen == Screen::Editor && self.can_start(),
            Act::ToggleOverlay => self.ed.background.is_some(),
            Act::ToggleZones => !self.device.zones.is_empty(),
            Act::PreviewGcode | Act::LayerPresets | Act::TabsByHand | Act::AlignmentHoles | Act::SetOp(_) | Act::PickZero | Act::SavedPositions => self.screen == Screen::Editor,
            Act::FindCentre => self.screen == Screen::Editor && self.machine.connected && !self.machine.job_running() && !self.machine.center_running(),
            Act::Save | Act::SaveAs | Act::ProjectInfo | Act::Preview3d | Act::TechnicalDrawing | Act::ToggleDrawing | Act::TogglePreview | Act::ExportDrawing(_) | Act::ExportGcode | Act::ExportSvg | Act::ExportCam => self.screen == Screen::Editor,
            Act::ExportRelief => self.screen == Screen::Editor && self.relief_picture().is_some(),
            _ => true,
        }
    }
    fn act_checked(&self, a: Act) -> Option<bool> {
        match a {
            Act::Std(s) => s.checked(self),
            Act::ToggleOverlay => Some(self.ed.background.as_ref().is_some_and(|b| b.visible)),
            Act::ToggleZones => Some(self.zones_visible),
            Act::TabsByHand => Some(self.tab_edit),
            Act::ToggleDrawing => Some(self.drawing_open),
            Act::TogglePreview => Some(self.show_3d),
            Act::SetOp(o) => Some(self.layers.get(self.ed.active_layer).is_some_and(|l| l.op == o)),
            Act::SetLang(l) => Some(self.lang == l),
            Act::SetScheme(s) => Some(self.scheme == s),
            _ => None,
        }
    }
    fn act_icon(&self, a: Act) -> Option<&'static str> {
        act_icon(a)
    }
    fn recent_files(&self) -> Vec<PathBuf> {
        self.recent.clone()
    }
    fn open_recent_act(&self, i: usize) -> Option<Act> {
        (i < self.recent.len()).then_some(Act::OpenRecent(i as u8))
    }
    fn clear_recent_act(&self) -> Option<Act> {
        Some(Act::ClearRecent)
    }
    fn run_act(&mut self, ctx: &egui::Context, a: Act) {
        match a {
            Act::New => {
                if self.new_tab() {
                    self.open_start_setup();
                }
            }
            Act::ProjectSetup => self.open_setup(),
            Act::Open => self.open_dialog(),
            Act::Save => self.save(false),
            Act::SaveAs => self.save(true),
            Act::ProjectInfo => self.show_project_info = true,
            Act::ImportLightburn => self.import_lightburn_dialog(),
            Act::ImportSvg => self.import_drawing_dialog("SVG", &["svg"]),
            Act::ImportAi => self.import_drawing_dialog("Adobe Illustrator / PDF / EPS / VectorCraft", &["ai", "pdf", "eps", "vectorcraft"]),
            Act::ImportDxf => self.import_dxf_dialog(),
            Act::ImportUgsd => self.import_ugsd_dialog(),
            Act::ImportModel => self.import_model_dialog(),
            Act::ViewGcode => self.view_gcode_dialog(),
            Act::ImportPlugin => self.import_with_plugin_dialog(),
            Act::Plugins => self.plugins.open = true,
            Act::GenerateShape => self.plugins.gen_open = true,
            Act::OnlineClipart => self.open_online_clipart_search(ctx),
            Act::ToolLibrary => self.tools_win.open = true,
            Act::KnifeLibrary => self.knives_win.open = true,
            Act::DeviceSettings => self.open_device_settings(),
            Act::Firmware => self.fw_open = true,
            Act::ToolSensor => self.tls_ui.open = true,
            Act::ToggleZones => self.zones_visible = !self.zones_visible,
            Act::ZoneSettings => {
                self.open_device_settings();
                if let Some(e) = self.dev_edit.as_mut() {
                    e.page = device_ui::Page::Zones;
                }
            }
            Act::PreviewGcode => self.preview_gcode(),
            Act::LayerPresets => self.presets_ui.show(),
            Act::TabsByHand => {
                self.tab_edit = !self.tab_edit;
                self.side_tab = SideTab::Layers;
            }
            Act::AlignmentHoles => self.add_alignment_holes(),
            Act::SetOp(o) => {
                if let Some(l) = self.layers.get_mut(self.ed.active_layer) {
                    if l.op != o {
                        l.op = o;
                        self.touch();
                    }
                }
                self.side_tab = SideTab::Layers;
            }
            Act::PickZero => self.pick_origin = true,
            Act::FindCentre => {
                let control = self.device.control.clone();
                if let Err(e) = base_ui::control_ui::ControlTarget::center_hole(&mut self.machine, &control) {
                    self.status = e;
                }
            }
            Act::SavedPositions => self.side_tab = SideTab::Control,
            Act::Calibration => self.cal.open = true,
            Act::ControlDevices => self.control_devices.open = true,
            Act::ControlDeviceOfMachine => self.control_devices.choice_open = true,
            Act::Diagnostics => {
                self.diag_gcode = self.job_lines().map(|(l, _)| l.join("\n"));
                self.diag.open = true;
            }
            Act::StartFrom => {
                if let Some((lines, _)) = self.job_lines() {
                    self.start_lines = lines;
                    self.start_from.open = true;
                }
            }
            Act::CheckProgram => self.check_program(),
            Act::Preview3d => self.open_preview(),
            Act::TechnicalDrawing => self.drawing_open = true,
            Act::ToggleDrawing => self.drawing_open = !self.drawing_open,
            Act::TogglePreview => self.toggle_preview(ctx),
            Act::ExportDrawing(f) => {
                let sheet = self.drawing_sheet();
                self.export_drawing_as(&sheet, f);
            }
            Act::ExportGcode => self.export_gcode(),
            Act::ExportSvg => {
                let stem = self.file_stem();
                self.export_drawing_svg(&stem);
            }
            Act::ExportCam => {
                let stem = self.file_stem();
                self.export_drawing_cam(&stem);
            }
            Act::ExportRelief => self.export_relief(),
            Act::OpenRecent(i) => {
                if let Some(p) = self.recent.get(i as usize).cloned() {
                    self.open(p);
                }
            }
            Act::ClearRecent => self.recent.clear(),
            Act::Quit => self.request_close(ctx),
            Act::Std(s) => {
                if self.screen == Screen::Editor {
                    if !base_ui::menu::goes_to_text_field(ctx, s) {
                        s.run(self)
                    }
                }
            }
            Act::ViewOptions => self.show_options = true,
            Act::ProgramOptions => self.show_program_options = true,
            Act::CheckUpdates => self.update.start(ctx, &update_glue::CONFIG, true),
            Act::SetLang(l) => {
                self.lang = l;
                i18n::set_lang(l);
            }
            Act::SetScheme(s) => {
                self.scheme = s;
                theme::apply(ctx, s);
            }
            Act::DownloadBackup => self.download_backup(),
            Act::RestoreBackup => self.restore_backup_dialog(ctx),
            Act::OpenGithub => ctx.open_url(egui::OpenUrl::new_tab("https://github.com/michalsarna/MillCreator")),
            Act::About => self.show_about = true,
            Act::Print => self.print = Some(base_ui::print_ui::PrintDlg::open()),
            Act::QuickGuide => self.show_guide = true,
            Act::ExportDiagnostics => {
                self.diag_gcode = self.job_lines().map(|(l, _)| l.join("\n"));
                self.export_diagnostics();
            }
            Act::SwitchDevice => {
                self.start_sel = self.active.unwrap_or(0);
                self.confirm_delete = false;
                self.screen = Screen::Start;
            }
            Act::ShareSer2net => {
                self.machine.refresh_ports();
                let ports: Vec<String> = self.machine.ports.iter().map(|p| p.name.clone()).collect();
                let c = &self.device.connection;
                self.ser2net = Some(base_ui::ser2net_ui::Ser2NetDlg::open(&c.port, c.baud, c.tcp_port, &ports));
            }
            Act::Frame => self.frame_job(),
            Act::StartJob => self.start_job(),
            Act::ToggleOverlay => {
                if let Some(b) = self.ed.background.as_mut() {
                    b.visible = !b.visible;
                }
            }
        }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // What is being saved is written before the program goes.
        self.settle_saves();
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        // Called every half minute and when the program closes: a last chance to keep the work.
        self.autosave_tick(&egui::Context::default(), true);
        for (k, v) in self.settings_pairs() {
            storage.set_string(k, v);
        }
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.unseen_tick(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

/// Where this program keeps its data: the settings in its own folder, the gallery shared with the other programs
/// (see `base_core::paths`).
pub fn data_paths() -> &'static base_core::paths::DataPaths {
    static PATHS: std::sync::OnceLock<base_core::paths::DataPaths> = std::sync::OnceLock::new();
    PATHS.get_or_init(|| {
        if cfg!(test) {
            // Tests never touch the real folders.
            return base_core::paths::prepare_in(&std::env::temp_dir().join(format!("millcreator-test-data-{}", std::process::id())), "millcreator");
        }
        base_core::paths::prepare("millcreator")
    })
}

fn main() -> eframe::Result {
    // `--thumbnail <project> <picture> [size]`: the thumbnailer of the file browsers of Linux, without opening a window.
    if let Some(code) = base_core::thumbnail::cli(&std::env::args().collect::<Vec<_>>()) {
        std::process::exit(code);
    }
    // `--mcp`: the drawing tools for an AI assistant (Model Context Protocol on the standard input and output), no window and no machine.
    if let Some(code) = base_core::mcp::cli(&std::env::args().collect::<Vec<_>>(), "MillCreator", VERSION) {
        std::process::exit(code);
    }
    // Started again while it runs: the files go to the copy that runs, and this one ends.
    let Some(_only) = base_ui::one_copy::start("MillCreator", &data_paths().settings) else { return Ok(()) };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(format!("MillCreator {VERSION}"))
        .with_app_id("millcreator")
        .with_inner_size([1360.0, 860.0])
        .with_min_inner_size([900.0, 560.0])
        // The application draws its own flat, square frame, as LightCreator does.
        .with_decorations(false);
    if let Some(icon) = base_ui::start::window_icon(app_icon().1) {
        viewport = viewport.with_icon(icon);
    }
    let opts = eframe::NativeOptions { viewport, persistence_path: Some(data_paths().settings.clone()), ..Default::default() };
    let creator: eframe::AppCreator = Box::new(|cc| {
        #[cfg(target_os = "macos")]
        native_menu::set_dock_icon(app_icon().1);
        // The object of the 3D view may be drawn by the graphics card when the window is drawn with OpenGL (else the processor).
        base_ui::gl3d::offer(cc.gl.is_some());
        base_ui::lost_release::install(&cc.egui_ctx);
        let mut app = App::new(cc);
        // The project files: the files the system hands over, and this program as theirs the first time a version runs.
        base_ui::open_files::set_context(&cc.egui_ctx);
        if let Some(me) = base_core::programs::find("MillCreator") {
            base_ui::open_files::claim_once(&mut app.ed.grid_prefs.files_claimed, me, VERSION);
        }
        base_ui::gl3d::set_wanted(app.ed.grid_prefs.gpu_3d);
        if let Some(p) = std::env::args().nth(1) {
            app.open(p.into());
        }
        Ok(Box::new(app))
    });
    // macOS hands a project to open to the running program, not as an argument: the event loop is built here (as eframe builds
    // it), so that its delegate gets the method of the files before it runs (see `base_ui::open_files`).
    #[cfg(target_os = "macos")]
    {
        use winit::platform::run_on_demand::EventLoopExtRunOnDemand as _;
        let mut event_loop = winit::event_loop::EventLoop::<eframe::UserEvent>::with_user_event().build()?;
        base_ui::open_files::listen();
        let mut app = eframe::create_native("MillCreator", opts, creator, &event_loop);
        Ok(event_loop.run_app_on_demand(&mut app)?)
    }
    #[cfg(not(target_os = "macos"))]
    base_ui::window_start::run("MillCreator", opts, creator)
}

#[cfg(test)]
mod tests {
    /// Tests that save or look for the recovery file share one data folder: one at a time.
    static DATA: std::sync::Mutex<()> = std::sync::Mutex::new(());

    use super::*;

    #[test]
    fn a_picture_put_on_a_layer_switches_the_layer_to_the_picture_operation_once() {
        let mut a = app();
        a.layers[2].op = layers::Operation::Pocket;
        a.reset_picture_layers();
        let im = base_core::image::ImageData { name: "t".into(), px_w: 2, px_h: 2, gray: vec![0; 4], w: 10.0, h: 10.0, invert: false };
        let id = a.scene.add(2, base_core::scene::Kind::Image(im), base_core::geom::Xf::IDENTITY);
        a.sync_picture_layers();
        assert_eq!(a.layers[2].op, layers::Operation::Picture, "the layer switched");
        // The person chooses another operation: it stays so while the picture stays.
        a.layers[2].op = layers::Operation::OnPath;
        a.sync_picture_layers();
        assert_eq!(a.layers[2].op, layers::Operation::OnPath);
        // Without the picture, and then with it again, the layer switches again.
        a.scene.shapes.retain(|s| s.id != id);
        a.sync_picture_layers();
        let im = base_core::image::ImageData { name: "t".into(), px_w: 2, px_h: 2, gray: vec![0; 4], w: 10.0, h: 10.0, invert: false };
        a.scene.add(2, base_core::scene::Kind::Image(im), base_core::geom::Xf::IDENTITY);
        a.sync_picture_layers();
        assert_eq!(a.layers[2].op, layers::Operation::Picture);
        // A drawing that is opened keeps what its layers say.
        a.layers[2].op = layers::Operation::Pocket;
        a.reset_picture_layers();
        a.sync_picture_layers();
        assert_eq!(a.layers[2].op, layers::Operation::Pocket);
    }

    #[test]
    fn the_relief_of_a_picture_is_exported_as_a_closed_stl_model_only_when_there_is_one() {
        let mut a = app();
        assert!(a.relief_picture().is_none() && a.relief_model().is_none(), "nothing to export");
        let gray: Vec<u8> = (0..64).map(|i| ((i % 8) * 255 / 7) as u8).collect();
        let im = base_core::image::ImageData { name: "t".into(), px_w: 8, px_h: 8, gray, w: 30.0, h: 20.0, invert: false };
        let id = a.scene.add(3, base_core::scene::Kind::Image(im), base_core::geom::Xf::translate(10.0, 10.0));
        a.sync_picture_layers();
        assert_eq!(a.layers[3].op, layers::Operation::Picture);
        assert!(a.relief_picture().is_none(), "rows are not a relief");
        a.layers[3].picture = layers::PictureMethod::Relief;
        a.layers[3].step_over_pct = 20.0;
        assert_eq!(a.relief_picture().map(|s| s.id), Some(id));
        let stl = a.relief_model().expect("a model");
        let n = u32::from_le_bytes([stl[80], stl[81], stl[82], stl[83]]) as usize;
        assert!(n > 100 && stl.len() == 84 + 50 * n, "{n} triangles in {} bytes", stl.len());
        assert!(a.act_enabled(menu::Act::ExportRelief));
        a.layers[3].picture = layers::PictureMethod::Rows;
        assert!(!a.act_enabled(menu::Act::ExportRelief));
    }

    #[test]
    fn a_3d_model_is_imported_as_the_depth_map_of_a_relief_on_a_layer_that_cuts_it() {
        let mut a = app();
        // A wedge 20 x 10 mm that rises from 0 to 4 mm, as a binary STL.
        let tris: [[[f32; 3]; 3]; 2] = [[[0.0, 0.0, 0.0], [20.0, 0.0, 4.0], [20.0, 10.0, 4.0]], [[0.0, 0.0, 0.0], [20.0, 10.0, 4.0], [0.0, 10.0, 0.0]]];
        let mut bytes = vec![0u8; 80];
        bytes.extend(2u32.to_le_bytes());
        for t in tris {
            bytes.extend([0u8; 12]);
            for v in t {
                for x in v {
                    bytes.extend(x.to_le_bytes());
                }
            }
            bytes.extend([0u8; 2]);
        }
        let dir = std::env::temp_dir().join(format!("mill-model-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("wedge.stl");
        std::fs::write(&path, bytes).unwrap();
        a.import_model(path.clone());
        let image = a.scene.shapes.iter().find(|s| matches!(s.kind, Kind::Image(_))).expect("the depth map is on the page");
        let li = image.layer;
        assert_eq!((a.layers[li].op, a.layers[li].picture), (layers::Operation::Picture, layers::PictureMethod::Relief));
        assert!((a.layers[li].depth - 4.0).abs() < 1e-9, "as deep as the model is high: {}", a.layers[li].depth);
        assert!(a.status.contains("wedge.stl"), "{}", a.status);
        assert!(a.relief_model().is_some(), "and it can be cut and exported");
        // A second model goes to the same layer; a broken file is an error message and changes nothing.
        let n = a.scene.shapes.len();
        std::fs::write(&path, b"nonsense").unwrap();
        a.import_model(path);
        assert_eq!(a.scene.shapes.len(), n);
        assert!(a.status.contains("Could not import") || a.status.contains("Nie udało"), "{}", a.status);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Without the "links" feature of eframe, open_url silently does nothing: no link of the program (the download page of an
    /// update, the project page, the list of plugins) would open.
    #[test]
    fn eframe_has_the_links_feature_so_that_links_open() {
        let manifest = include_str!("../Cargo.toml");
        let eframe = manifest.lines().find(|l| l.starts_with("eframe")).unwrap();
        assert!(eframe.contains("\"links\""), "{eframe}");
    }
    use base_core::geom::Pt;

    const SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect x="10" y="10" width="40" height="20" stroke="#ff0000" fill="none"/><circle cx="70" cy="70" r="10"/></svg>"##;

    /// The same formats as in the other programs: an SVG joins the drawing on the layer of its colour, and the drawing goes out as HPGL.
    #[test]
    fn an_imported_svg_joins_the_drawing_and_the_formats_are_those_of_every_program() {
        let dir = std::env::temp_dir().join(format!("import-svg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("in.svg");
        std::fs::write(&file, br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect x="10" y="10" width="40" height="20" stroke="#ff0000" fill="none"/></svg>"##).unwrap();
        let mut a = app();
        a.scene.add(3, base_core::scene::Kind::Rect { w: 5.0, h: 5.0 }, base_core::geom::Xf::IDENTITY);
        a.import_drawing_path(file);
        assert_eq!(a.scene.shapes.len(), 2, "added, not a new drawing");
        assert_eq!(a.scene.shapes[1].layer, base_core::layers::nearest([255, 0, 0]));
        assert_eq!(a.ed.sel, vec![a.scene.shapes[1].id]);
        a.undo();
        assert_eq!(a.scene.shapes.len(), 1);
        assert!(base_core::export::hpgl(&a.scene, &[], 100.0).contains("SP4;"));
        let m = menu::menus();
        let labels = |title: &str| -> Vec<&str> {
            m[0].1.iter().find_map(|e| match e { base_ui::menu::Entry::Sub(t, inner) if *t == title => Some(inner), _ => None }).unwrap().iter().filter_map(|e| match e { base_ui::menu::Entry::Item(_, l, _) => Some(*l), _ => None }).collect()
        };
        for f in ["Import SVG…", "Import Adobe Illustrator / PDF / EPS / VectorCraft…", "Import DXF…", "Import LightBurn / MillMage project…", "Import UGS design…"] {
            assert!(labels("Import").contains(&f), "{f}");
        }
        for f in ["Export G-code…", "Export SVG…", "Export PLT / DXF…"] {
            assert!(labels("Export").contains(&f), "{f}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Files that LightBurn and MillMage write: opened or imported, each comes in (`tests/fixtures/interchange`, from baseCreator).
    #[test]
    fn files_of_lightburn_and_millmage_come_in_and_go_out() {
        let fx = |n: &str| PathBuf::from(format!("{}/tests/fixtures/interchange/{n}", env!("CARGO_MANIFEST_DIR")));
        let mut a = app();
        a.open(fx("zdjecie.svg"));
        assert_eq!(a.scene.shapes.len(), 1, "{}", a.status);
        assert!(a.scene.shapes[0].is_image(), "the picture of the SVG");
        for (f, n) in [("kwadrat.ai", 1), ("kwadrat-legacy.dxf", 1), ("kwadrat.mage", 1)] {
            let mut a = app();
            a.open(fx(f));
            assert_eq!(a.scene.shapes.iter().filter(|s| !s.is_image()).count(), n, "{f}: {}", a.status);
        }
        let mut a = app();
        a.import_drawing_path(fx("zdjecie.svg"));
        assert_eq!(a.scene.shapes.iter().filter(|s| s.is_image()).count(), 1, "imported, the picture comes too");
        let m = menu::menus();
        let export: Vec<&str> = m[0].1.iter().find_map(|e| match e { base_ui::menu::Entry::Sub(t, inner) if *t == "Export" => Some(inner), _ => None }).unwrap().iter().filter_map(|e| match e { base_ui::menu::Entry::Item(_, l, _) => Some(*l), _ => None }).collect();
        for f in ["Export DXF…", "Export DXF R12 (legacy)…", "Export Adobe Illustrator…", "Export LightBurn project…", "Export MillMage project…"] {
            assert!(export.contains(&f), "{f}");
        }
    }

    /// A device in inches gets its G-code in inches: G20, the lengths and the feeds divided by 25.4. The units of the program do not
    /// change the G-code.
    #[test]
    fn a_machine_in_inches_gets_g_code_in_inches_whatever_the_program_shows() {
        let mut a = app();
        crate::screenshots::demo_job(&mut a);
        let (mm, _) = a.gcode_text("job").expect("a program");
        assert!(mm.contains("G21") && !mm.contains("G20"));
        a.device.units = base_core::units::Units::Inch;
        a.ed.grid_prefs.units = Some(base_core::units::Units::Cm);
        let (inch, _) = a.gcode_text("job").expect("a program");
        assert!(inch.contains("G20") && !inch.lines().any(|l| l.split(';').next().unwrap_or("").split_whitespace().any(|w| w == "G21")), "{}", &inch[..400.min(inch.len())]);
        assert_eq!(inch, base_core::gcode_units::to_inches(&mm), "every length and feed in inches");
        assert_eq!(base_ui::editor::EditorHost::units(&a), base_core::units::Units::Cm, "the program shows centimetres");
        assert_eq!(base_ui::editor::EditorHost::machine_units(&a), base_core::units::Units::Inch);
    }

    pub(crate) fn app() -> App {
        let mut a = App::build(&egui::Context::default(), None, false);
        a.screen = Screen::Editor;
        a
    }


    #[test]
    fn a_drag_knife_layer_takes_a_knife_of_the_library_and_the_library_is_kept() {
        use egui_kittest::kittest::Queryable;
        let mut a = app();
        a.layers[0].op = crate::layers::Operation::DragKnife;
        a.ed.active_layer = 0;
        let mut h = egui_kittest::Harness::builder().with_accessibility_check(false).with_context_setup(|ctx| {
            base_ui::fonts::install(ctx);
            base_ui::icons::install(ctx);
        }).with_size([420.0, 1400.0]).build_ui_state(|ui, a: &mut App| a.layers_panel(ui), a);
        h.run_steps(2);
        h.get_by(|n| n.value().as_deref() == Some("45° blade")).click();
        h.run_steps(2);
        h.get_by_label("Drag knife in a holder of a CNC machine").click();
        h.run_steps(2);
        assert_eq!(h.state().layers[0].knife, base_core::knife_lib::KnifeLibrary::default().get("cnc-holder").unwrap().knife);
        h.get_by_label("Knife library…").click();
        h.run_steps(2);
        let mut a = h.into_state();
        assert!(a.knives_win.open);
        // A knife of one's own is saved with the settings and comes back.
        a.knives.add_copy(Some("std-60"), "Rubber");
        let text = a.knives.save_text();
        let mut back = base_core::knife_lib::KnifeLibrary::default();
        back.load_text(&text);
        assert_eq!(back.user[0].name, "Rubber");
    }

    #[test]
    fn the_background_picture_is_in_the_view_menu_and_can_be_the_picture_of_the_camera() {
        use base_ui::editor::{EditorBackground, EditorHost};
        use base_ui::menu::{MenuHost, StdAct};
        let mut a = app();
        let in_menu = menu::menus().iter().flat_map(|m| m.1.iter()).any(|e| matches!(e, base_ui::menu::Entry::Item(menu::Act::Std(StdAct::BackgroundPicture), ..)));
        assert!(in_menu, "View → Background picture…");
        let ctx = egui::Context::default();
        a.run_act(&ctx, menu::Act::Std(StdAct::BackgroundPicture));
        assert!(a.ed.show_background);
        // No camera, no picture of it.
        assert!(a.background_camera_image().is_none());
        a.device.cameras = vec![base_core::camimg::CameraSource::url("Top camera", "http://127.0.0.1:1/x.mjpg", 0)];
        a.device.active_camera = 0;
        let mut feed = device_ui::CamState::start(&ctx, a.device.camera().unwrap());
        feed.last = Some((8, 4, vec![200; 8 * 4 * 3]));
        a.cam = Some(feed);
        let (img, name) = a.background_camera_image().expect("the last frame");
        assert_eq!((img.width(), img.height(), name.as_str()), (8, 4, "Top camera"));
        a.set_background(&ctx, img, &name);
        assert_eq!(a.ed.background.as_ref().map(|b| b.size), Some((8, 4)));
    }

    #[test]
    fn the_recording_tab_is_there_for_an_old_order_of_tabs_and_has_a_panel_for_each_camera() {
        let tabs = base_ui::side_tabs::SideTabs::new(&SideTab::IDS, "control,properties,layers", false);
        assert!(tabs.order().contains(&"recording"), "a tab order saved before the tab existed gets it");
        assert_eq!(SideTab::from_id("recording"), Some(SideTab::Recording));
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.device.cameras = vec![base_core::camimg::CameraSource::url("Top camera", "http://127.0.0.1:1/a", 0), base_core::camimg::CameraSource::url("Side camera", "http://127.0.0.1:1/b", 0)];
        a.rigs.sync(&a.device.cameras, None);
        assert_eq!(a.rigs.rigs.len(), 2, "a recorder for each camera");
        let mut out = ctx.run_ui(Default::default(), |ui| a.recording_tab(ui));
        out.textures_delta.clear();
    }

    #[test]
    fn a_time_lapse_after_each_layer_takes_a_picture_when_the_lines_of_the_next_layer_begin() {
        use base_ui::camera_rec::{LapseMode, RecSettings};
        let dir = std::env::temp_dir().join(format!("mill-lapse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut a = app();
        a.rigs.sync(&[base_core::camimg::CameraSource::url("t", "http://127.0.0.1:1/x", 0)], None);
        *a.rigs.rec(0).unwrap() = base_ui::camera_rec::Recorder::new(RecSettings { dir: Some(dir.clone()), interval: 5.0, mode: LapseMode::PerLayer, format: Default::default() });
        let now = std::time::Instant::now();
        a.rigs.rec(0).unwrap().feed(now, 4, 2, vec![90; 24]);
        a.rigs.rec(0).unwrap().start_lapse(now);
        // A job of three layers: the marks are where the second and the third begin.
        let lines: Vec<String> = ["(MillCreator: t)", "G21", "(Layer: a)", "G1 X1", "G1 X2", "(Layer: b)", "G1 X3", "(Layer: c)", "G1 X4", "M30"].iter().map(|s| s.to_string()).collect();
        a.layer_watch.start(base_ui::link::layer_marks(&lines));
        let shots = |a: &App| a.rigs.get(0).unwrap().lapse_shots().unwrap();
        a.machine.progress = (4, 10);
        a.poll_machine();
        assert_eq!(shots(&a), 0, "the first layer is not done");
        a.machine.progress = (6, 10);
        a.poll_machine();
        assert_eq!(shots(&a), 1);
        a.machine.progress = (8, 10);
        a.poll_machine();
        assert_eq!(shots(&a), 2);
        // The end of the job is the end of the last layer; stopping a job does nothing more.
        for _ in 0..a.layer_watch.finished() {
            a.rigs.rec(0).unwrap().layer_done(now);
        }
        assert_eq!(shots(&a), 3);
        a.abort_job();
        a.machine.progress = (9, 10);
        a.poll_machine();
        assert_eq!(shots(&a), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_colours_of_the_workspace_and_of_the_work_area_follow_the_view_options_and_are_kept() {
        use base_ui::editor::EditorHost;
        let mut a = app();
        assert_eq!(a.workspace_fill(), theme::workspace());
        a.ed.grid_prefs.workspace_color = Some([10, 20, 30, 255]);
        a.ed.grid_prefs.bed_color = Some([200, 100, 50, 255]);
        assert_eq!(a.workspace_fill(), egui::Color32::from_rgb(10, 20, 30));
        assert_eq!(a.bed_fill(), egui::Color32::from_rgb(200, 100, 50));
        // They are in the saved settings (and in a backup), and come back.
        let pairs: std::collections::BTreeMap<String, String> = a.settings_pairs().into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        let mut b = app();
        b.apply_settings(&egui::Context::default(), &pairs);
        assert_eq!(b.ed.grid_prefs.workspace_color, Some([10, 20, 30, 255]));
        assert_eq!(b.ed.grid_prefs.bed_color, Some([200, 100, 50, 255]));
    }

    #[test]
    fn the_design_tools_are_in_the_menu_and_work_on_the_drawing_of_the_milling_program() {
        use base_core::scene::Kind;
        use base_ui::menu::{MenuHost, StdAct};
        let mut a = app();
        let acts: Vec<StdAct> = menu::menus().iter().flat_map(|m| m.1.iter()).filter_map(|e| if let base_ui::menu::Entry::Item(menu::Act::Std(s), ..) = e { Some(*s) } else { None }).collect();
        for s in [StdAct::GridArray, StdAct::CircleArray, StdAct::CopyAlongPath, StdAct::TextOnPath, StdAct::BendArc, StdAct::TrimByShape, StdAct::RemoveDuplicates, StdAct::BreakApart, StdAct::SimplifyShapes, StdAct::SerialText, StdAct::MakeCode, StdAct::NestShapes, StdAct::MeasureShapes] {
            assert!(acts.contains(&s), "{s:?} is in a menu");
        }
        // Two equal squares on a layer: the second one goes; the grid window opens from the menu.
        let r1 = a.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, base_core::geom::Xf::translate(10.0, 10.0));
        let r2 = a.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, base_core::geom::Xf::translate(10.0, 10.0));
        a.ed.sel = vec![r1, r2];
        let ctx = egui::Context::default();
        a.run_act(&ctx, menu::Act::Std(StdAct::RemoveDuplicates));
        assert_eq!(a.scene.shapes.len(), 1);
        a.run_act(&ctx, menu::Act::Std(StdAct::GridArray));
        assert_eq!(a.ed.design.open, Some(base_ui::editor::DesignCmd::Grid));
    }

    #[test]
    fn the_shape_operations_of_the_shared_editor_work_here_too() {
        use base_core::scene::Kind;
        use base_ui::editor::EditorShapeOps;
        use base_ui::menu::StdAct;
        let mut a = app();
        let r1 = a.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, base_core::geom::Xf::translate(10.0, 10.0));
        let r2 = a.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, base_core::geom::Xf::translate(20.0, 10.0));
        a.ed.sel = vec![r1, r2];
        a.bool_op(base_core::ops::BoolOp::Union);
        assert_eq!(a.scene.shapes.len(), 1, "two rectangles became one shape");
        assert!(matches!(a.scene.shapes[0].kind, Kind::Path(_)));
        // Offset keeps the original and adds a bigger outline.
        a.ed.sel = vec![a.scene.shapes[0].id];
        a.offset_selected(2.0, true);
        assert_eq!(a.scene.shapes.len(), 2);
        let width = |i: usize| { let b = a.scene.shapes[i].polys()[0].bounds().unwrap(); b.max.x - b.min.x };
        let (w0, w1) = (width(0), width(1));
        assert!(w1 > w0 + 3.0, "{w0} {w1}");
        // Rounding the corners of a rectangle gives curves, and a shape can be turned into curves.
        let r = a.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, base_core::geom::Xf::translate(100.0, 100.0));
        a.ed.sel = vec![r];
        a.round_corners(4.0);
        assert!(matches!(a.scene.shape(r).unwrap().kind, Kind::Bezier(_)));
        let e = a.scene.add(0, Kind::Ellipse { w: 10.0, h: 10.0 }, base_core::geom::Xf::translate(0.0, 0.0));
        a.ed.sel = vec![e];
        a.to_curves();
        assert!(matches!(a.scene.shape(e).unwrap().kind, Kind::Bezier(_)));
        // The windows open from the menu commands.
        StdAct::OffsetShape.run(&mut a);
        StdAct::RoundCorners.run(&mut a);
        assert!(a.ed.show_offset && a.ed.show_round);
    }

    /// A 4 x 4 picture (a black square on white) as a BMP file, made by hand.
    fn bmp(path: &std::path::Path) {
        let (w, h) = (4u32, 4u32);
        let row = (w * 3).div_ceil(4) * 4;
        let mut b: Vec<u8> = vec![b'B', b'M'];
        b.extend((54 + row * h).to_le_bytes());
        b.extend([0u8; 4]);
        b.extend(54u32.to_le_bytes());
        b.extend(40u32.to_le_bytes());
        b.extend(w.to_le_bytes());
        b.extend(h.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(24u16.to_le_bytes());
        b.extend([0u8; 24]);
        for y in 0..h {
            let mut line = vec![];
            for x in 0..w {
                let dark = (1..3).contains(&x) && (1..3).contains(&y);
                line.extend(if dark { [0u8, 0, 0] } else { [255u8, 255, 255] });
            }
            line.resize(row as usize, 0);
            b.extend(line);
        }
        std::fs::write(path, b).unwrap();
    }

    /// A style trace of a picture goes on the first empty layer that follows the line (Engrave), not on "Cut out", and is milled.
    #[test]
    fn a_style_trace_goes_on_the_engrave_layer_and_is_milled() {
        use base_ui::editor::{EditorStyleTrace, StyleDlg};
        let mut a = app();
        let gray = (0..40 * 30).map(|i| if (i % 40) < 20 { 30 } else { 255 }).collect();
        let im = base_core::image::ImageData { name: "half.png".into(), px_w: 40, px_h: 30, gray, w: 40.0, h: 30.0, invert: false };
        let id = a.scene.add(0, base_core::scene::Kind::Image(im.clone()), base_core::geom::Xf::translate(10.0, 10.0));
        a.ed.sel = vec![id];
        a.open_style_trace();
        let mut d: StyleDlg = a.ed.style_dlg.take().expect("the window opened");
        assert_eq!(a.layers[d.layer].op, layers::Operation::OnPath, "layer {} ({})", d.layer, a.layers[d.layer].name);
        d.params = base_core::style_trace::Style::Halftone.defaults();
        let out = base_core::style_trace::style_trace(&im, &d.params, &|| false);
        a.apply_style_trace(&d, &out);
        assert_eq!(a.scene.shapes.last().unwrap().layer, d.layer);
        let prog = toolpath::generate(&a.scene, &a.layers, &a.tools, &a.device, &a.stock);
        assert!(!prog.moves.is_empty(), "the circles are engraved");
        // Put on a layer the drawing already uses (the part on "Cut out"), the lines leave the operation of that layer alone.
        a.scene.add(0, base_core::scene::Kind::Rect { w: 20.0, h: 20.0 }, base_core::geom::Xf::translate(100.0, 10.0));
        let mut d2: StyleDlg = { a.ed.sel = vec![id]; a.open_style_trace(); a.ed.style_dlg.take().unwrap() };
        d2.layer = 0;
        a.apply_style_trace(&d2, &out);
        assert_eq!(a.layers[0].op, layers::Operation::ProfileOutside, "the cut-out layer is still cut out");
    }

    #[test]
    fn a_picture_opens_the_import_dialog_and_can_be_adjusted_and_traced_but_makes_no_toolpath() {
        use base_ui::editor::EditorImages;
        use base_ui::menu::StdAct;
        let dir = std::env::temp_dir().join(format!("mill-image-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("square.bmp");
        bmp(&file);
        let mut a = app();
        a.open(file.clone());
        assert!(a.ed.img_dlg.is_some(), "the picture is offered for import");
        // Without a picture on the page there is nothing to adjust or trace.
        assert!(!StdAct::AdjustImage.enabled(&a) && !StdAct::TraceImage.enabled(&a));
        // The picture on the page (what the Import button of the dialog does).
        let im = base_core::image::ImageData::from_bytes(&std::fs::read(&file).unwrap(), "square.bmp", 40.0).unwrap();
        a.ed.img_dlg = None;
        let id = a.scene.add(0, base_core::scene::Kind::Image(im), base_core::geom::Xf::translate(10.0, 10.0));
        a.ed.sel = vec![id];
        assert!(StdAct::AdjustImage.enabled(&a) && StdAct::TraceImage.enabled(&a));
        a.open_trace();
        assert!(a.ed.trace_dlg.is_some());
        a.open_adjust();
        assert!(a.ed.img_dlg.is_some());
        // A picture is for looking at and tracing: it is not machined.
        let _ = std::fs::remove_dir_all(&dir);
        let prog = toolpath::generate(&a.scene, &a.layers, &a.tools, &a.device, &a.stock);
        assert!(prog.moves.is_empty(), "no cutting for a picture: {} moves", prog.moves.len());
    }

    #[test]
    fn an_svg_becomes_one_shape_per_outline() {
        let scene = read_scene(SVG).unwrap();
        assert_eq!(scene.shapes.len(), 2);
        assert!(scene.shapes.iter().all(|s| s.bounds().is_some()));
    }

    #[test]
    fn nonsense_is_an_error_and_not_a_panic() {
        assert!(read_scene(b"not a picture").is_err());
        assert!(read_scene(b"%PDF-1.5 broken").is_err());
        assert!(read_scene(b"").is_err());
    }

    #[test]
    fn a_project_is_saved_and_opened_and_keeps_the_sections_of_other_programs() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("mc-project-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // A project made by a laser program: a drawing and a laser section.
        let mut p = Project::new(read_scene(SVG).unwrap());
        p.description = "from the laser".into();
        p.set_section("laser", &serde_json::json!({ "format": 1, "material": "Plywood" }));
        let file = dir.join("job.cre");
        std::fs::write(&file, p.to_json()).unwrap();
        let mut a = app();
        a.open(file.clone());
        assert_eq!((a.scene.shapes.len(), a.path.as_ref(), a.screen), (2, Some(&file), Screen::Editor));
        // Edit and save in place.
        a.scene.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::IDENTITY);
        a.save(false);
        a.settle_saves();
        let saved = Project::from_json(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(saved.scene.shapes.len(), 3);
        assert_eq!(saved.description, "from the laser");
        assert_eq!(saved.section::<serde_json::Value>("laser").unwrap().unwrap()["material"], "Plywood");
        // A new design starts without the sections of the other programs.
        a.new_design();
        assert_eq!(a.to_project().section_names(), vec!["mill"], "only its own part");
        // An SVG is opened without becoming the file that is saved over.
        let svg = dir.join("badge.svg");
        std::fs::write(&svg, SVG).unwrap();
        a.open(svg);
        assert!(a.path.is_none());
        std::fs::remove_dir_all(dir).ok();
    }

    /// A protected project: it asks for its password and opens with either; the open password keeps the drawing as it was and
    /// allows no export or copy, but G-code and the job; saving keeps the file protected with both passwords.
    #[test]
    fn a_protected_project_opens_with_its_passwords_and_the_open_one_cannot_edit() {
        use base_core::protect::{self, Access, Kdf, Protection};
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("millcreator-protected-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("secret.cre");
        let fast = Kdf { m_kib: 8 * 1024, t: 1, p: 1 };
        // Passwords made when the test runs (none written into the code).
        let (owner, open) = (format!("owner-{}", std::process::id()), format!("open-{}", std::process::id()));
        let prot = Protection::with_kdf(&owner, Some(&open), fast).unwrap();
        std::fs::write(&file, prot.seal(&Project::new(read_scene(SVG).unwrap()).to_json())).unwrap();
        let unlock = |a: &mut App, pw: &str| {
            a.open(file.clone());
            assert_eq!(a.unlock.len(), 1, "the password is asked for");
            let (json, p) = protect::open(&std::fs::read_to_string(&file).unwrap(), pw).unwrap();
            a.unlock.clear();
            a.unlocked = Some((file.clone(), json, p));
            a.open(file.clone());
        };
        let mut a = app();
        unlock(&mut a, &open);
        let shapes = a.scene.shapes.len();
        assert!(shapes > 0 && a.lock.locked() && a.ed.locked);
        assert!(!a.act_enabled(Act::ExportSvg) && !a.act_enabled(Act::Print) && !a.act_enabled(Act::ImportSvg) && !a.act_enabled(Act::ExportRelief));
        assert!(!a.act_enabled(Act::Std(base_ui::menu::StdAct::Copy)) && !a.act_enabled(Act::Std(base_ui::menu::StdAct::Duplicate)));
        assert!(a.act_enabled(Act::ExportGcode), "G-code stays allowed");
        a.scene.shapes.clear();
        assert!(a.lock.check(&mut a.scene));
        assert_eq!(a.scene.shapes.len(), shapes, "the drawing is put back");
        a.save(false);
        a.settle_saves();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(protect::is_sealed(&text));
        assert_eq!(protect::open(&text, &owner).unwrap().1.access, Access::Owner);
        assert_eq!(protect::open(&text, &open).unwrap().1.access, Access::Open);
        // The menu of the tab: the project information, and the owner password that unlocks everything (the same file, no reopening).
        let slot = a.slot;
        assert!(base_ui::work_panes::PaneHost::tab_protected(&a, base_ui::work_panes::Content::Doc(slot))); assert!(base_ui::work_panes::PaneHost::tab_locked(&a, base_ui::work_panes::Content::Doc(slot)));
        a.pane_event(base_ui::work_panes::PaneEvent::Menu(slot, base_ui::work_panes::TabCommand::Info));
        assert!(a.show_project_info);
        let mut f = a.lock.fields();
        f.unlock = open.clone();
        f.try_unlock = true;
        assert!(!base_ui::protect_ui::setup_unlock(&mut f, &mut a.lock) && a.lock.locked(), "the open password is not the owner's");
        f.unlock = owner.clone();
        f.try_unlock = true;
        assert!(base_ui::protect_ui::setup_unlock(&mut f, &mut a.lock) && !a.lock.locked());
        a.scene.shapes.clear();
        assert!(!a.lock.check(&mut a.scene), "everything is allowed now");
        let mut b = app();
        unlock(&mut b, &owner);
        assert!(!b.lock.locked() && !b.ed.locked && b.act_enabled(Act::ExportSvg));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A project of LightCreator waits for the window about the other program; the option off opens it at once, its own projects
    /// never ask, and recovered work passes.
    #[test]
    fn a_project_of_another_program_asks_first_and_opens_here_when_chosen() {
        use base_core::authorship::Signer;
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("millcreator-other-program-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let stamped = |file: &str, program: &str| {
            let path = dir.join(file);
            let mut p = Project::new(read_scene(SVG).unwrap());
            p.authorship.stamp(Signer { name: "Anna", email: "", other: "", program, version: "v1.2.3" }, 1_795_000_000, false);
            std::fs::write(&path, p.to_json()).unwrap();
            path
        };
        let foreign = stamped("foreign.cre", "LightCreator");
        let own = stamped("own.cre", "MillCreator");

        let mut a = app();
        a.open(foreign.clone());
        assert!(a.other_program.is_open());
        assert_eq!(a.path, None);
        let mut b = app();
        b.open(own.clone());
        assert!(!b.other_program.is_open());
        assert_eq!(b.path.as_deref(), Some(own.as_path()));
        let mut c = app();
        c.ed.grid_prefs.other_program_note = false;
        c.open(foreign.clone());
        assert_eq!(c.path.as_deref(), Some(foreign.as_path()));
        let mut d = app();
        d.other_program.pass(&foreign);
        d.open(foreign.clone());
        assert_eq!(d.path.as_deref(), Some(foreign.as_path()));
        std::fs::remove_dir_all(dir).ok();
    }

    /// A project made by someone else gets the person saving it as a contributor, once, with this program and its version.
    #[test]
    fn saving_a_project_of_someone_else_adds_a_contributor_once() {
        use base_core::authorship::Signer;
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("millcreator-authorship-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Project::new(read_scene(SVG).unwrap());
        p.authorship.stamp(Signer { name: "Anna", email: "", other: "", program: "LightCreator", version: "v0.9.9" }, 1_795_000_000, false);
        let file = dir.join("box.cre");
        std::fs::write(&file, p.to_json()).unwrap();
        base_ui::authorship_ui::init(&dir);
        base_ui::authorship_ui::set_name("Jan").unwrap();
        let mut a = app();
        // A project of LightCreator: opened here without the question about it.
        a.ed.grid_prefs.other_program_note = false;
        a.open(file.clone());
        assert!(a.act_enabled(Act::ProjectInfo));
        a.save(false);
        a.settle_saves();
        a.save(false);
        a.settle_saves();
        let back = Project::from_json(&std::fs::read_to_string(&file).unwrap()).unwrap().authorship;
        assert_eq!(back.creator.unwrap().name, "Anna");
        assert_eq!(back.contributors.len(), 1);
        assert_eq!((back.contributors[0].name.as_str(), back.contributors[0].program.as_str(), back.contributors[0].version.as_str()), ("Jan", "MillCreator", VERSION));
        assert_eq!(back.edits.len(), 2, "the edit of Anna and one for the two saves within a minute");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_dxf_drawing_is_imported_with_its_layers_on_the_free_layers_of_the_project() {
        let dir = std::env::temp_dir().join(format!("mc-dxf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("part.dxf");
        let dxf = "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nLINE\n8\nOUTLINE\n10\n0\n20\n0\n11\n40\n21\n0\n0\nLINE\n8\nOUTLINE\n10\n40\n20\n0\n11\n40\n21\n20\n0\nLINE\n8\nOUTLINE\n10\n40\n20\n20\n11\n0\n21\n20\n0\nLINE\n8\nOUTLINE\n10\n0\n20\n20\n11\n0\n21\n0\n0\nCIRCLE\n8\nHOLES\n10\n20\n20\n10\n40\n3\n0\nENDSEC\n0\nEOF\n";
        std::fs::write(&file, dxf).unwrap();
        let mut a = app();
        a.scene = Scene::default();
        // Layer 1 (the second) has a shape already: the DXF layers take the free ones, the first and the third.
        a.scene.add(1, Kind::Rect { w: 5.0, h: 5.0 }, base_core::geom::Xf::IDENTITY);
        a.open(file);
        let on = |l: usize| a.scene.shapes.iter().filter(|s| s.layer == l).count();
        assert_eq!((on(0), on(1), on(2)), (1, 1, 1), "{}", a.status);
        assert!(a.status.contains("Imported 2 shapes") && a.status.contains("OUTLINE → 1") && a.status.contains("HOLES → 3"), "{}", a.status);
        // The four lines are one closed path.
        let outline = a.scene.shapes.iter().find(|s| s.layer == 0).unwrap();
        assert!(matches!(&outline.kind, Kind::Bezier(cs) if cs.len() == 1 && cs[0].closed), "{:?}", outline.kind);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_lightburn_project_is_imported_into_the_drawing() {
        let dir = std::env::temp_dir().join(format!("mc-lb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("job.lbrn2");
        std::fs::write(&file, r#"<LightBurnProject><Shape Type="Rect" CutIndex="0" W="30" H="10" Cr="0"><XForm>1 0 0 1 50 20</XForm></Shape></LightBurnProject>"#).unwrap();
        let mut a = app();
        a.scene = read_scene(SVG).unwrap();
        let before = a.scene.shapes.len();
        let h = a.work_size().1;
        let recent = a.recent.clone();
        a.open(file);
        assert_eq!(a.scene.shapes.len(), before + 1, "added to the drawing");
        assert_eq!(a.ed.sel.len(), 1);
        assert_eq!(a.recent, recent, "an import is not a project to reopen");
        // LightBurn's centre is 20 mm above the bottom; here that is 20 mm above the bottom of the work area too.
        let b = a.scene.shapes.last().unwrap().bounds().unwrap();
        assert!((b.min.y - (h - 25.0)).abs() < 1e-9 && (b.min.x - 35.0).abs() < 1e-9, "{b:?}");
        assert!(a.status.starts_with("Imported"), "{}", a.status);
        // One undo takes the import back.
        let now = a.scene.clone();
        a.scene = a.history.back(&now).unwrap();
        assert_eq!(a.scene.shapes.len(), before);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_ugs_design_is_imported_with_its_cuts_on_free_layers_only() {
        let dir = std::env::temp_dir().join(format!("mc-ugsd-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("job.ugsd");
        std::fs::write(&file, r#"{"version":"1","entities":[{"type":"RECTANGLE","cutType":"POCKET","cutDepth":4,"feedRate":700,"spindleSpeed":100,"transform":{"m00":30,"m10":0,"m01":0,"m11":10,"m02":50,"m12":20}},{"type":"RECTANGLE","isHidden":true,"cutType":"OUTSIDE_PATH","cutDepth":6,"feedRate":500,"transform":{"m00":5,"m10":0,"m01":0,"m11":5,"m02":0,"m12":0}}]}"#).unwrap();
        let mut a = app();
        a.scene.add(1, base_core::scene::Kind::Rect { w: 5.0, h: 5.0 }, base_core::geom::Xf::IDENTITY);
        let own = a.layers[1].clone();
        let recent = a.recent.clone();
        a.open(file);
        assert_eq!(a.scene.shapes.len(), 3, "the hidden shape is drawn too");
        assert!(a.path.is_none());
        assert_eq!(a.recent, recent);
        // The pocket is the first way of cutting: layer 0 was free and takes it; layer 1 holds a shape and stays.
        assert_eq!((a.layers[0].op, a.layers[0].depth, a.layers[0].feed), (layers::Operation::Pocket, 4.0, 700.0));
        assert_eq!(a.layers[1], own);
        std::fs::remove_dir_all(dir).ok();
    }

    /// A folder of plugins with a small importer and a postprocessor, and a pack with a bit.
    fn scratch_plugins(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("mc-plugins-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let p = base.join("plugins/my-tools");
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("plugin.json"), r#"{"id":"my-tools","name":"My tools","importers":[{"id":"xy","name":"XY","extensions":["xy"],"script":"read.rhai"}],"postprocessors":[{"id":"n","name":"Numbers","script":"post.rhai"}],"data":[{"kind":"mill-tools","file":"tools.json"}]}"#).unwrap();
        std::fs::write(p.join("read.rhai"), "fn read(text, ctx) { [rect(5, 5, 10, 20), circle(30, 30, 4)] }").unwrap();
        std::fs::write(p.join("post.rhai"), r#"fn post(lines, ctx) { let out = []; let n = 1; for l in lines { out.push("N" + n + " " + l); n += 1; } out }"#).unwrap();
        let mut lib = Library::new();
        let t = tools::Tool::new("x", "Plugin bit 2.5 mm", tools::ToolKind::FlatEnd, tools::Dims { diameter: 2.5, ..tools::Dims::default() });
        lib.add(t).unwrap();
        std::fs::write(p.join("tools.json"), lib.export(None)).unwrap();
        base
    }

    #[test]
    fn a_plugin_reads_its_files_adds_its_bits_and_postprocesses_the_gcode() {
        let base = scratch_plugins("all");
        let mut a = app();
        a.plugins = base_ui::plugins_ui::PluginsUi::new("millcreator", &base);
        a.after_plugins_changed();
        a.after_plugins_changed();
        assert_eq!(a.tools.all().filter(|t| t.name == "Plugin bit 2.5 mm").count(), 1, "read once, not at every start");
        let file = base.join("shapes.xy");
        std::fs::write(&file, "anything").unwrap();
        a.scene = read_scene(SVG).unwrap();
        let before = a.scene.shapes.len();
        let recent = a.recent.clone();
        a.open(file);
        assert_eq!(a.scene.shapes.len(), before + 2, "{}", a.status);
        assert_eq!(a.recent, recent);
        a.plugins.posts = vec!["my-tools/n".into()];
        assert_eq!(a.postprocessed("G21\nM5\n".into()).unwrap(), "N1 G21\nN2 M5\n");
        a.plugins.posts.clear();
        assert_eq!(a.postprocessed("G21\n".into()).unwrap(), "G21\n");
        std::fs::remove_dir_all(base).ok();
    }

    #[test]
    fn a_plugin_with_a_postprocessor_has_a_tab_that_goes_when_the_plugin_does() {
        let base = scratch_plugins("tab");
        let mut a = app();
        a.plugins = base_ui::plugins_ui::PluginsUi::new("millcreator", &base);
        assert_eq!(a.extra_tabs(), ["plugin:my-tools"]);
        assert_eq!(a.tab_label("plugin:my-tools"), "My tools");
        a.pick_side_tab("plugin:my-tools");
        assert_eq!((a.side_tab, a.shown_tab_id()), (SideTab::Plugin, "plugin:my-tools"));
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| a.side_panel(ui));
        out.textures_delta.clear();
        assert_eq!(a.side_tab, SideTab::Plugin, "the tab is drawn");
        a.plugins.registry.set_enabled("my-tools", false).unwrap();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| a.side_panel(ui));
        out.textures_delta.clear();
        assert_eq!(a.side_tab, SideTab::Properties);
        std::fs::remove_dir_all(base).ok();
    }

    #[test]
    fn a_postprocessor_that_sends_controller_commands_saves_nothing() {
        let base = scratch_plugins("bad");
        std::fs::write(base.join("plugins/my-tools/post.rhai"), r#"fn post(lines, ctx) { ["$RST=*"] }"#).unwrap();
        let mut a = app();
        a.plugins = base_ui::plugins_ui::PluginsUi::new("millcreator", &base);
        a.plugins.posts = vec!["my-tools/n".into()];
        assert!(a.postprocessed("G21\n".into()).is_none());
        assert!(a.status.contains("nothing was saved"), "{}", a.status);
        std::fs::remove_dir_all(base).ok();
    }

    #[test]
    fn an_unnamed_project_is_kept_in_a_recovery_file_and_recovered_after_a_restart() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let base = &data_paths().base;
        base_core::autosave::clear(base, "millcreator");
        let mut a = app();
        a.scene = read_scene(SVG).unwrap();
        let n = a.scene.shapes.len();
        a.touch_rev();
        a.autosave_tick(&egui::Context::default(), true);
        a.settle_saves();
        assert_eq!(base_core::autosave::find(base, "millcreator").map(|f| f.shapes), Some(n), "kept while it has no name");
        // The program is started again: the start screen has the offer; Recover opens it as a project without a name.
        let mut b = App::build(&egui::Context::default(), None, false);
        assert_eq!(b.recovery.first().map(|f| f.shapes), Some(n));
        let recent = b.recent.clone();
        b.recovery_choice(base_ui::autosave_ui::Recovery::Recover);
        assert_eq!((b.scene.shapes.len(), b.screen), (n, Screen::Editor));
        assert!(b.path.is_none() && b.recent == recent);
        assert!(base_core::autosave::find(base, "millcreator").is_some(), "kept until it is saved");
        // Saved by hand: the recovery file is gone.
        b.autosave_saved_by_hand();
        assert!(base_core::autosave::find(base, "millcreator").is_none());
        // Discard removes it too.
        a.touch_rev();
        a.autosave_tick(&egui::Context::default(), true);
        a.settle_saves();
        let mut c = App::build(&egui::Context::default(), None, false);
        c.recovery_choice(base_ui::autosave_ui::Recovery::Discard);
        assert!(base_core::autosave::find(base, "millcreator").is_none() && c.recovery.is_empty());
        a_project_with_a_file_is_saved_to_it_and_not_to_the_recovery_file();
    }

    fn a_project_with_a_file_is_saved_to_it_and_not_to_the_recovery_file() {
        let dir = std::env::temp_dir().join(format!("millcreator-autosave-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("work.cre");
        base_core::autosave::clear(&data_paths().base, "millcreator");
        let mut a = app();
        a.scene = read_scene(SVG).unwrap();
        a.path = Some(file.clone());
        a.touch_rev();
        a.autosave_tick(&egui::Context::default(), true);
        a.settle_saves();
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!(Project::from_json(&text).unwrap().scene.shapes.len(), a.scene.shapes.len());
        assert!(base_core::autosave::find(&data_paths().base, "millcreator").is_none());
        // Nothing changed since: nothing is written again.
        std::fs::remove_file(&file).unwrap();
        a.autosave_tick(&egui::Context::default(), true);
        a.settle_saves();
        assert!(!file.exists());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_click_on_a_colour_of_the_bar_moves_the_selected_shapes_to_that_layer() {
        use base_ui::layer_bar::LayerBarHost;
        let mut a = app();
        let first = a.scene.add(0, base_core::scene::Kind::Rect { w: 5.0, h: 5.0 }, base_core::geom::Xf::IDENTITY);
        let second = a.scene.add(0, base_core::scene::Kind::Rect { w: 5.0, h: 5.0 }, base_core::geom::Xf::translate(20.0, 0.0));
        let locked = a.scene.add(0, base_core::scene::Kind::Rect { w: 5.0, h: 5.0 }, base_core::geom::Xf::translate(40.0, 0.0));
        a.scene.shape_mut(locked).unwrap().locked = true;
        // Nothing selected: the layer only becomes the one new shapes go to.
        a.click_layer(7);
        assert_eq!(a.ed.active_layer, 7);
        assert!(a.scene.shapes.iter().all(|s| s.layer == 0));
        // With a selection the shapes move (not the locked one), and one undo takes it back.
        a.ed.sel = vec![first, second, locked];
        a.click_layer(60);
        let layer_of = |a: &App, id| a.scene.shape(id).unwrap().layer;
        assert_eq!((layer_of(&a, first), layer_of(&a, second), layer_of(&a, locked)), (60, 60, 0));
        assert_eq!(a.layer_total(), 64);
        let now = a.scene.clone();
        a.scene = a.history.back(&now).unwrap();
        assert_eq!(layer_of(&a, first), 0);
    }

    #[test]
    fn the_look_for_updates_switch_is_on_by_default_and_is_remembered() {
        let a = app();
        assert!(a.check_updates);
        let on = a.settings_pairs().into_iter().find(|(k, _)| *k == "check_updates").map(|(_, v)| v);
        assert_eq!(on.as_deref(), Some("1"));
        assert_eq!(update_glue::CONFIG.repo, concat!("michalsarna/", "MillCreator"));
        assert!(base_ui::dialogs::is_newer("v99.0.0", update_glue::CONFIG.version) && !base_ui::dialogs::is_newer(update_glue::CONFIG.version, update_glue::CONFIG.version));
    }

    #[test]
    fn a_second_escape_within_half_a_second_selects_the_select_tool() {
        let mut a = app();
        a.ed.tool = Tool::Rect;
        a.note_escape(10.0);
        assert_eq!(a.ed.tool, Tool::Rect, "one Escape alone keeps the tool");
        a.note_escape(10.3);
        assert_eq!(a.ed.tool, Tool::Select);
        a.ed.tool = Tool::Star;
        a.note_escape(10.4);
        assert_eq!(a.ed.tool, Tool::Star, "the pair was used up");
        a.note_escape(11.5);
        assert_eq!(a.ed.tool, Tool::Star, "too late is a new first Escape");
    }

    #[test]
    fn the_spindle_speed_is_spread_over_the_range_of_the_controller() {
        let mut a = app();
        a.device.spindle.max_rpm = 24000.0;
        let lines = vec!["G21".to_string(), "M3 S12000".to_string(), "G1 X1".to_string()];
        // The range of the controller is not known: the speed is the S value.
        assert_eq!(a.scale_spindle(lines.clone()), lines);
        // $30 = 1000: half of the top speed is S500.
        a.machine.fw.values.insert(30, "1000".into());
        assert_eq!(a.scale_spindle(lines.clone()), vec!["G21", "M3 S500", "G1 X1"]);
        // $30 equal to the top speed: unchanged.
        a.machine.fw.values.insert(30, "24000".into());
        assert_eq!(a.scale_spindle(lines.clone()), lines);
    }

    #[test]
    fn a_broken_project_is_an_error_message_and_changes_nothing() {
        let dir = std::env::temp_dir().join(format!("mc-broken-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("broken.cre");
        std::fs::write(&file, "{ not json").unwrap();
        let mut a = app();
        a.scene = read_scene(SVG).unwrap();
        a.open(file);
        assert_eq!(a.scene.shapes.len(), 2);
        assert!(a.status.starts_with("Could not open"), "{}", a.status);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_gallery_picture_is_placed_and_undone() {
        let mut a = app();
        let (_, name, svg) = clipart_ui::BUILTIN_CLIPART[0];
        a.place_clip(svg, name);
        assert!(!a.scene.shapes.is_empty() && !a.ed.sel.is_empty());
        a.undo();
        assert!(a.scene.shapes.is_empty());
    }

    #[test]
    fn the_clipart_tab_draws() {
        let mut h = egui_kittest::Harness::builder().with_accessibility_check(false).with_context_setup(|ctx| {
            // The app was built on another context: this one needs the fonts and the icons (menu images) too.
            base_ui::fonts::install(ctx);
            base_ui::icons::install(ctx);
        }).with_size([1280.0, 800.0]).build_ui_state(
            |ui, a: &mut App| {
                a.screen = Screen::Editor;
                a.side_tab = SideTab::Clipart;
                a.draw(ui);
            },
            App::build(&egui::Context::default(), None, false),
        );
        h.run_steps(3);
    }

    #[test]
    fn the_description_tab_draws_the_text_of_the_project_and_it_is_saved() {
        let mut app = App::build(&egui::Context::default(), None, false);
        app.description = "Birch plywood 3 mm".into();
        let mut h = egui_kittest::Harness::builder().with_accessibility_check(false).with_context_setup(|ctx| {
            // The app was built on another context: this one needs the fonts and the icons (menu images) too.
            base_ui::fonts::install(ctx);
            base_ui::icons::install(ctx);
        }).with_size([1280.0, 800.0]).build_ui_state(
            |ui, a: &mut App| {
                a.screen = Screen::Editor;
                a.side_tab = SideTab::Description;
                a.draw(ui);
            },
            app,
        );
        h.run_steps(3);
        assert_eq!(h.state().description, "Birch plywood 3 mm");
        assert_eq!(h.state().to_project().description, "Birch plywood 3 mm");
    }

    #[test]
    fn a_nesting_opens_new_sheets_in_tabs_with_the_same_layers() {
        use base_core::scene::Kind;
        let mut a = app();
        a.layers[0].depth = 7.5;
        a.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, base_core::geom::Xf::IDENTITY);
        let mut other = base_core::scene::Scene::default();
        other.add(0, Kind::Rect { w: 20.0, h: 20.0 }, base_core::geom::Xf::IDENTITY);
        let n = a.open_sheets(vec![other.shapes.clone(), other.shapes.clone()]);
        assert_eq!(n, 2);
        assert_eq!(a.tab_count(), 3);
        assert_eq!(a.scene.shapes.len(), 1, "the first drawing is shown again");
        a.switch_to(1);
        assert_eq!(a.scene.shapes.len(), 1);
        assert_eq!(a.layers[0].depth, 7.5, "the same layers");
        assert!(a.is_dirty(), "a new sheet is not saved yet");
    }

    #[test]
    fn alignment_holes_lie_on_the_line_the_material_is_turned_over_round() {
        let mut a = app();
        a.stock.width = 200.0;
        a.stock.height = 100.0;
        a.add_alignment_holes();
        let holes: Vec<_> = a.scene.shapes.iter().filter_map(|s| s.bounds()).map(|b| b.center()).collect();
        assert_eq!(holes.len(), 2, "{}", a.status);
        assert!(holes.iter().all(|p| (p.x - 100.0).abs() < 1e-6), "{holes:?}");
        assert_eq!(a.scene.shapes[0].layer, a.layers.len() - 1, "on the last layer");
        let l = &a.layers[a.scene.shapes[0].layer];
        assert_eq!((l.op, l.side), (layers::Operation::Drill, layers::Side::Top));
        assert!(l.depth > a.stock.thickness);
    }

    #[test]
    fn the_job_options_are_in_the_control_tab_and_change_what_is_made() {
        use egui_kittest::kittest::Queryable;
        let mut app = App::build(&egui::Context::default(), None, false);
        for x in [100.0, 10.0] {
            app.scene.add(0, Kind::Rect { w: 30.0, h: 30.0 }, Xf::translate(x, 20.0));
        }
        app.touch_rev();
        let mut h = egui_kittest::Harness::builder().with_accessibility_check(false).with_context_setup(|ctx| {
            base_ui::fonts::install(ctx);
            base_ui::icons::install(ctx);
        }).with_size([420.0, 1000.0]).build_ui_state(
            |ui, a: &mut App| {
                a.screen = Screen::Editor;
                a.side_tab = SideTab::Control;
                a.draw(ui);
            },
            app,
        );
        h.run_steps(3);
        for w in ["One element at a time", "Selection only"] {
            assert!(h.query_by_label(w).is_some(), "{w} is in the Control tab");
        }
        let a = h.state_mut();
        let all = a.make_program().moves.len();
        let stamp = a.job_stamp();
        // Selection only: just the shape that is selected; nothing selected gives nothing, and says why.
        a.selection_only = true;
        assert_ne!(stamp, a.job_stamp(), "the program kept is made again");
        assert!(a.make_program().is_empty());
        assert_eq!(a.nothing_to_cut(), "There is nothing to cut: nothing is selected");
        a.ed.sel = vec![a.scene.shapes[0].id];
        let one = a.make_program().moves.len();
        assert!(one > 0 && one < all, "{one} of {all}");
        // Both together work as well, and the options are not part of the project.
        a.one_by_one = true;
        assert_eq!(a.make_program().moves.len(), one);
        assert!(!a.to_project().description.contains("one_by_one"));
    }

    #[test]
    fn folded_feeds_and_speeds_show_only_the_spindle_speed_and_the_cutting_speed() {
        use egui_kittest::kittest::Queryable;
        let app = App::build(&egui::Context::default(), None, false);
        let mut h = egui_kittest::Harness::builder().with_accessibility_check(false).with_context_setup(|ctx| {
            base_ui::fonts::install(ctx);
            base_ui::icons::install(ctx);
        }).with_size([460.0, 2400.0]).build_ui_state(
            |ui, a: &mut App| {
                a.screen = Screen::Editor;
                a.side_tab = SideTab::Layers;
                a.draw(ui);
            },
            app,
        );
        h.run_steps(3);
        assert!(h.query_by_label("Plunge feed").is_some(), "open: every row");
        let y = |h: &egui_kittest::Harness<'_, App>, l: &str| h.get_by_label(l).rect().top();
        assert!(y(&h, "Spindle speed") < y(&h, "Cutting speed (Vc)") && y(&h, "Cutting speed (Vc)") < y(&h, "Feed"), "the speeds come first, above the feeds");
        h.get_by_label("Feeds and speeds").click();
        h.run_steps(8);
        assert!(h.query_by_label("Plunge feed").is_none() && h.query_by_label("Feed per tooth (fz)").is_none(), "folded: the feeds are not shown");
        assert!(h.query_by_label("Spindle speed").is_some() && h.query_by_label("Cutting speed (Vc)").is_some(), "folded: the speeds are");
    }

    #[test]
    fn edits_can_be_undone_and_redone() {
        let mut a = app();
        a.scene = read_scene(SVG).unwrap();
        a.select_all();
        assert_eq!(a.ed.sel.len(), 2);
        a.delete_selection();
        assert!(a.scene.shapes.is_empty());
        a.undo();
        assert_eq!(a.scene.shapes.len(), 2);
        a.redo();
        assert!(a.scene.shapes.is_empty());
        a.undo();
        // A shape that the undo took away is no longer selected.
        a.ed.sel = vec![999];
        a.forget_missing();
        assert!(a.ed.sel.is_empty());
    }

    #[test]
    fn the_editor_draws_in_the_window_for_every_tool() {
        let mut a = app();
        a.scene = read_scene(SVG).unwrap();
        a.ed.sel = vec![1];
        let ctx = egui::Context::default();
        for (tool, _, _) in Tool::ALL {
            a.ed.tool = tool;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| a.canvas(ui));
            });
            out.textures_delta.clear();
        }
        a.ed.pen_pts = vec![Pt::new(0.0, 0.0), Pt::new(10.0, 10.0)];
        a.finish_pen(false);
        assert_eq!(a.scene.shapes.len(), 3);
        assert!(!a.history.undo.is_empty(), "drawing is undoable");
    }

    #[test]
    fn every_pane_has_tabs_a_tab_goes_to_another_pane_and_nothing_is_opened_twice() {
        use base_ui::work_panes::{Content, PaneEvent};
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        drawn(&mut a, 1);
        let first = a.slot;
        a.new_tab();
        drawn(&mut a, 2);
        let second = a.slot;
        assert_ne!(first, second);
        let ctx = egui::Context::default();
        let frame = |a: &mut App| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
            });
            out.textures_delta.clear();
        };
        frame(&mut a);
        assert_eq!(a.panes.layout(), vec![vec![Content::Doc(first), Content::Doc(second)]], "one pane with a tab for every drawing");
        assert_eq!(a.panes.panes[0].shown(), Some(Content::Doc(second)), "the active drawing's tab is shown");
        // Another tab to another pane; the layout is saved with the settings.
        assert!(a.panes.move_to(Content::Doc(first), 1, None));
        frame(&mut a);
        let saved = a.settings_pairs().into_iter().find(|(k, _)| *k == "panes").unwrap().1;
        assert_eq!(base_ui::work_panes::Panes::from_json(&saved).layout(), vec![vec![Content::Doc(second)], vec![Content::Doc(first)]]);
        // A click on the other drawing makes it the active one, and its tab is shown in its pane.
        a.pane_event(PaneEvent::Activate(first));
        assert_eq!(a.slot, first);
        frame(&mut a);
        assert_eq!(a.panes.panes[1].shown(), Some(Content::Doc(first)));
        // The preview and the camera are tabs too, once each.
        a.show_3d = true;
        frame(&mut a);
        assert_eq!(a.panes.tabs().iter().filter(|c| **c == Content::Preview).count(), 1);
        a.open_preview();
        frame(&mut a);
        assert_eq!(a.panes.tabs().iter().filter(|c| **c == Content::Preview).count(), 1, "opening it again does not make a second one");
        assert!(a.tab_title_of(Content::Preview).contains(": "), "the title has the name of the project: {}", a.tab_title_of(Content::Preview));
        // The last tab of a pane closed closes the pane.
        a.pane_event(PaneEvent::Close(Content::Preview));
        frame(&mut a);
        assert!(!a.panes.has(Content::Preview));
        // Opened again it comes back to the pane it was closed in, also when that pane went away with it.
        a.show_3d = true;
        frame(&mut a);
        assert!(a.panes.move_to(Content::Preview, 2, None));
        a.pane_event(PaneEvent::Close(Content::Preview));
        frame(&mut a);
        assert_eq!(a.panes.layout().len(), 2);
        a.show_3d = true;
        frame(&mut a);
        assert_eq!(a.panes.layout()[2], [Content::Preview]);
        a.pane_event(PaneEvent::Close(Content::Preview));
        frame(&mut a);
        a.pane_event(PaneEvent::Close(Content::Doc(second)));
        a.close_shown_tab_for_test(second);
        frame(&mut a);
        assert_eq!(a.panes.layout().len(), 1, "the pane without tabs is gone");
    }

    #[test]
    fn the_lines_the_machine_answered_with_an_error_are_red_in_the_g_code_tab() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        drawn(&mut a, 1);
        a.preview_gcode();
        // The job as it is sent: the text without its comments; the machine answered its first cut with error:20.
        let sent = base_ui::link::clean_gcode(&a.gcode_texts[0].text);
        let j = sent.iter().position(|l| l.starts_with("G1")).unwrap();
        a.machine.job_errors.start(&sent, true);
        a.machine.job_errors.error(j, 20);
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
        });
        out.textures_delta.clear();
        let line = a.gcode_texts[0].text.lines().position(|l| base_ui::link::clean_gcode(l).first() == Some(&sent[j])).unwrap();
        assert_eq!(a.gcode_texts[0].errors(), &[(line, 20)]);
    }

    #[test]
    fn the_g_code_text_of_a_project_is_one_tab_that_asks_before_it_is_closed_with_edits() {
        use base_ui::work_panes::{Content, PaneEvent};
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        drawn(&mut a, 1);
        let slot = a.slot;
        a.preview_gcode();
        assert_eq!(a.gcode_texts.len(), 1);
        assert!(a.gcode_texts[0].name.ends_with(".nc") && a.gcode_texts[0].text.contains("M30"), "{}", a.gcode_texts[0].name);
        // The first line has the name of the project, as the exported file has (not the name of the file).
        let first = a.gcode_texts[0].text.lines().next().unwrap_or_default().to_string();
        assert!(first.starts_with("; MillCreator: ") && !first.contains(".nc"), "{first}");
        // A second press does not make a second tab; an untouched text is made again.
        a.preview_gcode();
        assert_eq!(a.gcode_texts.len(), 1);
        let ctx = egui::Context::default();
        let frame = |a: &mut App| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
            });
            out.textures_delta.clear();
        };
        frame(&mut a);
        assert!(a.panes.has(Content::GcodeText(slot)));
        // "Preview G-code: <file>" in whatever language another test has set meanwhile (the language is one for the whole program).
        let title = a.tab_title_of(Content::GcodeText(slot));
        assert!(title.ends_with(&format!(": {}", a.gcode_texts[0].name)), "{title}");
        // Edited by hand: the tab is marked, a second press keeps the edits and closing asks.
        a.gcode_texts[0].text.push_str("(by hand)\n");
        assert!(a.tab_dirty_of(Content::GcodeText(slot)));
        a.preview_gcode();
        assert!(a.gcode_texts[0].text.contains("(by hand)"), "the edits are not thrown away by pressing the button again");
        a.pane_event(PaneEvent::Close(Content::GcodeText(slot)));
        assert_eq!(a.closing_text, Some(slot), "closing a text with edits asks first");
        assert_eq!(a.gcode_texts.len(), 1);
        // Without edits the tab closes at once.
        a.closing_text = None;
        a.gcode_texts[0].replace("G21\nM30\n".to_string());
        a.pane_event(PaneEvent::Close(Content::GcodeText(slot)));
        assert!(a.gcode_texts.is_empty() && a.closing_text.is_none());
        frame(&mut a);
        assert!(!a.panes.has(Content::GcodeText(slot)));
    }

    #[test]
    fn the_text_tool_places_a_text_that_goes_into_the_g_code() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        a.new_design();
        a.side_tab = SideTab::Layers;
        a.place_text(base_core::geom::Pt { x: 20.0, y: 30.0 });
        assert_eq!(a.side_tab, SideTab::Properties, "the font is chosen there");
        assert!(a.ed.focus_text);
        let id = a.ed.sel[0];
        let Kind::Text(t) = &mut a.scene.shape_mut(id).unwrap().kind else { panic!("a text") };
        assert!(t.text.is_empty(), "nothing is written in it yet");
        t.text = "Text".into();
        a.touch_rev();
        a.preview_gcode();
        a.refresh_gcode_text_after(std::time::Duration::ZERO);
        assert!(a.gcode_texts[0].text.lines().filter(|l| l.starts_with("G1")).count() > 10, "{}", a.gcode_texts[0].text);
    }

    #[test]
    fn the_g_code_text_follows_the_project_until_it_is_edited() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        drawn(&mut a, 1);
        a.preview_gcode();
        a.refresh_gcode_text_after(std::time::Duration::ZERO);
        assert!(!a.gcode_texts[0].text.contains("fresh note"));
        // A note of the project, a G-code setting of the device: the text is made again by itself.
        a.description = "fresh note".into();
        a.refresh_gcode_text_after(std::time::Duration::ZERO);
        assert!(a.gcode_texts[0].text.contains("; Note: fresh note"), "{}", a.gcode_texts[0].text);
        a.device.gcode.flavour.remove_comments = true;
        a.refresh_gcode_text_after(std::time::Duration::ZERO);
        assert!(!a.gcode_texts[0].text.contains("fresh note"), "the comments are gone");
        // Edited by hand: nothing is thrown away, whatever changes.
        a.gcode_texts[0].text.push_str("(by hand)\n");
        a.description = "another".into();
        a.refresh_gcode_text_after(std::time::Duration::ZERO);
        assert!(a.gcode_texts[0].text.contains("(by hand)"));
    }

    /// The keys shown in the menus work in the window menu bar too: Ctrl+L locks (it did nothing before), Ctrl+Shift+L unlocks and
    /// Ctrl+Shift+G ungroups (and does not export the G-code).
    #[test]
    fn the_keys_of_the_menus_run_their_commands_in_the_window() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        drawn(&mut a, 2);
        let ctx = egui::Context::default();
        let press = |a: &mut App, key: egui::Key, modifiers: egui::Modifiers| {
            let ev = egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers };
            let mut out = ctx.run_ui(egui::RawInput { events: vec![ev], ..Default::default() }, |ui| a.shortcuts(ui.ctx()));
            out.textures_delta.clear();
        };
        let ids: Vec<_> = a.scene.shapes.iter().map(|s| s.id).collect();
        a.ed.sel = ids.clone();
        press(&mut a, egui::Key::L, egui::Modifiers::COMMAND);
        assert!(a.scene.shapes.iter().all(|s| s.locked), "Ctrl+L locks");
        press(&mut a, egui::Key::L, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT);
        assert!(a.scene.shapes.iter().all(|s| !s.locked), "Ctrl+Shift+L unlocks");
        a.ed.sel = ids;
        press(&mut a, egui::Key::G, egui::Modifiers::COMMAND);
        let grouped = a.scene.shapes.iter().filter_map(|s| s.group).count();
        assert_eq!(grouped, a.scene.shapes.len(), "Ctrl+G groups");
        press(&mut a, egui::Key::G, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT);
        assert!(a.scene.shapes.iter().all(|s| s.group.is_none()), "Ctrl+Shift+G ungroups");
    }

    fn drawn(a: &mut App, svg_times: usize) {
        for _ in 0..svg_times {
            let more = read_scene(SVG).unwrap();
            let last = layers::LAYER_COUNT - 1;
            a.scene.append(more, last);
        }
        a.touch_rev();
    }

    #[test]
    fn a_new_tab_is_a_new_drawing_and_each_tab_keeps_its_own() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        drawn(&mut a, 1);
        let one = a.scene.shapes.len();
        assert!(a.new_tab());
        assert_eq!(a.tab_count(), 2);
        assert_eq!(a.scene.shapes.len(), 0, "the new tab is empty");
        drawn(&mut a, 2);
        assert!(a.new_tab());
        drawn(&mut a, 3);
        a.switch_to(0);
        assert_eq!(a.scene.shapes.len(), one);
        a.switch_to(1);
        assert_eq!(a.scene.shapes.len(), 2 * one);
        a.switch_to(2);
        assert_eq!(a.scene.shapes.len(), 3 * one);
        assert_eq!(a.tabs_state.active, 2);
    }

    #[test]
    fn there_are_at_most_ten_tabs() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        for _ in 1..doc_tabs_max() {
            assert!(a.new_tab());
        }
        assert_eq!(a.tab_count(), doc_tabs_max());
        assert!(!a.new_tab(), "the eleventh is refused");
        assert_eq!(a.tab_count(), doc_tabs_max());
        assert!(a.status.contains("10"), "{}", a.status);
    }

    fn doc_tabs_max() -> usize {
        base_ui::doc_tabs::MAX_TABS
    }

    #[test]
    fn what_was_made_for_one_tab_is_not_taken_for_another() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        drawn(&mut a, 1);
        a.new_tab();
        drawn(&mut a, 2);
        let r = a.rev;
        a.switch_to(0);
        assert!(a.prog.is_none(), "the toolpaths of the other tab are dropped");
        assert_ne!(a.rev, r, "the revision is a new number in every tab shown");
    }

    #[test]
    fn unsaved_work_is_per_tab_and_closing_asks_about_each() {
        use base_ui::doc_tabs::{quit_answer, quit_prepare, Answer, Quit, TabHost};
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        a.autosave_in_sync();
        assert!(!a.any_dirty(), "an empty drawing is nothing to save");
        drawn(&mut a, 1);
        a.new_tab();
        a.new_tab();
        drawn(&mut a, 2);
        a.switch_to(0);
        assert!(a.is_dirty() && a.any_dirty());
        assert!(a.tab_dirty(0) && !a.tab_dirty(1) && a.tab_dirty(2));
        let ctx = egui::Context::default();
        a.request_close(&ctx);
        assert!(a.quitting && !a.allow_close);
        assert_eq!(quit_prepare(&mut a), Quit::Asking);
        assert_eq!(a.tabs_state.active, 0);
        // Discard it: it is closed and the next one with work is shown.
        assert_eq!(quit_answer(&mut a, Answer::Discard), Quit::Asking);
        assert_eq!(a.tab_count(), 2);
        assert!(a.is_dirty());
        // Cancel: the program stays, and the tab keeps its work.
        assert_eq!(quit_answer(&mut a, Answer::Cancel), Quit::Stopped);
        assert_eq!(a.tab_count(), 2);
        assert!(a.any_dirty());
    }

    #[test]
    fn a_project_that_is_open_is_shown_not_opened_again() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        let dir = std::env::temp_dir().join(format!("millcreator-tabs-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mk = |n: &str| {
            let f = dir.join(n);
            let mut p = Project::new(read_scene(SVG).unwrap());
            p.description = n.into();
            std::fs::write(&f, p.to_json()).unwrap();
            f
        };
        let (f1, f2) = (mk("one.cre"), mk("two.cre"));
        a.open(f1.clone());
        assert_eq!(a.tab_count(), 1, "a blank tab is used for the first file");
        a.open(f2.clone());
        assert_eq!(a.tab_count(), 2);
        a.open(f1.clone());
        assert_eq!(a.tab_count(), 2, "one.cre is open already");
        assert_eq!(a.tabs_state.active, 0);
        assert_eq!(a.description, "one.cre");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_project_chosen_again_after_another_device_is_read_again_on_it_or_shown_with_its_changes() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        let dir = std::env::temp_dir().join(format!("millcreator-open-again-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("heart.cre");
        let write = |d: &str| {
            let mut p = Project::new(read_scene(SVG).unwrap());
            p.description = d.into();
            std::fs::write(&f, p.to_json()).unwrap();
        };
        write("first");
        let mut other = a.device.clone();
        other.name = "Other machine".into();
        a.devices = vec![a.device.clone(), other];
        a.start_sel = 0;
        a.screen = Screen::Start;
        a.open(f.clone());
        assert_eq!(a.screen, Screen::Editor);
        a.autosave_in_sync();
        // Machine › Change device…, another device, the same project from the list: it is read again, on that device.
        write("second");
        a.screen = Screen::Start;
        a.start_sel = 1;
        a.open(f.clone());
        assert_eq!(a.screen, Screen::Editor, "the start screen does not stay");
        assert_eq!(a.device.name, "Other machine");
        assert_eq!(a.description, "second", "read again from its file");
        assert_eq!(a.tab_count(), 1);
        // With unsaved changes: they stay, and the project is shown on the device chosen now.
        drawn(&mut a, 1);
        let shapes = a.scene.shapes.len();
        write("third");
        a.screen = Screen::Start;
        a.start_sel = 0;
        a.open(f.clone());
        assert_eq!(a.screen, Screen::Editor);
        assert_ne!(a.device.name, "Other machine");
        assert_eq!((a.description.as_str(), a.scene.shapes.len()), ("second", shapes), "the changes stay");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ctrl_digits_show_the_tabs_and_ctrl_w_closes_the_shown_one() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let mut a = app();
        a.new_tab();
        a.new_tab();
        assert_eq!((a.tab_count(), a.tabs_state.active), (3, 2));
        let ctx = egui::Context::default();
        let press = |a: &mut App, key: egui::Key| {
            let ev = egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND };
            let mut out = ctx.run_ui(egui::RawInput { events: vec![ev], ..Default::default() }, |ui| a.shortcuts(ui.ctx()));
            out.textures_delta.clear();
        };
        press(&mut a, egui::Key::Num1);
        assert_eq!(a.tabs_state.active, 0);
        press(&mut a, egui::Key::Num2);
        assert_eq!(a.tabs_state.active, 1);
        press(&mut a, egui::Key::Num9);
        assert_eq!(a.tabs_state.active, 1, "there is no ninth tab");
        press(&mut a, egui::Key::W);
        assert_eq!(a.tab_count(), 2, "Ctrl+W closes the shown tab (it has no unsaved work)");
        drawn(&mut a, 1);
        press(&mut a, egui::Key::W);
        assert!(a.tabs_state.closing && a.tab_count() == 2, "a tab with unsaved work is asked about first");
    }

    #[test]
    fn closing_the_last_tab_closes_the_program_and_leaves_nothing_to_recover() {
        use base_ui::doc_tabs::TabHost;
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let base = &data_paths().base;
        for s in 0..base_core::autosave::SLOTS {
            base_core::autosave::clear_slot(base, "millcreator", s);
        }
        let mut a = app();
        // Two tabs: closing the first leaves one, the program stays.
        a.new_tab();
        a.close_shown_tab();
        assert_eq!((a.tab_count(), a.close_program), (1, false));
        // The last tab holds work that was written to its recovery file; it is given up.
        drawn(&mut a, 1);
        let ctx = egui::Context::default();
        a.autosave_tick(&ctx, true);
        a.settle_saves();
        assert_eq!(base_core::autosave::find_all(base, "millcreator").len(), 1);
        a.discard_active();
        a.close_shown_tab();
        assert!(a.ask_quit && !a.close_program, "the last tab closed: the program asks whether to close");
        // Escape (or "Back to the start screen") keeps the program open on the start screen.
        a.screen = Screen::Editor;
        let mut raw = egui::RawInput::default();
        raw.events.push(egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() });
        let mut out = ctx.run_ui(raw, |ui| a.close_dialogs(ui.ctx()));
        out.textures_delta.clear();
        assert!(a.screen == Screen::Start && !a.ask_quit && !a.close_program);
        // "Close the program" closes it.
        a.close_program = true;
        // The program asks the window to close, and what it does on the way out saves nothing.
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| a.close_dialogs(ui.ctx()));
        out.textures_delta.clear();
        let closing = out.viewport_output.values().any(|v| v.commands.iter().any(|c| matches!(c, egui::ViewportCommand::Close)));
        assert!(closing && a.allow_close);
        a.autosave_tick(&ctx, true);
        a.settle_saves();
        assert!(!a.any_dirty());
        assert!(base_core::autosave::find_all(base, "millcreator").is_empty(), "nothing the person gave up comes back");
    }

    #[test]
    fn tabs_that_are_not_shown_are_kept_in_their_own_recovery_files_and_recovered_each_in_a_tab() {
        let _data = DATA.lock().unwrap_or_else(|e| e.into_inner());
        let base = &data_paths().base;
        for s in 0..base_core::autosave::SLOTS {
            base_core::autosave::clear_slot(base, "millcreator", s);
        }
        let mut a = app();
        drawn(&mut a, 1);
        let one = a.scene.shapes.len();
        a.new_tab();
        drawn(&mut a, 2);
        assert!(a.parked_need_autosave());
        a.autosave_tick(&egui::Context::default(), true);
        a.settle_saves();
        assert!(!a.parked_need_autosave());
        assert_eq!(base_core::autosave::find_all(base, "millcreator").len(), 2, "every unsaved tab has its file");
        // The program is started again: Recover opens each of them in a tab.
        let mut b = App::build(&egui::Context::default(), None, false);
        assert_eq!(b.recovery.len(), 2);
        b.recovery_choice(base_ui::autosave_ui::Recovery::Recover);
        assert_eq!((b.tab_count(), b.screen), (2, Screen::Editor));
        let mut shapes = vec![b.scene.shapes.len()];
        b.switch_to(0);
        shapes.push(b.scene.shapes.len());
        shapes.sort();
        assert_eq!(shapes, vec![one, 2 * one]);
        assert!(b.any_dirty(), "still unsaved work");
        assert_eq!(base_core::autosave::find_all(base, "millcreator").len(), 2, "the files stay until the work is saved");
        // Closing a tab removes its file.
        b.close_shown_tab();
        assert_eq!(base_core::autosave::find_all(base, "millcreator").len(), 1);
        for s in 0..base_core::autosave::SLOTS {
            base_core::autosave::clear_slot(base, "millcreator", s);
        }
    }
}

impl base_ui::layer_bar::LayerBarHost for App {
    fn layer_label(&self, layer: usize) -> String {
        self.layers.get(layer).map(|l| l.name.clone()).unwrap_or_default()
    }
    fn layer_total(&self) -> usize {
        self.layers.len()
    }
    fn open_layer_options(&mut self, layer: usize) {
        self.ed.active_layer = layer;
        self.side_tab = SideTab::Layers;
    }
}

#[cfg(test)]
mod festive_icon_tests {
    use super::*;

    #[test]
    fn every_festive_icon_decodes_at_its_size() {
        let v = &FESTIVE;
        for (name, (small, big)) in [("christmas", v.christmas), ("new year", v.new_years_eve), ("halloween", v.halloween), ("easter", v.easter)] {
            let small = base_ui::start::window_icon(small).unwrap_or_else(|| panic!("{name} 256 does not decode"));
            let big = base_ui::start::window_icon(big).unwrap_or_else(|| panic!("{name} 512 does not decode"));
            assert_eq!((small.width, small.height), (256, 256), "{name}");
            assert_eq!((big.width, big.height), (512, 512), "{name}");
        }
        assert_eq!(app_icon(), (ICON_256, ICON_512), "tests always get the normal icon");
    }
}
