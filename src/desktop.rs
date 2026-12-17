#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use repolens::*;
const NAME: &str = "RepoLens";
const BARS: [f32; 4] = [29., 14., 22., 10.];
const ACC: Color32 = Color32::from_rgb(255, 168, 193);
const BLUE: Color32 = Color32::from_rgb(88, 208, 246);
struct App {
    tools: Tools,
    g: Graph,
    id: usize,
    query: String,
    status: String,
    reverse: bool,
    page: usize,
}
impl Default for App {
    fn default() -> Self {
        Self {
            tools: Tools::default(),
            g: Graph::parse(SAMPLE).unwrap(),
            id: 0,
            query: String::new(),
            status: "Example workspace   /   Drop a Cargo.lock anywhere".into(),
            reverse: false,
            page: 0,
        }
    }
}
impl App {
    fn load(&mut self, p: &Path) {
        match read(p).and_then(|s| Graph::parse(&s)) {
            Ok(g) => {
                self.tools = Tools::default();
                self.tools.view.right = 1;
                self.id = g.root();
                self.query.clear();
                self.page = 0;
                self.reverse = false;
                self.status = format!(
                    "{}  /  {} unresolved references",
                    p.file_name().unwrap_or_default().to_string_lossy(),
                    g.unresolved
                );
                self.g = g
            }
            Err(e) => self.status = e.lines().next().unwrap_or("Parse error").into(),
        }
    }
    fn draw(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            brand(ui, " /  CARGO GRAPH");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, "Open lockfile", true) {
                    #[cfg(test)]
                    let picked = Some(std::path::PathBuf::from("examples/studio.lock"));
                    #[cfg(not(test))]
                    let picked = rfd::FileDialog::new().pick_file();
                    if let Some(p) = picked {
                        self.load(&p)
                    }
                }
                if button(ui, "Export DOT", false) {
                    save("dependencies.dot", &self.g.dot(), &mut self.status)
                }
                if button(ui, "Example", false) {
                    *self = Self::default();
                    self.tools.view.right = 1;
                }
            });
        });
        ui.add_space(14.);
        let g = &self.g;
        metrics(
            ui,
            [
                ("PACKAGES", g.names.len().to_string()),
                (
                    "RESOLVED EDGES",
                    g.deps.iter().map(Vec::len).sum::<usize>().to_string(),
                ),
                ("REPEATED NAMES", g.duplicates.to_string()),
            ],
        );
        ui.add_space(8.);
        ui.horizontal_top(|ui| {
            column(ui, |ui| {
                ui.set_width(240.);
                ui.set_min_height(445.);
                heading(ui, "Packages");
                ui.add(
                    TextEdit::singleline(&mut self.query)
                        .desired_width(230.)
                        .hint_text("Filter by crate or version"),
                );
                let query = self.query.to_lowercase();
                ScrollArea::vertical().max_height(365.).show(ui, |ui| {
                    for (i, name) in g
                        .names
                        .iter()
                        .enumerate()
                        .filter(|(_, n)| n.to_lowercase().contains(&query))
                    {
                        if ui
                            .selectable_label(
                                i == self.id,
                                RichText::new(name).monospace().color(if i == self.id {
                                    ACC
                                } else {
                                    WHITE
                                }),
                            )
                            .clicked()
                        {
                            self.id = i;
                            self.page = 0;
                        }
                    }
                });
            });
            column(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(445.);
                ui.horizontal(|ui| {
                    if ui
                        .selectable_value(&mut self.reverse, false, "Dependencies")
                        .clicked()
                        | ui.selectable_value(&mut self.reverse, true, "Used by")
                            .clicked()
                    {
                        self.page = 0
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        sub(ui, &format!("{} REACHABLE DEPS", g.closure(self.id)))
                    });
                });
                let edges = if self.reverse {
                    &g.users[self.id]
                } else {
                    &g.deps[self.id]
                };
                let pages = edges.len().div_ceil(6).max(1);
                self.page = self.page.min(pages - 1);
                let slice = &edges[self.page * 6..edges.len().min(self.page * 6 + 6)];
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 356.), Sense::hover());
                let p = ui.painter_at(r);
                p.rect_filled(r, 9, BG);
                for i in 0..40 {
                    for j in 0..18 {
                        p.circle_filled(
                            r.min + vec2(10. + i as f32 * 20., 10. + j as f32 * 20.),
                            1.,
                            Color32::from_rgb(39, 45, 60),
                        );
                    }
                }
                let root = pos2(r.left() + r.width() * 0.215, r.center().y);
                let width = r.width() * 0.36;
                let node = |pos: Pos2, id: usize, c: Color32| {
                    let b = Rect::from_center_size(pos, vec2(width, 44.));
                    p.rect_filled(b, 7, Color32::from_rgb(28, 34, 52));
                    p.rect_filled(Rect::from_min_size(b.min, vec2(4., 44.)), 2, c);
                    let label = &g.names[id];
                    let short = if label.chars().count() > 25 {
                        format!("{}…", label.chars().take(23).collect::<String>())
                    } else {
                        label.clone()
                    };
                    p.text(pos, Align2::CENTER_CENTER, short, FontId::monospace(13.), c);
                    b
                };
                let mut next = None;
                for (k, &j) in slice.iter().enumerate() {
                    let target = pos2(
                        r.right() - r.width() * 0.215,
                        r.top() + (k as f32 + 0.5) * r.height() / slice.len() as f32,
                    );
                    let a = root + vec2(width / 2., 0.);
                    let b = target - vec2(width / 2., 0.);
                    let points = [a, pos2(r.center().x, a.y), pos2(r.center().x, b.y), b];
                    p.add(eframe::egui::epaint::CubicBezierShape::from_points_stroke(
                        points,
                        false,
                        Color32::TRANSPARENT,
                        Stroke::new(1.6_f32, ACC),
                    ));
                    let b = node(target, j, BLUE);
                    if ui
                        .interact(b, Id::new(("node", k)), Sense::click())
                        .on_hover_text(&g.names[j])
                        .clicked()
                    {
                        next = Some(j)
                    }
                }
                node(root, self.id, ACC);
                if edges.is_empty() {
                    text(
                        &p,
                        r.center(),
                        "No connections in this direction",
                        15.,
                        SOFT,
                    );
                }
                ui.horizontal(|ui| {
                    sub(
                        ui,
                        &format!(
                            "{} LINKS  /  PAGE {} OF {}",
                            edges.len(),
                            self.page + 1,
                            pages
                        ),
                    );
                    if pages > 1 {
                        if ui.button("Previous").clicked() {
                            self.page = self.page.saturating_sub(1)
                        }
                        if ui.button("Next").clicked() {
                            self.page = (self.page + 1).min(pages - 1)
                        }
                    }
                });
                if let Some(id) = next {
                    self.id = id;
                    self.page = 0;
                }
            });
        });
    }
}
use eframe::egui::*;
use std::path::Path;

const BG: Color32 = Color32::from_rgb(13, 14, 19);
const PANEL: Color32 = Color32::from_rgb(25, 26, 34);
const SOFT: Color32 = Color32::from_rgb(182, 174, 196);
const WHITE: Color32 = Color32::from_rgb(235, 241, 252);

fn button(ui: &mut Ui, name: &str, highlighted: bool) -> bool {
    ui.add(
        Button::new(
            RichText::new(name)
                .strong()
                .size(14.)
                .color(if highlighted { BG } else { WHITE }),
        )
        .fill(if highlighted {
            ACC
        } else {
            Color32::from_rgb(48, 44, 59)
        })
        .corner_radius(18)
        .min_size(vec2(94., 34.)),
    )
    .clicked()
}
fn text(p: &Painter, pt: Pos2, s: impl ToString, size: f32, color: Color32) {
    p.text(
        pt,
        Align2::LEFT_CENTER,
        s,
        FontId::proportional(size),
        color,
    );
}
fn heading(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).size(19.).color(WHITE).strong());
}
fn sub(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).monospace().color(SOFT));
}
fn brand(ui: &mut Ui, tag: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
    for (i, h) in BARS.iter().enumerate() {
        let x = r.left() + i as f32 * 8.;
        let rect = Rect::from_center_size(pos2(x + 4., r.center().y), vec2(5., *h));
        ui.painter().rect_filled(rect, 3, ACC);
    }

    sub(ui, tag.trim_start_matches(" / "));
}
fn panel() -> Frame {
    Frame::new()
        .inner_margin(18)
        .fill(PANEL)
        .stroke(Stroke::new(1_f32, Color32::from_rgb(47, 48, 60)))
        .corner_radius(16)
}
fn metrics(ui: &mut Ui, data: [(&str, String); 3]) {
    ui.columns(3, |cols| {
        for (i, (title, value)) in data.into_iter().enumerate() {
            let ui = &mut cols[i];
            column(ui, |ui| {
                ui.set_min_width(ui.available_width());
                sub(ui, title);
                ui.add_space(3.);
                ui.label(RichText::new(value).size(29.).strong().color(if i == 0 {
                    ACC
                } else {
                    WHITE
                }));
            });
        }
    });
}
fn save(name: &str, contents: &str, status: &mut String) {
    #[cfg(test)]
    let dest = Some(std::env::temp_dir().join(format!("repolens-{}-{name}", std::process::id())));
    #[cfg(not(test))]
    let dest = rfd::FileDialog::new().set_file_name(name).save_file();
    if let Some(path) = dest {
        *status = match std::fs::write(&path, contents) {
            Ok(_) => format!("Saved {}", path.display()),
            Err(e) => e.to_string(),
        };
    }
}
fn read(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut s = String::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(8_388_609)
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())?;
    if s.len() > 8_388_608 {
        return Err("File exceeds 8 MiB".into());
    }
    Ok(s)
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.screen(ctx)
    }
}
impl App {
    fn screen(&mut self, ctx: &Context) {
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            self.load(&p)
        }
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(18))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(10., 8.);
                ui.spacing_mut().button_padding = vec2(10., 6.);
                ui.spacing_mut().interact_size.y = 26.;
                banner(ui, &mut self.tools.page);
                ui.add_space(6.);
                ScrollArea::vertical()
                    .id_salt(("workspace", self.tools.page))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if self.tools.page == 3 {
                            board(
                                ui,
                                &mut self.tools.cache,
                                &self.g,
                                &mut self.tools.view,
                                &mut self.status,
                            )
                        } else if self.tools.page == 0 {
                            self.draw(ui)
                        } else {
                            self.tools(ui)
                        }
                    });
                ui.add_space(6.);
                ui.colored_label(ACC, &self.status);
            });
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1160., 973.])
            .with_min_inner_size([980., 730.])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        NAME,
        options,
        Box::new(|cc| {
            let mut v = Visuals::dark();
            v.override_text_color = Some(WHITE);
            v.selection.bg_fill = Color32::from_rgb(64, 61, 86);
            v.widgets.inactive.bg_fill = Color32::from_rgb(39, 40, 52);
            cc.egui_ctx.set_visuals(v);
            let mut a = App::default();
            a.tools.view.right = 1;
            if let Some(p) = std::env::args_os().nth(1) {
                match p.to_str() {
                    Some("--compare") => {
                        a.tools.page = 3;
                        a.tools.view.right = 1;
                    }
                    Some("--analysis") => a.tools.page = 1,
                    Some("--tools") => a.tools.page = 2,
                    _ => a.load(p.as_ref()),
                }
            }
            Ok(Box::new(a))
        }),
    )
}
fn column(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    panel().show(ui, |ui| {
        ui.vertical(body);
    });
}

include!("studio.rs");
#[cfg(test)]
mod journey;
