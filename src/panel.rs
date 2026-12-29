use crate::{
    menu::{Action, Menu, inside},
    runtime::Waypoints,
};
use mod_api::DrawContext;
struct Panel<'a> {
    d: &'a mut dyn DrawContext,
    mouse: [f32; 2],
    m: &'a mut Menu,
}
impl Panel<'_> {
    fn label(&mut self, text: &str, x: f32, y: f32, width: f32, color: u32) {
        let mut s = text.to_owned();
        if self.d.text_width(&s) > width {
            while !s.is_empty() && self.d.text_width(&s) + self.d.text_width("...") > width {
                s.pop();
            }
            s.push_str("...");
        }
        self.d.text(&s, [x, y], color, true);
    }
    fn button(&mut self, r: [f32; 4], label: &str, a: Action, color: u32) {
        let [x, y, w, h] = r;
        self.d.fill(
            r,
            if inside(r, self.mouse) {
                0xff516782
            } else {
                0xff334357
            },
        );
        self.d.fill([x, y + h - 1., w, 1.], 0xff101720);
        let tw = self.d.text_width(label);
        self.label(
            label,
            x + ((w - tw) / 2.).floor().max(3.),
            y + ((h - 8.) / 2.).floor(),
            w - 6.,
            color,
        );
        self.m.hits.push((r, a));
    }
}
pub fn render(d: &mut dyn DrawContext, mouse: [f32; 2], m: &mut Menu, w: &Waypoints) {
    let [sw, sh] = d.size();
    let width = (sw - 12.).min(390.);
    let rows = (((sh - 82.) / 27.).floor() as usize).clamp(1, 10);
    let height = 70. + rows as f32 * 27.;
    let x = ((sw - width) / 2.).floor();
    let y = ((sh - height) / 2.).floor();
    m.hits.clear();
    d.fill([0., 0., sw, sh], 0x99050a10);
    d.fill([x, y, width, height], 0xff141e2a);
    d.fill([x, y, width, 2.], 0xff72dcc6);
    let mut p = Panel { d, mouse, m };
    let white = 0xffffffff;
    let muted = 0xffb6c6d7;
    let red = 0xffffa29c;
    let mint = 0xff88f2cf;
    if let Some((i, item)) = p.m.pending.clone() {
        let mid = y + height / 2.;
        p.label("Delete waypoint?", x + 10., mid - 36., width - 20., red);
        p.label(&item.name, x + 10., mid - 21., width - 20., white);
        p.label(&details(&item), x + 10., mid - 9., width - 20., muted);
        p.button(
            [x + width / 2. + 4., mid + 10., 76., 20.],
            "Cancel",
            Action::Cancel,
            white,
        );
        p.button(
            [x + width / 2. - 80., mid + 10., 76., 20.],
            "Delete",
            Action::Confirm(i, item),
            red,
        );
        return;
    }
    let ids = w.in_group();
    let count = ids.len();
    p.m.limit = count.saturating_sub(rows);
    p.m.offset = p.m.offset.min(p.m.limit);
    let start = p.m.offset;
    p.label(
        &format!("Waypoints ({count})"),
        x + 8.,
        y + 11.,
        width * 0.46,
        white,
    );
    p.button(
        [x + width * 0.48, y + 6., width * 0.52 - 6., 19.],
        &format!("Group: {}", w.settings.group),
        Action::Group,
        mint,
    );
    if count == 0 {
        p.label(
            "Press B in game to add a waypoint.",
            x + 9.,
            y + 36.,
            width - 18.,
            muted,
        );
    }
    for (row, &i) in ids.iter().skip(start).take(rows).enumerate() {
        let item = &w.list[i];
        let top = y + 29. + row as f32 * 27.;
        p.d.fill([x + 5., top, width - 10., 25.], 0xff202e3d);
        p.d.fill([x + 5., top, 3., 25.], 0xff000000 | item.rgb());
        p.label(
            &item.name,
            x + 13.,
            top + 3.,
            width - 124.,
            if item.shown { white } else { muted },
        );
        p.label(&details(item), x + 13., top + 14., width - 124., muted);
        p.button(
            [x + width - 106., top + 3., 44., 19.],
            if item.shown { "Hide" } else { "Show" },
            Action::Toggle(i, item.clone()),
            mint,
        );
        p.button(
            [x + width - 59., top + 3., 50., 19.],
            "Delete",
            Action::Ask(i, item.clone()),
            red,
        );
    }
    let bottom = y + height - 25.;
    if p.m.error {
        p.label(
            "Save failed - copy coordinates",
            x + 7.,
            bottom - 11.,
            width - 14.,
            red,
        );
    }
    if start > 0 {
        p.button(
            [x + 6., bottom, 42., 19.],
            "Prev",
            Action::Scroll(-(rows as isize)),
            white,
        );
    }
    if start < p.m.limit {
        p.button(
            [x + 51., bottom, 42., 19.],
            "Next",
            Action::Scroll(rows as isize),
            white,
        );
    }
    if count > rows {
        p.label(
            &format!("{}-{} / {count}", start + 1, start + rows),
            x + 99.,
            bottom + 6.,
            width - 170.,
            muted,
        );
    }
    p.button(
        [x + width - 64., bottom, 58., 19.],
        "Done",
        Action::Close,
        white,
    );
}
fn details(w: &crate::runtime::Waypoint) -> String {
    let dim = match w.dim.as_str() {
        "minecraft:overworld" => "Overworld",
        "minecraft:the_nether" => "Nether",
        "minecraft:the_end" => "End",
        other => other,
    };
    format!("{}, {}, {}  {}", w.x, w.y, w.z, dim)
}
