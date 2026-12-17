use super::*;
#[derive(Default)]
struct Driver {
    ctx: Context,
    app: App,
    labels: Vec<(String, Pos2)>,
    copied: String,
    clock: f64,
}
impl Driver {
    fn step(&mut self, events: Vec<Event>) {
        self.clock += 0.25;
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1400., 2600.))),
            time: Some(self.clock),
            events,
            ..Default::default()
        };
        let out = self.ctx.run(raw, |ctx| self.app.screen(ctx));
        for cmd in out.platform_output.commands {
            if let OutputCommand::CopyText(t) = cmd {
                self.copied = t
            }
        }
        self.labels = out
            .shapes
            .iter()
            .filter_map(|s| {
                if let Shape::Text(t) = &s.shape {
                    Some((t.galley.text().into(), t.visual_bounding_rect().center()))
                } else {
                    None
                }
            })
            .collect();
    }
    fn find(&self, label: &str) -> Pos2 {
        self.labels
            .iter()
            .rev()
            .find(|(s, _)| s.trim() == label)
            .unwrap_or_else(|| {
                panic!(
                    "missing {label}, {:?}",
                    self.labels
                        .iter()
                        .take(25)
                        .map(|x| &x.0)
                        .collect::<Vec<_>>()
                )
            })
            .1
    }
    fn tap(&mut self, pos: Pos2) {
        self.step(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.step(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }])
        }
        self.step(vec![]);
        self.step(vec![])
    }
    fn click(&mut self, label: &str) {
        self.tap(self.find(label))
    }
    fn drag(&mut self, label: &str) {
        let pos = self.find(label);
        self.step(vec![Event::PointerMoved(pos)]);
        self.step(vec![Event::PointerButton {
            pos,
            pressed: true,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        }]);
        let end = pos + vec2(14., 0.);
        self.step(vec![Event::PointerMoved(end)]);
        self.step(vec![Event::PointerButton {
            pos: end,
            pressed: false,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        }]);
        self.step(vec![]);
    }
    fn save(&mut self, label: &str) {
        self.app.status.clear();
        self.click(label);
        let file = self.app.status.strip_prefix("Saved ").expect("file saved");
        assert!(std::fs::metadata(file).unwrap().len() > 0);
        std::fs::remove_file(file).unwrap();
    }
}
#[test]
fn desktop_journey() {
    let mut d = Driver::default();
    d.app.tools.view.right = 1;
    d.step(vec![]);
    d.step(vec![]);
    d.click("Example");
    d.click("Open lockfile");
    d.save("Export DOT");
    d.click("Used by");
    assert!(d.app.reverse);
    d.click("Dependencies");
    d.click("Filter by crate or version");
    d.step(vec![Event::Text("engine".into())]);
    assert_eq!(d.app.query, "engine");
    d.click("engine 1.0.0");
    assert_eq!(d.app.id, 1);
    d.click("Audit");
    d.click("Pin / unpin");
    assert!(!d.app.tools.pins.is_empty());
    d.click("Copy package");
    assert!(!d.copied.is_empty());
    d.click("Jump to root");
    for (i, l) in [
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
        d.click(l);
        assert_eq!(d.app.tools.filter, i)
    }
    d.click("Most imports");
    d.save("Export TSV");
    d.click("Path finder");
    let n = d.app.g.names[d.app.id].clone();
    d.click(&n);
    assert_eq!(d.copied, n);
    d.click("Compare");
    assert_eq!(d.app.tools.page, 3);
    for g in compare::GROUPS {
        d.click(g);
        assert_eq!(d.app.tools.view.group, g);
        d.click(g);
    }
    d.click("Clear filters");
    let data = &d.app.g;
    let rows = compare::compare(data, 0, 1).unwrap();
    for r in &rows {
        let p = d.find(r.title);
        d.tap(pos2(18. + 1364. * 0.024, p.y));
        assert!(
            d.app.tools.view.stars.iter().any(|s| s == r.title),
            "{}",
            r.title
        );
    }
    d.click("Starred");
    assert!(d.app.tools.view.only);
    d.click("Swap");
    assert_eq!(d.app.tools.view.left, 1);
    d.click("Copy table");
    assert_eq!(d.copied.lines().count(), 32);
    d.save("CSV");
    d.save("Markdown");
    for (i, label) in [
        "All values",
        "Changed",
        "Increased",
        "Decreased",
        "Undefined",
    ]
    .windows(2)
    .enumerate()
    {
        d.click(label[0]);
        d.click(label[1]);
        assert_eq!(d.app.tools.view.mode, i + 1)
    }
    d.click("Clear filters");
    d.click("By group");
    d.click("A to Z");
    d.click("A to Z");
    d.click("Largest %");
    assert_eq!(d.app.tools.view.order, 2);
    d.drag("Top 0");
    assert!(d.app.tools.view.limit > 0);
    d.drag("Min 0%");
    assert!(d.app.tools.view.threshold > 0.);
    d.click("Clear filters");
    d.click("Find metrics");
    d.step(vec![Event::Text("check".into())]);
    assert_eq!(d.app.tools.view.query, "check");
    d.click("Exclude");
    d.step(vec![Event::Text("test".into())]);
    assert_eq!(d.app.tools.view.omit, "test");
    d.click("Clear filters");
    assert!(d.app.tools.view.query.is_empty());
}
