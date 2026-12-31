//! MyPdf library, navigation and responsive tool catalogue.
use crate::{Mode, PdfCraftApp, panels::human_size};
use craft::behavior::IconId;
use craft::ui::primitives::{IconSpec, paint_icon};
use craft::ui::runtime::env::Env;
use craft::ui::style::DataColor;
use egui::{Align2, Color32 as C, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, vec2};
use pdfcraft_engine::catalog::{self, ToolGroup};

pub mod folders_ui;
#[cfg(test)]
mod tests;

#[derive(Default, Copy, Clone, PartialEq)]
pub(crate) enum Page {
    #[default]
    Home,
    Recent,
    Tools,
}
impl Page {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Recent => "Recent Files",
            Self::Tools => "All Tools",
        }
    }
    pub(crate) fn symbol(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Recent => "clock-3",
            Self::Tools => "wrench",
        }
    }
}
#[derive(Default)]
pub(crate) struct Library {
    pub page: Page,
    pub favorites: Vec<crate::RecentFile>,
    pub pending: Option<&'static str>,
    pub previous: Option<u64>,
    pub collapsed: bool,
    pub help: bool,
    pub more: Option<String>,
}

impl PdfCraftApp {
    pub(crate) fn library_page(&mut self, ctx: &egui::Context, page: Page) {
        if let Some(i) = self.active {
            self.library.previous = self.views.get(i).map(|v| v.view_key());
            self.switch_mode(ctx, Mode::Read, true);
        }
        self.active = None;
        self.combine_tab.focused = false;
        self.left = crate::LeftPanel::AllTools;
        self.all_tools_full = false;
        self.library.page = page;
        self.library.more = None;
        self.library.help = false;
        ctx.request_repaint();
    }
    pub(crate) fn library_toggle(&mut self, ctx: &egui::Context) {
        if self.reader_home() && self.library.page == Page::Tools {
            if let Some(i) = self.library.previous.and_then(|key| self.views.iter().position(|v| v.view_key() == key)) {
                self.active = Some(i);
                self.switch_mode(ctx, Mode::Read, true);
            } else {
                self.library_page(ctx, Page::Home);
            }
        } else {
            self.library_page(ctx, Page::Tools);
        }
    }
    fn use_card(&mut self, ctx: &egui::Context, id: &'static str) {
        match id {
            "open" => self.open_dialog(),
            "combine" => self.open_combine_tab(),
            "create" => {
                self.execute(ctx, "create.file");
            }
            _ => {
                let target =
                    self.library.previous.and_then(|k| self.views.iter().position(|v| v.view_key() == k)).or_else(|| self.views.len().checked_sub(1));
                if let Some(i) = target {
                    self.active = Some(i);
                    self.select_tool(ctx, id);
                } else {
                    self.library.pending = Some(id);
                    self.startup_superseded = true;
                    let request = craft::host::PickRequest::open("open").title(tl!("Open PDF")).filter("PDF", &["pdf"]);
                    self.pick_file(request, None, |app, ctx, picked| app.open_picked_then(ctx, picked, "mypdf.open_tool"));
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Colors {
    pub paper: C,
    pub card: C,
    pub rail: C,
    pub ink: C,
    pub muted: C,
    pub line: C,
    pub hover: C,
    pub selected: C,
    pub accent: C,
    pub soft: C,
}
impl Colors {
    pub fn of(ui: &Ui) -> Self {
        let rgb = C::from_rgb;
        if Env::of(ui).view().mode() == craft::theme::Mode::Dark {
            Self {
                paper: rgb(27, 27, 31),
                card: rgb(37, 37, 42),
                rail: rgb(33, 33, 38),
                ink: rgb(243, 243, 245),
                muted: rgb(185, 185, 193),
                line: rgb(63, 63, 71),
                hover: rgb(50, 50, 56),
                selected: rgb(59, 59, 66),
                accent: rgb(159, 176, 255),
                soft: rgb(44, 42, 65),
            }
        } else {
            Self {
                paper: C::WHITE,
                card: C::WHITE,
                rail: rgb(248, 248, 247),
                ink: rgb(28, 28, 30),
                muted: rgb(97, 97, 103),
                line: rgb(228, 228, 230),
                hover: rgb(244, 244, 244),
                selected: rgb(235, 235, 233),
                accent: rgb(45, 87, 166),
                soft: rgb(245, 244, 252),
            }
        }
    }
}
pub(crate) fn icon(ui: &Ui, center: Pos2, id: &'static str, size: f32, color: C) {
    let env = Env::of(ui);
    let spec = IconSpec::svg(IconId::new(id)).data_color(DataColor::new(color));
    paint_icon(ui.painter(), &env.tokens, env.direction, Rect::from_center_size(center, vec2(size, size)), &spec);
}
fn panel(ui: &Ui, r: Rect, radius: u8, fill: C, line: C) {
    ui.painter().rect(r, radius, fill, Stroke::new(1., line), StrokeKind::Inside);
}
pub(crate) fn text(ui: &Ui, at: Pos2, label: &str, size: f32, color: C, width: f32) {
    if width < 5. {
        return;
    }
    let font = if size >= 16. || size == 13.25 {
        FontId::new(size, egui::FontFamily::Name("semibold".into()))
    } else {
        FontId::proportional(size)
    };
    let mut job = egui::text::LayoutJob::simple_singleline(label.to_owned(), font, color);
    job.wrap.max_width = width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let g = ui.painter().layout_job(job);
    ui.painter().galley(at - vec2(0., g.size().y / 2.), g, color);
}
fn title(ui: &mut Ui, label: &str, size: f32, h: f32) {
    let t = Colors::of(ui);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    text(ui, r.left_center(), label, size, t.ink, r.width());
}
pub(crate) fn hit(ui: &Ui, r: Rect, key: impl egui::AsIdSalt, label: &str) -> Response {
    let res = ui.interact(r, ui.make_persistent_id(key), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    res.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if res.has_focus() {
        ui.painter().rect_stroke(r, 6, Stroke::new(1.5, Colors::of(ui).accent), StrokeKind::Outside);
    }
    res
}
fn row(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width().max(1.), h), Sense::hover()).0
}
fn box_at(r: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(r.min + vec2(x, y), vec2(w, h))
}
fn nav(ui: &mut Ui, r: Rect, id: &'static str, label: &str, shortcut: &str, selected: bool) -> bool {
    let t = Colors::of(ui);
    let response = hit(ui, r, ("nav", label), label);
    if selected || response.hovered() {
        ui.painter().rect_filled(r, 6, if selected { t.selected } else { t.hover });
    }
    icon(ui, r.left_center() + vec2(17., 0.), id, 17., t.ink);
    text(ui, r.left_center() + vec2(33., 0.), label, 14., t.ink, r.width() - 38.);
    if !shortcut.is_empty() && r.width() > 172. {
        ui.painter().text(r.right_center() - vec2(10., 0.), Align2::RIGHT_CENTER, shortcut, FontId::proportional(11.5), t.muted);
    }
    response.clicked()
}
pub(crate) fn search(ui: &Ui, r: Rect, key: &str) -> bool {
    let t = Colors::of(ui);
    // The shell measures trailing controls in a separate pass before positioning them.
    if ui.is_sizing_pass() || !ui.is_visible() {
        return false;
    }
    let res = hit(ui, r, (key, r.left().round() as i32), "Search tools and commands");
    panel(ui, r, 7, t.card, if res.hovered() { t.muted } else { t.line });
    icon(ui, r.left_center() + vec2(16., 0.), "search", 16., t.muted);
    text(ui, r.left_center() + vec2(30., 0.), "Search…", 13., t.muted, r.width() - 70.);
    ui.painter().text(r.right_center() - vec2(9., 0.), Align2::RIGHT_CENTER, "Ctrl K", FontId::proportional(11.5), t.muted);
    res.clicked()
}
pub(crate) fn side_width(width: f32) -> f32 {
    if width >= 1050. {
        222.
    } else if width >= 785. {
        192.
    } else {
        0.
    }
}
fn sidebar(app: &mut PdfCraftApp, ui: &mut Ui) {
    let t = Colors::of(ui);
    let area = ui.available_rect_before_wrap();
    ui.painter().rect_filled(area, 0., t.rail);
    ui.painter().vline(area.right() - 0.5, area.y_range(), Stroke::new(1., t.line));
    let pad = 12.;
    let w = area.width() - pad * 2.;
    let rect = |y, h| box_at(area, pad, y, w, h);
    app_mark(ui, rect(12., 34.).left_center() + vec2(16., 0.), 22.);
    text(ui, rect(12., 34.).left_center() + vec2(35., 0.), "MyPdf", 17., t.ink, w - 40.);
    if search(ui, rect(57., 33.), "side-search") {
        app.palette_open = true;
    }
    let ctx = ui.ctx().clone();
    let foot = area.height() - 51.;
    if foot > 241. {
        for (i, page) in [(0, Page::Home), (2, Page::Recent), (3, Page::Tools)] {
            if nav(ui, rect(105. + 32. * i as f32, 31.), page.symbol(), page.title(), "", app.library.page == page) {
                app.library_page(&ctx, page);
            }
        }
        if nav(ui, rect(137., 31.), "folder_open", "Open PDF…", "Ctrl O", false) {
            app.open_dialog();
        }
        ui.painter().hline(rect(0., 0.).x_range(), area.top() + 243., Stroke::new(1., t.line));
    }
    let start = if foot > 241. { 254. } else { 100. };
    let end = foot - if app.library.help { 73. } else { 0. };
    if end > start + 40. {
        let region = rect(start, end - start);
        let mut list = ui.new_child(egui::UiBuilder::new().id_salt("favorites").max_rect(region));
        egui::ScrollArea::vertical().show(&mut list, |ui| {
            let r = row(ui, 29.);
            text(ui, r.left_center() + vec2(8., 0.), "Favorites", 12.5, t.muted, w - 16.);
            if app.library.favorites.is_empty() {
                let r = row(ui, 26.);
                text(ui, r.left_center() + vec2(8., 0.), "Star a recent file to pin it.", 12., t.muted, w - 12.);
            }
            let mut chosen = None;
            let mut remove = None;
            for (i, f) in app.library.favorites.iter().enumerate() {
                let r = row(ui, 32.);
                ui.push_id(i, |ui| {
                    if nav(ui, r.shrink2(vec2(0., 1.)), "file-text", f.name.trim_end_matches(".pdf"), "", false) {
                        chosen = Some(f.path.clone());
                    }
                    if ui.rect_contains_pointer(r) {
                        let star = Rect::from_center_size(r.right_center() - vec2(12., 0.), vec2(24., 26.));
                        let u = hit(ui, star, "remove-favorite", "Unfavorite");
                        ui.painter().rect_filled(star, 4, t.rail);
                        icon(ui, star.center(), "star", 15., t.accent);
                        if u.clicked() {
                            remove = Some(i);
                        }
                    }
                });
            }
            if let Some(i) = remove {
                app.library.favorites.remove(i);
            } else if let Some(path) = chosen {
                app.open_recent(&path);
            }
        });
    }
    if app.library.help {
        if nav(ui, rect(foot - 69., 31.), "settings", "Settings", "", false) {
            app.library.help = false;
            app.execute(&ctx, "app.preferences");
        }
        if nav(ui, rect(foot - 36., 31.), "circle-help", "Keyboard shortcuts", "", false) {
            app.library.help = false;
            app.execute(&ctx, "help.shortcuts");
        }
    }
    ui.painter().hline(area.x_range(), area.top() + foot, Stroke::new(1., t.line));
    if nav(ui, rect(foot + 8., 35.), "settings", "Settings & help", "", app.library.help) {
        app.library.help = !app.library.help;
    }
}

// The sidebar and Home heading share one texture.
fn app_mark(ui: &Ui, center: Pos2, side: f32) {
    let id = egui::Id::unique("mypdf-icon");
    let texture = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let pixels = include_bytes!("../../../assets/mypdf/mark.rgba");
        let image = egui::ColorImage::from_rgba_unmultiplied([64, 64], pixels);
        let handle = ui.ctx().load_texture("MyPdf", image, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, handle.clone()));
        handle
    });
    let r = Rect::from_center_size(center, vec2(side, side));
    let mut mark = egui::Image::from_texture(&texture);
    if Env::of(ui).view().mode() == craft::theme::Mode::Dark {
        // Sample inside the pale JPEG matte. Round at display resolution so the
        // edge blends directly into each surface, even at fractional DPI.
        let inset = 2.5 / 64.0;
        let uv = Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)).shrink(inset);
        mark = mark.uv(uv).corner_radius((side * 0.24).round() as u8);
    }
    mark.paint_at(ui, r);
}
fn paper_icon(ui: &Ui, c: Pos2, s: f32) {
    let p = ui.painter();
    let a = |x, y| c + vec2(x, y) * s;
    let line = Stroke::new((1.6 * s).max(1.), Colors::of(ui).ink);
    p.rect_filled(Rect::from_two_pos(a(-12., -12.), a(16., 19.)), 3, C::from_rgb(213, 209, 255));
    p.add(egui::Shape::convex_polygon(
        vec![a(-14., -17.), a(4., -17.), a(13., -8.), a(13., 16.), a(-14., 16.)],
        C::from_rgb(242, 241, 255),
        Stroke::new(line.width, C::from_rgb(48, 45, 63)),
    ));
    p.line_segment([a(4., -17.), a(4., -8.)], Stroke::new(line.width, C::from_gray(50)));
    p.line_segment([a(4., -8.), a(13., -8.)], Stroke::new(line.width, C::from_gray(50)));
    for (y, x) in [(-1., 8.), (4., 8.), (9., 2.)] {
        p.line_segment([a(-9., y), a(x, y)], Stroke::new(line.width, C::from_rgb(100, 84, 191)));
    }
}
fn artwork(ui: &Ui, c: Pos2) {
    let p = ui.painter();
    let ink = C::from_rgb(38, 36, 49);
    let lavender = C::from_rgb(205, 199, 250);
    let sheet = |dx: f32, dy: f32, angle: f32, w: f32, h: f32, fill: C, line: C, kind: u8| {
        let a = |x: f32, y: f32| c + vec2(dx + x * angle.cos() - y * angle.sin(), dy + y * angle.cos() + x * angle.sin());
        let stroke = Stroke::new(1.35, line);
        let poly = |pts: Vec<Pos2>, color| {
            p.add(egui::Shape::convex_polygon(pts, color, stroke));
        };
        let cut = if kind == 0 { 0. } else { 10. };
        poly(vec![a(0., 0.), a(w - cut, 0.), a(w, cut), a(w, h), a(0., h)], fill);
        if kind != 0 {
            poly(vec![a(w - cut, 0.), a(w, cut), a(w - cut, cut)], if kind == 2 { lavender } else { C::WHITE });
        }
        if kind == 0 {
            poly(vec![a(9., 0.), a(19., 0.), a(19., 20.), a(9., 20.)], C::from_rgb(144, 129, 241));
        } else {
            poly(vec![a(6., 15.), a(19., 15.), a(19., 29.), a(6., 29.)], lavender);
            for (x, y, len) in [(24., 17., w - 30.), (24., 23., w - 30.), (6., 36., w - 12.), (6., 42., w - 14.), (6., 48., w - 21.)] {
                p.line_segment([a(x, y), a(x + len, y)], stroke);
            }
        }
    };
    sheet(25., -52., -0.24, 36., 54., C::WHITE, C::from_gray(155), 1);
    sheet(41., -5., 0.35, 42., 56., C::WHITE, C::from_gray(145), 1);
    sheet(-34., -42., -0.20, 36., 58., C::WHITE, ink, 0);
    sheet(-58., 9., -0.28, 39., 47., lavender, ink, 0);
    sheet(-2., -27., 0.15, 49., 64., C::WHITE, ink, 2);
    for (x, y, xx, yy) in [(74., -5., 82., -11.), (79., 2., 88., 1.), (66., -10., 68., -18.)] {
        p.line_segment([c + vec2(x, y), c + vec2(xx, yy)], Stroke::new(1.5, ink));
    }
    p.circle_stroke(c + vec2(-46., -13.), 3., Stroke::new(1., C::GRAY));
}
fn hero(app: &mut PdfCraftApp, ui: &mut Ui, t: Colors) {
    let r = row(ui, 165.);
    panel(ui, r, 11, t.soft, t.line);
    let x = if r.width() > 420. { 30. } else { 15. };
    if r.width() > 552. {
        artwork(ui, r.right_center() - vec2(114., 0.));
    }
    text(ui, r.min + vec2(x, 43.), "Drop PDF here to start reading", if r.width() > 350. { 20. } else { 15. }, t.ink, r.width() - 2. * x);
    text(ui, r.min + vec2(x, 72.), "Open a file from your device", 14., t.muted, r.width() - 2. * x);
    let w = if r.width() > 335. { 155. } else { 115. };
    let open = box_at(r, x, 102., w, 34.);
    let res = hit(ui, open, "open-file", "Open PDF");
    panel(ui, open, 7, if res.hovered() { C::from_rgb(66, 52, 188) } else { C::from_rgb(83, 69, 214) }, C::TRANSPARENT);
    icon(ui, open.left_center() + vec2(19., 0.), "folder_open", 17., C::WHITE);
    text(ui, open.left_center() + vec2(34., 0.), "Open PDF", 14., C::WHITE, 76.);
    if w > 120. {
        let badge = box_at(open, 105., 6., 43., 22.);
        ui.painter().rect_filled(badge, 4, C::from_white_alpha(36));
        ui.painter().text(badge.center(), Align2::CENTER_CENTER, "Ctrl O", FontId::proportional(11.5), C::WHITE);
    }
    if res.clicked() {
        app.open_dialog();
    }
    if r.width() >= 251. {
        let tools = box_at(r, x + w + 12., 102., 95., 34.);
        let res = hit(ui, tools, "view-tools", "View tools");
        panel(ui, tools, 7, if res.hovered() { t.hover } else { t.card }, t.line);
        ui.painter().text(tools.center(), Align2::CENTER_CENTER, "View tools", FontId::proportional(14.), t.ink);
        if res.clicked() {
            app.library_page(ui.ctx(), Page::Tools);
        }
    }
}

fn recent(app: &mut PdfCraftApp, ui: &mut Ui, t: Colors) {
    let header = row(ui, 33.);
    text(ui, header.left_center(), "Recent files", 16., t.ink, 96.);
    let count = app.recent.len();
    if header.width() > 270. {
        let pill = box_at(header, 98., 6., 53., 21.);
        ui.painter().rect_filled(pill, 10, t.hover);
        ui.painter().text(
            pill.center(),
            Align2::CENTER_CENTER,
            format!("{count} file{}", if count == 1 { "" } else { "s" }),
            FontId::proportional(12.),
            t.muted,
        );
    }
    if count > 0 {
        let clear = box_at(header, header.width() - 66., 0., 66., 32.);
        let res = hit(ui, clear, "clear-recent", "Clear all recent files");
        ui.painter().text(
            clear.right_center() - vec2(5., 0.),
            Align2::RIGHT_CENTER,
            "Clear all",
            FontId::proportional(12.5),
            if res.hovered() { t.accent } else { t.muted },
        );
        if res.clicked() {
            app.execute(ui.ctx(), "file.clear_recent");
        }
    }
    ui.add_space(10.);
    let mut chosen = None;
    let mut remove = None;
    for (i, f) in app.recent.iter().enumerate() {
        let r = row(ui, 65.);
        let body = box_at(r, 0., 0., r.width() - 79., 65.);
        let res = hit(ui, body, ("recent", i), &f.name);
        panel(ui, r, 9, if res.hovered() { t.hover } else { t.card }, t.line);
        let center = r.left_center() + vec2(30., 0.);
        paper_icon(ui, center, 0.81);
        let badge = Rect::from_center_size(center + vec2(-4., 5.), vec2(23., 12.));
        ui.painter().rect_filled(badge, 2, C::from_rgb(92, 80, 198));
        ui.painter().text(badge.center(), Align2::CENTER_CENTER, "PDF", FontId::proportional(9.), C::WHITE);
        text(ui, r.min + vec2(58., 23.), &f.name, 14.5, t.ink, r.width() - 140.);
        let pages = crate::i18n::trn(crate::i18n::current(), f.pages as u64, "{n} page", "{n} pages");
        text(ui, r.min + vec2(58., 44.), &format!("{pages} · {}", human_size(f.size)), 12.5, t.muted, r.width() - 140.);
        if res.clicked() {
            chosen = Some(f.path.clone());
        }
        res.on_hover_text(&f.path);
        let star = box_at(r, r.width() - 78., 15., 32., 35.);
        let favorite = app.library.favorites.iter().position(|v| v.path == f.path);
        let label = if favorite.is_some() { "Remove from favorites" } else { "Add to favorites" };
        let res = hit(ui, star, ("star", i), label).on_hover_text(label);
        icon(
            ui,
            star.center(),
            "star",
            18.,
            if favorite.is_some() {
                C::from_rgb(218, 147, 17)
            } else if res.hovered() {
                t.accent
            } else {
                t.muted
            },
        );
        if res.clicked() {
            if let Some(j) = favorite {
                app.library.favorites.remove(j);
            } else {
                app.library.favorites.push(f.clone());
            }
        }
        let more = star.translate(vec2(34., 0.));
        if hit(ui, more, ("more", i), "File options").clicked() {
            app.library.more = if app.library.more.as_ref() == Some(&f.path) { None } else { Some(f.path.clone()) };
        }
        for dx in [-5., 0., 5.] {
            ui.painter().circle_filled(more.center() + vec2(dx, 0.), 1.4, t.muted);
        }
        if app.library.more.as_ref() == Some(&f.path) {
            let r = row(ui, 34.);
            if nav(ui, r, "close", "Remove from recent files", "", false) {
                remove = Some(i);
            }
        }
        ui.add_space(8.);
    }
    if let Some(i) = remove {
        app.recent.remove(i);
        app.library.more = None;
    }
    if let Some(path) = chosen {
        app.open_recent(&path);
    }
    let r = row(ui, 46.);
    if nav(ui, r, "plus", if count == 0 { "Open PDF…" } else { "Open another PDF…" }, "", false) {
        app.open_dialog();
    }
    dashed(ui, r, t.line);
}
fn dashed(ui: &Ui, r: Rect, c: C) {
    let points = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    ui.painter().extend(egui::Shape::dashed_line(&points, Stroke::new(1., c), 4., 3.));
}

const CATEGORIES: &[(&str, &[&str])] = &[
    ("Create & Edit", &["create", "edit", "redact", "combine"]),
    ("Forms & Sign", &["fill_sign", "certificate", "form", "stamp"]),
    ("Convert & Protect", &["export", "compress", "scan", "protect"]),
    ("Review", &["organize", "comment", "compare", "measure"]),
    ("Production", &["print_production", "accessibility", "standards", "search_index"]),
    ("Advanced", &["actions", "javascript", "ai"]),
];
fn tool_label(g: &ToolGroup) -> &'static str {
    match g.id {
        "certificate" => "Certificates",
        "stamp" => "Stamp",
        "measure" => "Measure",
        "print_production" => "Print production",
        "accessibility" => "Accessibility",
        "standards" => "PDF standards",
        "search_index" => "Search index",
        "actions" => "Guided actions",
        "javascript" => "JavaScript",
        _ => g.label,
    }
}
fn tint(g: &ToolGroup, ui: &Ui) -> C {
    let [r, g, b] = g.hue;
    let c = C::from_rgb(r, g, b);
    if Env::of(ui).view().mode() == craft::theme::Mode::Dark { c.lerp_to_gamma(C::WHITE, 0.4) } else { c }
}
fn detail(id: &str) -> &'static str {
    match id {
        "organize" => "Page grid · Rotate · Delete",
        "comment" => "Sticky note · Highlight text · Underline",
        "form" => "Field list · Create form fields · Clear form",
        "edit" => "Edit text & images · Rotate pages · Insert pages",
        "protect" => "Protect with password · Remove hidden info",
        _ => "Choose a PDF file to begin",
    }
}
fn card(ui: &Ui, r: Rect, id: &'static str, compact: bool, pinned: bool, t: Colors) -> (bool, bool) {
    let group = catalog::group(id);
    let name = group.map(tool_label).unwrap_or("Open file");
    let symbol = group.map_or("folder_open", |g| g.icon);
    let color = group.map_or(t.accent, |g| tint(g, ui));
    let mut main = r;
    if pinned {
        main.max.x -= 27.;
    }
    let label = if compact { name.to_string() } else { format!("Use tool: {name}") };
    let res = hit(ui, main, (compact, pinned, id), &label);
    panel(ui, r, 7, if res.hovered() { t.hover } else { t.card }, if res.hovered() { t.accent } else { t.line });
    let center = r.left_center() + vec2(17., 0.);
    let center = if compact { center } else { r.min + vec2(18., 16.) };
    icon(ui, center, symbol, 15., color);
    text(ui, center + vec2(14., 0.), name, 13.25, t.ink, main.width() - 36.);
    let mut unpin = false;
    if pinned {
        let x = box_at(r, r.width() - 27., 3., 24., 26.);
        icon(ui, x.center(), "close", 14., t.muted);
        unpin = hit(ui, x, ("unpin", id), "Unpin tool").on_hover_text("Unpin tool").clicked();
    }
    if !compact {
        let description = if pinned {
            group.map(|g| g.sections.iter().flat_map(|s| s.items).take(3).map(|item| item.label).collect::<Vec<_>>().join(" · ")).unwrap_or_default()
        } else {
            detail(id).to_owned()
        };
        let mut job = egui::text::LayoutJob::simple(description, FontId::proportional(12.3), t.muted, r.width() - 20.);
        job.wrap.max_rows = 2;
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(r.min + vec2(10., 27.), galley, t.muted);
        text(ui, r.left_bottom() + vec2(10., -15.), if id == "open" { "Browse file" } else { "Use tool" }, 12.5, t.accent, r.width() - 20.);
    }
    (res.clicked(), unpin)
}
fn tools(app: &mut PdfCraftApp, ui: &mut Ui, t: Colors) {
    let w = ui.available_width();
    let gap = 10.;
    let cols = (((w + gap) / 185.) as usize).clamp(1, 4);
    let width = (w - gap * (cols - 1) as f32) / cols as f32;
    let mut choice = None;
    let mut unpin = None;
    let recommended: Vec<_> = ["organize", "comment", "form", "edit", "protect", "open"].into_iter().filter(|id| !app.is_tool_pinned(id)).collect();
    let pins: Vec<_> = app.pinned_tools.iter().filter_map(|id| catalog::group(id).map(|g| g.id)).collect();
    for (pinned, items) in [(false, recommended), (true, pins)] {
        let h = row(ui, 30.);
        text(ui, h.left_center(), if pinned { "Pinned Tools" } else { "Recommended tools" }, 16., t.ink, w);
        if pinned {
            let add = box_at(h, w - 112., 0., 112., 30.);
            if nav(ui, add, "plus", "Pin a tool…", "", false) {
                app.open_pin_tools();
            }
            let note = row(ui, 21.);
            text(ui, note.left_center(), "Pin your favorite tools here for quick access.", 13., t.muted, w);
        }
        ui.add_space(5.);
        if items.is_empty() {
            let r = row(ui, 36.);
            let button = box_at(r, 0., 0., w.min(243.), 34.);
            dashed(ui, button, t.line);
            if nav(ui, button, "plus", "Select tools to pin here", "", false) {
                app.open_pin_tools();
            }
        }
        for chunk in items.chunks(cols) {
            let bounds = row(ui, 86.);
            for (i, id) in chunk.iter().enumerate() {
                let (clicked, remove) = card(ui, box_at(bounds, i as f32 * (width + gap), 0., width, 84.), id, false, pinned, t);
                if clicked {
                    choice = Some(*id);
                }
                if remove {
                    unpin = Some(*id);
                }
            }
            ui.add_space(8.);
        }
        ui.add_space(12.);
    }
    title(ui, "All Categories", 16., 32.);
    let inline = w >= 740.;
    let label = if inline { 139. } else { 0. };
    let n = (((w - label + gap) / 150.) as usize).clamp(1, 4);
    let cell = (w - label - gap * (n - 1) as f32) / n as f32;
    for &(name, ids) in CATEGORIES {
        if !inline {
            let r = row(ui, 30.);
            text(ui, r.left_center(), name, 13., t.muted, w);
        }
        for (i, chunk) in ids.chunks(n).enumerate() {
            let r = row(ui, 37.);
            if inline && i == 0 {
                let b = box_at(r, 0., 0., label - 9., 31.);
                ui.painter().rect_filled(b, 6, t.rail);
                text(ui, b.left_center() + vec2(8., 0.), name, 12.5, t.ink, b.width() - 10.);
            }
            for (j, id) in chunk.iter().enumerate() {
                if card(ui, box_at(r, label + j as f32 * (cell + gap), 0., cell, 31.), id, true, false, t).0 {
                    choice = Some(*id);
                }
            }
        }
    }
    if let Some(id) = unpin {
        app.unpin_tool(id);
    }
    if let Some(id) = choice {
        app.use_card(ui.ctx(), id);
    }
}

pub fn show(app: &mut PdfCraftApp, ui: &mut Ui) {
    let area = ui.available_rect_before_wrap();
    let t = Colors::of(ui);
    ui.painter().rect_filled(area, 0., t.paper);
    let width = if app.library.collapsed { 0. } else { side_width(area.width()) };
    let page = app.library.page;
    if width > 0. {
        let r = box_at(area, 0., 0., width, area.height());
        let mut rail = ui.new_child(egui::UiBuilder::new().id_salt("library-rail").max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)));
        rail.shrink_clip_rect(r);
        rail.spacing_mut().item_spacing = egui::Vec2::ZERO;
        sidebar(app, &mut rail);
    }
    let mut main = area;
    main.min.x += width;
    let mut content =
        ui.new_child(egui::UiBuilder::new().id_salt(("library-page", page.title())).max_rect(main).layout(egui::Layout::top_down(egui::Align::Min)));
    content.shrink_clip_rect(main);
    let pad = (main.width() * 0.064).clamp(15., 68.).max((main.width() - 1090.) * 0.5);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut content, |ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        ui.add_space(if page == Page::Tools { 27. } else { 39. });
        ui.horizontal_top(|ui| {
            ui.add_space(pad);
            ui.vertical(|ui| {
                let w = (main.width() - 2. * pad).max(160.);
                ui.set_width(w);
                let r = row(ui, 47.);
                if page == Page::Home {
                    app_mark(ui, r.left_center() + vec2(19., 0.), 38.);
                } else {
                    icon(ui, r.left_center() + vec2(18., 0.), page.symbol(), 34., t.muted);
                }
                ui.add_space(5.);
                title(ui, if page == Page::Home { "MyPdf" } else { page.title() }, 28., 38.);
                if page != Page::Recent {
                    let r = row(ui, 23.);
                    text(
                        ui,
                        r.left_center(),
                        if page == Page::Tools {
                            "Discover, organize, and use tools to manage your PDFs."
                        } else {
                            "Drop a PDF anywhere to start reading, or choose a file below."
                        },
                        14.,
                        t.muted,
                        w,
                    );
                }
                ui.add_space(if page == Page::Tools { 12. } else { 26. });
                if page == Page::Tools {
                    tools(app, ui, t);
                } else {
                    if page == Page::Home {
                        hero(app, ui, t);
                        ui.add_space(24.);
                    }
                    recent(app, ui, t);
                }
                ui.add_space(38.);
            });
        });
    });
}
