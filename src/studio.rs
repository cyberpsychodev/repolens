fn banner(ui: &mut Ui, page: &mut usize) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 166.), Sense::hover());
    let p = ui.painter_at(r);
    let sun = pos2(r.left() + r.width() * SUN, r.top() + 65.);
    let mut sky = Mesh::default();
    for j in 0..=12 {
        for i in 0..=80 {
            let pos = r.min + vec2(i as f32 * r.width() / 80., j as f32 * r.height() / 12.);
            let glow = (-((pos.x - sun.x) / 260.).powi(2) - ((pos.y - sun.y) / 140.).powi(2)).exp();
            let rgb = |v: u8, b: f32| (b + glow * v as f32 * 0.72) as u8;
            sky.colored_vertex(
                pos,
                Color32::from_rgb(rgb(ACC.r(), 27.), rgb(ACC.g(), 21.), rgb(ACC.b(), 42.)),
            );
            let k = j * 81 + i;
            if i > 0 && j > 0 {
                sky.add_triangle(k - 82, k - 81, k);
                sky.add_triangle(k - 82, k, k - 1);
            }
        }
    }
    p.add(Shape::mesh(sky));
    for i in 0..92 {
        let x = ((i * 317) % 997) as f32 / 997.;
        if x > 0.38 {
            p.circle_filled(
                r.min + vec2(x * r.width(), ((i * i * 13) % 113) as f32),
                if i % 5 == 0 { 1.4 } else { 0.7 },
                Color32::from_white_alpha(155),
            );
        }
    }
    for i in (1..=14).rev() {
        p.circle_filled(sun, 32. + i as f32 * 3., Color32::from_white_alpha(4));
    }
    p.circle_filled(sun, 32., Color32::from_rgb(255, 235, 214));
    p.circle_stroke(sun, 47., Stroke::new(1_f32, Color32::from_white_alpha(100)));
    for layer in 0..4 {
        let l = layer as f32;
        let mut m = Mesh::default();
        for i in 0..=400 {
            let t = i as f32 / 400.;
            let x = r.left() + r.width() * t;
            let f = t * 18. + l * 3. + SUN * 21.;
            let y = r.top()
                + 92.
                + l * 20.
                + (f.sin() * 17.
                    + (f * 2.4).cos() * 8.
                    + (f * 8.).sin() * 3.
                    + (f * 31.).sin() * 1.5)
                    * ((t - 0.32) * 6.).clamp(0., 1.);
            let lit = (1. - (t - SUN).abs() * 2.).max(0.) * (3. - l) / 6.;
            let c = Color32::from_rgb(
                19 + (lit * ACC.r() as f32) as u8,
                16 + (lit * ACC.g() as f32) as u8,
                28 + (lit * ACC.b() as f32) as u8,
            );
            m.colored_vertex(pos2(x, y.min(r.bottom())), c);
            m.colored_vertex(pos2(x, r.bottom()), BG);
            if i > 0 {
                let k = i * 2;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k, k + 1);
            }
        }
        p.add(Shape::mesh(m));
    }
    let origin = r.min + vec2(87., 0.);
    text(&p, origin + vec2(0., 28.), TAG, 13., ACC);
    text(&p, origin + vec2(0., 67.), NAME, 38., WHITE);
    text(&p, origin + vec2(0., 102.), INTRO, 15., WHITE);
    p.rect_filled(
        Rect::from_min_size(r.min + vec2(15., 12.), vec2(50., 142.)),
        24,
        Color32::from_black_alpha(85),
    );
    for (i, label) in TABS.iter().enumerate() {
        let c = r.min + vec2(40., 37. + 46. * i as f32);
        let resp = ui
            .interact(
                Rect::from_center_size(c, Vec2::splat(39.)),
                Id::new(("rail", i)),
                Sense::click(),
            )
            .on_hover_text(*label);
        if resp.clicked() {
            *page = i
        }
        let active = *page == i;
        if active || resp.hovered() {
            p.circle_filled(c, 18., if active { ACC } else { PANEL });
        }
        let color = if active { BG } else { WHITE };
        for j in 0..3 {
            let a = c + vec2(-7., j as f32 * 5. - 5.);
            match i {
                0 => {
                    p.line_segment(
                        [a, a + vec2(14. - j as f32 * 2., 0.)],
                        Stroke::new(2_f32, color),
                    );
                }
                1 => {
                    p.rect_filled(
                        Rect::from_min_size(
                            c + vec2(j as f32 * 6. - 7., -2. - j as f32 * 3.),
                            vec2(3., 9. + j as f32 * 3.),
                        ),
                        1,
                        color,
                    );
                }
                _ => {
                    p.line_segment([a, a + vec2(14., 0.)], Stroke::new(1_f32, color));
                    p.circle_filled(a + vec2(if j == 1 { 10. } else { 4. }, 0.), 2.5, color);
                }
            }
        }
        let width = 139.;
        let rect = Rect::from_min_size(
            origin + vec2(i as f32 * (width + 8.), 123.),
            vec2(width, 31.),
        );
        if ui
            .put(
                rect,
                Button::new(
                    RichText::new(*label)
                        .color(if active { BG } else { WHITE })
                        .strong(),
                )
                .fill(if active {
                    ACC
                } else {
                    Color32::from_rgb(49, 44, 62)
                })
                .corner_radius(16),
            )
            .clicked()
        {
            *page = i
        }
    }
}
const SUN: f32 = 0.74;
const TAG: &str = "CARGO    /    DEPENDENCY ATLAS";
const INTRO: &str = "Trace the crates behind your build.";
const TABS: [&str; 3] = ["Graph", "Audit", "Path finder"];
#[derive(Default)]
struct Tools {
    page: usize,
    filter: usize,
    target: String,
    pins: Vec<usize>,
}
impl App {
    fn tools(&mut self, ui: &mut Ui) {
        let g = &self.g;
        let start = self.id;
        heading(ui, &format!("Selected   /   {}", g.names[start]));
        ui.horizontal(|ui| {
            if button(ui, "Pin / unpin", false) {
                if self.tools.pins.contains(&start) {
                    self.tools.pins.retain(|x| *x != start)
                } else {
                    self.tools.pins.push(start)
                }
            }
            if button(ui, "Copy package", false) {
                ui.ctx().copy_text(g.names[start].clone())
            }
            if button(ui, "Jump to root", false) {
                self.id = g.root();
                self.page = 0;
            }
        });
        ui.separator();
        if self.tools.page == 1 {
            let mut names = std::collections::HashMap::new();
            for n in &g.names {
                *names.entry(n.split_whitespace().next()).or_insert(0) += 1;
            }
            let mut rows: Vec<_> = (0..g.names.len()).collect();
            ui.horizontal_wrapped(|ui| {
                for (i, t) in [
                    "Most used",
                    "Most imports",
                    "Leaf crates",
                    "Roots",
                    "Multi-version",
                    "Pinned",
                    "Downstream",
                ]
                .iter()
                .enumerate()
                {
                    ui.selectable_value(&mut self.tools.filter, i, *t);
                }
            });
            match self.tools.filter {
                0 => rows.sort_by_key(|i| std::cmp::Reverse(g.users[*i].len())),
                1 => rows.sort_by_key(|i| std::cmp::Reverse(g.deps[*i].len())),
                2 => rows.retain(|i| g.deps[*i].is_empty()),
                3 => rows.retain(|i| g.users[*i].is_empty()),
                4 => rows.retain(|i| names[&g.names[*i].split_whitespace().next()] > 1),
                5 => rows.clone_from(&self.tools.pins),
                _ => {
                    let mut seen = vec![false; g.names.len()];
                    let mut stack = vec![start];
                    while let Some(i) = stack.pop() {
                        if !seen[i] {
                            seen[i] = true;
                            stack.extend(g.users[i].iter().copied());
                        }
                    }
                    rows.retain(|i| *i != start && seen[*i]);
                }
            }
            ui.horizontal(|ui| {
                sub(ui, &format!("{} MATCHES", rows.len()));
                if button(ui, "Export TSV", false) {
                    let mut out = String::from("package\timports\tusers\n");
                    for i in &rows {
                        out += &format!(
                            "{}\t{}\t{}\n",
                            g.names[*i],
                            g.deps[*i].len(),
                            g.users[*i].len()
                        )
                    }
                    save("audit.tsv", &out, &mut self.status)
                }
            });
            ScrollArea::vertical().max_height(330.).show(ui, |ui| {
                for i in rows {
                    if ui
                        .selectable_label(
                            i == start,
                            format!(
                                "{}    ·    {} imports    /    {} users",
                                g.names[i],
                                g.deps[i].len(),
                                g.users[i].len()
                            ),
                        )
                        .clicked()
                    {
                        self.id = i;
                        self.page = 0;
                    }
                }
            });
        } else {
            sub(
                ui,
                "SHORTEST IMPORT CHAIN    /    FIRST 50 MATCHES  /  CLICK TO COPY",
            );
            ui.text_edit_singleline(&mut self.tools.target);
            let query = self.tools.target.to_lowercase();
            ScrollArea::vertical().max_height(400.).show(ui, |ui| {
                for (i, n) in g
                    .names
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.to_lowercase().contains(&query))
                    .take(50)
                {
                    if let Some(chain) = g.path(start, i) {
                        let label = chain
                            .iter()
                            .map(|j| g.names[*j].as_str())
                            .collect::<Vec<_>>()
                            .join(" → ");
                        if ui.link(label.clone()).clicked() {
                            ui.ctx().copy_text(label)
                        }
                    } else {
                        ui.label(format!("{n}    /    unreachable"));
                    }
                }
            });
        }
    }
}
