🌐 **English** · [Polski](Menu) · [简体中文](Menus-ZH) · [한국어](Menus-KO)

# Menus

The menus have the same layout in LightCreator, MillCreator and PenCreator (it comes from baseCreator), and MillCreator puts its own entries into their places:

**File · Edit · Insert · Arrange · View · Machine · Milling · Settings · Help**

* **Windows and Linux:** the menu bar is in the window, under the title bar, once a drawing is open (the start screen has no menu bar). The keys of the entries work there too (see [Keyboard Shortcuts](Keyboard-Shortcuts)).
* **macOS:** the menus are in the menu bar of the system at the top of the screen, also on the start screen (an entry that needs a drawing is grey there). The first menu, **MillCreator**, holds **About MillCreator**, the services, hide / show and **Quit** (Cmd+Q), so **File** has no *Quit* and **Help** no *About*. The keys of the menus work there too, but the system bar shows only those of New, Open, Save, Save as and Quit: see [Keyboard Shortcuts](Keyboard-Shortcuts#macos).

The keys are written as on Windows and Linux (Ctrl); on macOS Ctrl is Cmd. An entry that cannot be used now is grey (for example **Save**, **3D view of the job…** and **Export G-code…** while no drawing is open, **Centre on each other** with fewer than two shapes selected, **Adjust image…** and **Trace image…** without a picture selected).

## File

| Entry | Key | What it does |
|---|---|---|
| **New** | Ctrl+N | Opens a new, empty drawing in a tab of its own and then the **Project setup** window. See [Quick Start](Quick-Start). |
| **Open…** | Ctrl+O | Opens a project (`.cre`) or an SVG, PDF or Illustrator drawing in a tab of its own; a project that is open already is shown, not opened twice. A DXF, a UGS design and a 3D model (STL, OBJ, 3MF) chosen here are imported into the drawing. A file dropped on the window goes the same way, and also a picture or a LightBurn project (imported) and a G-code file (shown in the G-code analysis). |
| **Open recent** | | The last files (up to 10); **Clear list** empties it. |
| **Save** | Ctrl+S | Saves the project (`.cre`). |
| **Save as…** | Ctrl+Shift+S | Saves the project under another name. |
| **Project information…** | | The file (name, folder, size, when it was created and changed), when the project was created, its creator, contributors and edits. Every save by hand records the person set in **Settings → Program options → Author** (name, e-mail, other; the same in every program), the time and the program with its version, at most once a minute. The creator is kept with all three, a contributor with the name and the e-mail (only the name when the e-mail is the creator's). |
| **Project setup…** | | The size and thickness of the material, the zero of the program on it, Z from the bottom, the work area as the material. See [Quick Start](Quick-Start#2-the-project-setup). |
| **Import ▸ Import image…** | | A picture (PNG, JPG, BMP, GIF, WebP) for the page, with the import dialog. See [Design Tools](Design-Tools). |
| **Import ▸ Import SVG…** | Ctrl+I | The paths of an SVG are added to the open drawing, each on the layer nearest to its colour, and its pictures on the active layer. **Open…** would make a new tab of the file. |
| **Import ▸ Import Adobe Illustrator / PDF / EPS / VectorCraft…** | | The same for a PDF, a PDF-compatible `.ai`, an `.ai` of the old PostScript kind, an EPS or a VectorCraft drawing (`.vectorcraft`, with its pictures). A file with Illustrator layers asks whether to go by colour or by those layers. |
| **Import ▸ Import DXF…** | | An ASCII DXF as outlines; its layers go to free layers of the project. |
| **Import ▸ Import LightBurn / MillMage project…** | | The shapes of a LightBurn project (`.lbrn2` / `.lbrn`) or a MillMage project (`.mage`). |
| **Import ▸ Import UGS design…** | | A `.ugsd` design of UGS Designer, with its ways of cutting as layers. |
| **Import ▸ Import 3D model as relief…** | | An STL, OBJ or 3MF model as a depth map on a relief layer. See [Layers and Operations](Layers-and-Operations#pictures). |
| **Import ▸ Import with a plugin…** | | A file that a plugin reads. See [Plugins](Plugins). |
| **Import ▸ Generate shape…** | | The window of the shape generators of plugins (also in **Insert**). |
| **Export ▸ Export G-code…** | | The same as **Milling → Export G-code…**. |
| **Export ▸ Export SVG…** | | The whole drawing as SVG, the size of the work area. Curves and pictures are kept. |
| **Export ▸ Export PLT / DXF…** | | The outlines of the whole drawing as HPGL (`.plt`, one pen per layer) or DXF R12, by the extension you choose. These are the shapes, not the moves of the machine. |
| **Export ▸ Export DXF…** | | The whole drawing as DXF of the current kind (AutoCAD 2007); curves are flattened to 0.01 mm. |
| **Export ▸ Export DXF R12 (legacy)…** | | The same as DXF R12, for older programs and cutters (also called *legacy*). |
| **Export ▸ Export Adobe Illustrator…** | | The outlines as an Illustrator file of the PostScript kind, with the curves, an Illustrator layer for every layer of the project. Pictures are left out. |
| **Export ▸ Export LightBurn project…** | | A LightBurn project (`.lbrn2`, or `.lbrn` when you name the file so): the shapes with their curves and the pictures, a LightBurn layer for every layer of the project. |
| **Export ▸ Export MillMage project…** | | The same as a MillMage project (`.mage`), the material the size of the work area. |
| **Export ▸ Export relief as STL…** | | The same as **Milling → Export relief as STL…**. |
| **Export ▸ Technical drawing ▸** | | The technical drawing as **PDF**, **PNG**, **JPG**, **DXF** or **DXF R12 (legacy)**. A DXF is the A4 sheet as it is printed, in millimetres: the outlines, the thin and dashed lines and the words on layers of their own; the dimensions give the real sizes. |
| **Export ▸ Export selection as SVG…** | | Writes the selected shapes (all of them when nothing is selected) as SVG. |
| **Export ▸ Export selection as DXF…** | | The same as DXF of the current kind, a DXF layer for every layer of the project. |
| **View G-code file…** | | Opens a G-code file in the **G-code analysis**: its toolpath in 2D or 3D, the length of the cuts and the time. |
| **Print…** | Ctrl+P | Prints the design on a paper printer, or saves it as a PDF. |
| **Quit** | Ctrl+Q | Ends the program; it asks about unsaved work first. Not on macOS (it is in the **MillCreator** menu there). |

## Edit

| Entry | Key | What it does |
|---|---|---|
| **Undo** | Ctrl+Z | Takes the last change back. |
| **Redo** | Ctrl+Y | Does it again (Ctrl+Shift+Z too). |
| **Copy** | Ctrl+C | Copies the selected shapes. |
| **Paste** | Ctrl+V | Puts the copied shapes in. |
| **Duplicate** | Ctrl+D | Copies the selection in one step. |
| **Delete** | Del | Deletes the selection (Delete or Backspace); while nodes are selected with the node tool, the nodes. |
| **Select all** | Ctrl+A | Selects every shape. |

## Insert

The tools of the left palette that insert objects; the entry chooses the tool (the tool in use is ticked; not in the menu bar of macOS, which ticks only **Grid**, **Snap to grid**, **Snap to objects**, the language and the colour scheme), and the letter in the label is its key:

**Rectangle (R)**, **Ellipse (E)**, **Triangle (Y)**, **Star (S)**, **Polygon (G)**, **Heart (K)**, **Spiral (I)**, **Line (L)**, **Polyline / pen (P)**, **Text (T)**.

Then **Generate shape…** (the generators of plugins, see [Plugins](Plugins)) and **Online clipart…** (opens the **Clipart** tab and the search of free pictures on the internet). See [Design Tools](Design-Tools).

## Arrange

| Entry | Key | What it does |
|---|---|---|
| **Align left**, **Align centre (H)**, **Align right**, **Align top**, **Align centre (V)**, **Align bottom** | | Line up the selected shapes. |
| **Centre on bed** | | Puts the selection in the middle of the work area. |
| **Centre on each other** | | Puts the selected shapes on one centre (two or more). |
| **Flip horizontal**, **Flip vertical** | | Mirror the selection. |
| **Rotate 90° CW**, **Rotate 90° CCW** | | Turn the selection by a quarter. |
| **Group** | Ctrl+G | Makes the selected shapes one group. |
| **Ungroup** | Ctrl+Shift+G / Ctrl+U | Takes the group apart. |
| **Lock** | Ctrl+L | The shapes can no longer be moved or changed. |
| **Unlock** | Ctrl+Shift+L | Frees locked shapes. |
| **Bring to front**, **Send to back** | | The order of the shapes. |
| **Edit nodes** | N | The node tool: move the points of a line. |
| **Convert to path** | | Turns a rectangle, ellipse, star… into a path whose nodes can be edited. |
| **Union**, **Intersection**, **Subtract**, **Exclusive or** | | Boolean operations on two or more shapes. |
| **Offset shape…**, **Round corners…**, **Convert to curves** | | A larger or smaller outline, rounded corners, curves from lines. |
| **Auto-join paths…**, **Close path with tolerance…** | | Join lines that meet into paths, close nearly closed paths. |
| **Dogbone / T-bone corners…** | | Notches in inside corners, so a square part fits a slot cut by a round bit. |
| **Grid array…**, **Circular array…**, **Copy along path…**, **Text on path…** | | Copies in rows and columns, round a centre or along a path; text bent along a path. |
| **Trim by shape…**, **Remove duplicates**, **Break apart**, **Simplify…** | | Cut lines by a shape, delete double shapes, one shape per outline, fewer points. |
| **Serial text…**, **Barcode / QR code…**, **Nest shapes…**, **Measure…** | | Numbered copies of a text, codes as outlines, packing the shapes on an area, sizes and distances. |
| **Adjust image…**, **Trace image…** | | Change a picture on the page; turn it into outlines. |
| **Edit image…** | | The photo editor of the selected picture: brush, eraser, clone stamp, fill, in greys. |
| **Convert to image…** | | The selected shapes (no pictures) as one picture, with its resolution and size. |
| **Style trace…** | | Draws the selected picture again as lines in one of 21 styles. See [Style Trace](Style-Trace). |
| **Geometric polygons…** | | The selected picture as geometric (low poly) polygons with a gap between them and round the outline: the Style trace window on that style. See [Style Trace](Style-Trace). |
| **Add as no-go zone** | | Every unlocked selected shape becomes a no-go zone of the device (a circle when it is round, otherwise the rectangle round it) and leaves the drawing. Also in the right-click menu. |

All of them are explained in [Design Tools](Design-Tools).

## View

| Entry | Key | What it does |
|---|---|---|
| **Grid**, **Snap to grid**, **Snap to objects** | | Switches (ticked when on). Snapping takes the secondary grid too when it is on. The grids are set in **Settings → View options…**. |
| **Zoom in** | Ctrl++ | Zooms in about the middle of the work area (the key is Ctrl and `=`). |
| **Zoom out** | Ctrl+- | Zooms out. |
| **Fit bed to window** | Ctrl+Shift+0 | The whole work area in the window. |
| **Fit all objects** | Ctrl+Shift+9 | All the shapes in the window. |
| **Auto-fit work area to window** | | A switch (ticked when on, except on macOS): the work area keeps fitting the window while it is resized (zooming by hand switches it off). |
| **Split view: side by side**, **Split view: one above the other** | | Divide the central area into panes (a second pane is added when there is one). |
| **Single view** | | All the tabs in one pane again. |
| **Show camera overlay** | | Shows or hides the picture under the drawing. |
| **Show no-go zones** | | Draws the no-go zones of the device in red; greyed out when the device has none. |
| **Technical drawing** | | Shows or hides the technical drawing (it was a button over the editor). |
| **Preview** | | Shows or hides the preview, as the **Preview…** button. |
| **Preview G-code** | | The G-code of the job in a tab, as the **Preview G-code** button. |
| **Overlay from…** | | A photo or the live picture of the camera under the drawing, aligned by its four corners or by reference points. Saved with the project. |

Panes and tabs: [Panes and Tabs](Panes-and-Tabs).

## Machine

The settings of the machine first, then what runs on it. See [Machine Control](Machine-Control).

| Entry | What it does |
|---|---|
| **Switch device…** | Goes back to the start screen to choose another device. |
| **Device settings…** | The settings of the device in use (the pages are in [Devices and Cameras](Devices-and-Cameras)). |
| **Firmware settings ($$)…** | The settings of the GRBL controller, with backups. |
| **Calibration…** | Steps per millimetre and the squareness of the axes. |
| **Tool length sensor…** | The wizard of the tool length sensor. |
| **No-go zones…** | | The device window on its **No-go zones** page. |
| **Pick the zero of the program** | | The next click on the work area sets the zero of the program (as **Pick on the work area** of the Device tab). |
| **Find the centre** | | The probe, hanging in a hole, touches its four sides and makes the middle the zero of X and Y (as on the Control tab; needs a connected machine). |
| **Saved positions…** | | Shows the Control tab with the saved positions. |
| **Side to cut ▸** | | Top or Bottom (turned over) of a two-sided job (as on the Control tab). |
| **Control devices ▸** | Control device settings… opens the window of the keyboards and pads and their keys; Control device of this machine… chooses the one of the open machine. See [Control Devices](Control-Devices). |
| **Diagnostics and statistics…** | The input pins, the jobs, the hours, alarms and errors, maintenance reminders, the export of a report. |
| **Share over network (ser2net)…** | Linux only: shares the serial port of the machine over the network. |
| **Frame** | Goes round the box of the job (needs a connected machine). |
| **Start job** | Sends the job (needs a connected machine). |
| **Start from line…** | Starts the job at a line of the program. |
| **Check the program** | The controller goes through the program in check mode (`$C`): nothing moves, the lines it does not understand are reported. Needs a connected machine. |

## Milling

| Entry | Key | What it does |
|---|---|---|
| **Bit library…** | | The ready-made bits and yours. See [Bit Library](Bit-Library). |
| **Knife library…** | | The ready-made drag knives and yours. See [Design Tools](Design-Tools#drag-knife). |
| **Layer presets…** | | The window of the presets of layers: save the active layer under a name, or put a preset on it. |
| **Operation of the active layer ▸** | | Every operation: the chosen one becomes the operation of the active layer (as on the Layers tab). |
| **Place tabs by hand** | | Switches on (and off) placing the tabs on the outlines with the mouse (as on the Layers tab). |
| **Add alignment holes** | | Two holes for the pins of a two-sided job, on an empty layer (as on the Material tab). |
| **3D view of the job…** | Ctrl+Shift+P | Opens the **Preview** tab: the material, the cuts and the moves in 3D, with the animation. See [3D View and G-code](3D-View-and-G-code). |
| **Preview G-code** | | The G-code of the job as text in a tab, without saving it (the same as the **Preview G-code** button). |
| **Show technical drawing…** | | The part as a technical drawing: the views from the front, from the side and from above, with dimensions and a title block. Also **View → Technical drawing**. |
| **Export G-code…** | Ctrl+E | Asks for a file name (`name.nc`) and writes the G-code of the project, through the postprocessors that are on. The same as the **Save G-code** button. |
| **Export relief as STL…** | | Saves the 3D relief of a picture as an STL model (only when there is a picture on a layer with the 3D relief method). |

## Settings

| Entry | What it does |
|---|---|
| **View options…** | The main and the secondary grid, the colours of the work area, the line thickness, **Show layer names**, **Preview G-code after saving**, **Show variable names**. See [Settings and Files](Settings-and-Files). The font size and colours of the **G-code console**. |
| **Program options…** | **Look for a newer version when the program starts**; **Rendering quality** (1 quick … 5 sharp) of the 3D view.; **Auto-save**: save the work automatically (a file with a name in place, one without a name to a recovery file) and how often (10 s to an hour, 2 min to begin with). **Draw the 3D view with the graphics card** (on at first; see [3D View and G-code](3D-View-and-G-code#how-the-3d-view-is-drawn)). **MCP server**: let AI assistants draw with the program (see [Web Server and API](Web-Server-and-API)). **Project setup**: show the project setup window for a new project (on by default; off, a new project starts on the work area of the machine, as **Skip** leaves it). **Projects of other programs**: say when a project was created in another of the programs, before it opens (see [Installation](Installation)). |
| **Plugins…** | Install, switch on and off and remove plugins, the official list. See [Plugins](Plugins). |
| **Language ▸** | The 38 languages of the program. |
| **Colour scheme ▸** | The 18 colour schemes of the window, and festive ones around Christmas, the New Year, Halloween, Easter and the Chinese New Year. |

## Help

| Entry | What it does |
|---|---|
| **Project page on GitHub** | Opens the repository of MillCreator in the browser. |
| **Download backup…** | Saves the settings and the shared clipart gallery in one zip. See [Settings and Files](Settings-and-Files). |
| **Restore from backup…** | Reads such a zip back. |
| **Quick guide** (F1) | The guide inside the program, with a search. |
| **Export diagnostics (zip)…** | One file with the report, the settings and the console, to attach to a bug report. |
| **Check for updates…** | Looks for a newer release of MillCreator. |
| **About** | The version, the licence and the credits. Not on macOS (**MillCreator → About MillCreator** there). |
