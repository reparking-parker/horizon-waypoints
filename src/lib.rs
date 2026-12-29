mod menu;
mod panel;
thread_local! { static MENU:RefCell<menu::Menu>=RefCell::default(); }
mod runtime;
use mod_api::{
    self, ClientHost, ClientTickPostEvent, Command, CommandEvent, Flow, GuiRenderPostEvent, Hooks,
    KeyRegistration, RegisterClientCommandsEvent, Registrar, RegistrationContext, Text,
};
use runtime as m;
use std::cell::RefCell;
thread_local! {
 static STATE:RefCell<Option<m::Waypoints>>=const{RefCell::new(None)};
 static LAST:RefCell<Option<m::Here>>=const{RefCell::new(None)};
}
const FILE: &str = "waypoints-v1.txt";
fn read(h: &dyn ClientHost) -> Result<m::Waypoints, String> {
    let fs = h.data_files();
    let path = mod_api::ConfigPath::new(FILE).unwrap();
    if fs.stat(&path).map_err(|e| format!("{e:?}"))?.is_some() {
        let bytes = fs.read(&path).map_err(|e| format!("{e:?}"))?;
        return m::decode(&bytes);
    }
    let dir = h
        .instance_dir()
        .join("horizon-mods/.horizon-mod-data/waypoints");
    m::legacy(&dir)
}
thread_local! {static FAILED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
fn ready(h: &mut dyn ClientHost) -> bool {
    if STATE.with_borrow(Option::is_some) {
        return true;
    }
    if FAILED.get() {
        return false;
    }
    match read(h) {
        Ok(w) => {
            STATE.set(Some(w));
            true
        }
        Err(err) => {
            FAILED.set(true);
            let _=h.chat_line(Text::literal(format!("Waypoints: cannot load ({err}). Saving disabled to protect your data. Reconnect to retry.")));
            false
        }
    }
}
fn with<T>(_h: &dyn ClientHost, f: impl FnOnce(&mut m::Waypoints) -> T) -> T {
    STATE.with_borrow_mut(|s| f(s.as_mut().expect("loaded before use")))
}
fn persist(h: &dyn ClientHost) -> Result<(), String> {
    let bytes = with(h, |w| w.encode());
    let path = mod_api::ConfigPath::new(FILE).unwrap();
    let fs = h.data_files();
    fs.write(&path, &bytes)
        .map_err(|e| format!("{e:?}"))
        .and_then(|_| {
            let saved = fs.read(&path).map_err(|e| format!("{e:?}"))?;
            if saved == bytes {
                Ok(())
            } else {
                Err("read-back mismatch".into())
            }
        })
}
fn save(h: &mut dyn ClientHost) {
    if let Err(err) = persist(h) {
        let _ = h.chat_line(Text::literal(format!(
            "Waypoints: save unconfirmed ({err}). Copy coordinates before leaving!"
        )));
    }
}
fn here(h: &dyn ClientHost) -> Option<m::Here> {
    let p = h.local_player()?;
    let [x, y, z] = p.entity().position(h)?;
    Some(m::Here {
        x,
        y,
        z,
        dim: p.dimension(h)?.to_string(),
    })
}
#[derive(Default)]
struct Mod;
#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for [id, label, key] in [m::ADD_KEY, m::LIST_KEY] {
            r.register_key_mapping(KeyRegistration::new(id, key).label(label));
        }
    }
    fn register_client_commands(
        &self,
        _: &mut dyn ClientHost,
        e: &mut RegisterClientCommandsEvent<'_>,
    ) {
        e.commands.push(Command::new("wp"));
        e.commands.push(Command::new("wp <text>"));
    }
    fn command(&self, h: &mut dyn ClientHost, e: &mut CommandEvent<'_>) -> Flow {
        let (cmd, args) = e.command.split_once(' ').unwrap_or((e.command, ""));
        if cmd != "wp" {
            return Flow::Continue;
        }
        if !ready(h) {
            return Flow::Cancel;
        }
        if args.split_whitespace().next() == Some("settings") {
            if let Some(i) = args
                .split_whitespace()
                .nth(1)
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|i| i.checked_sub(1))
                && with(h, |w| w.click(i))
            {
                save(h)
            }
            for (i, line) in with(h, |w| w.page()).iter().enumerate() {
                let _ = h.chat_line(Text::literal(format!("/wp settings {} - {line}", i + 1)));
            }
            return Flow::Cancel;
        }
        let out = with(h, |w| w.run(args, here(h).as_ref()));
        if out.changed {
            save(h)
        }
        for line in out.chat {
            let _ = h.chat_line(Text::literal(line));
        }
        if let Some(send) = out.send
            && let Err(err) = h.send_chat(&send)
        {
            let _ = h.chat_line(Text::literal(err));
        }
        Flow::Cancel
    }
    fn client_disconnecting(&self, _: &dyn ClientHost, _: &mut mod_api::ClientDisconnectingEvent) {
        LAST.set(None);
        MENU.set(Default::default());
        STATE.set(None);
        FAILED.set(false);
    }
    fn client_tick_post(&self, h: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let Some(at) = here(h) else {
            LAST.set(None);
            return;
        };
        if !ready(h) {
            return;
        }
        match h.local_player().and_then(|p| p.entity().is_alive(h)) {
            Some(false) => {
                if let Some(last) = LAST.take()
                    && last.dim == at.dim
                    && let Some(line) = with(h, |w| w.died(&last))
                {
                    save(h);
                    let _ = h.chat_line(Text::literal(line));
                }
                return;
            }
            Some(true) => LAST.set(here(h)),
            None => return,
        }
        if h.consume_click(m::ID, "add") {
            let line = with(h, |w| w.put("", at.block(), &at.dim, None));
            save(h);
            let _ = h.chat_line(Text::literal(line));
        }
        if h.consume_click(m::ID, "menu") && h.playing() {
            MENU.set(Default::default());
            h.mod_screen_open(m::ID);
        }
    }
    fn client_tick_pre(&self, h: &mut dyn ClientHost, _: &mut mod_api::ClientTickPreEvent) {
        if MENU.with_borrow_mut(|ui| std::mem::take(&mut ui.close)) && h.mod_screen() == Some(m::ID)
        {
            h.mod_screen_close(m::ID);
        }
    }
    fn screen_render_post(&self, h: &dyn ClientHost, e: &mut mod_api::ScreenRenderPostEvent<'_>) {
        if h.mod_screen() != Some(m::ID) {
            return;
        }
        STATE.with_borrow(|s| {
            if let Some(w) = s {
                MENU.with_borrow_mut(|ui| panel::render(e.draw, e.screen.mouse, ui, w))
            }
        });
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() != Some(m::ID) || e.button != 0 {
            return Flow::Continue;
        }
        let changed = MENU.with_borrow_mut(|ui| {
            let Some((_, action)) = ui
                .hits
                .iter()
                .find(|(rect, _)| menu::inside(*rect, e.screen.mouse))
                .cloned()
            else {
                return false;
            };
            STATE.with_borrow_mut(|s| s.as_mut().is_some_and(|w| ui.apply(w, action)))
        });
        if changed {
            let failed = persist(h).is_err();
            MENU.with_borrow_mut(|ui| ui.error = failed);
        }
        Flow::Cancel
    }
    fn screen_mouse_scrolled_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut mod_api::ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() != Some(m::ID) {
            return Flow::Continue;
        }
        if e.scroll[1] != 0. {
            MENU.with_borrow_mut(|ui| ui.scroll(if e.scroll[1] > 0. { -1 } else { 1 }));
        }
        Flow::Cancel
    }
    fn gui_render_post(&self, host: &dyn ClientHost, e: &mut GuiRenderPostEvent<'_>) {
        if e.gui_hidden || STATE.with_borrow(Option::is_none) {
            return;
        }
        let Some(c) = host.camera() else { return };
        let batch = &mut *e.batch;
        let [w, h] = batch.size();
        let eye = c.position;
        let project = |d| m::project(&c.view, &c.projection, d, w, h);
        let (size, labels, mut marks) = with(host, |wp| {
            let s = &wp.settings;
            if !s.markers {
                return (0, m::LABELS[s.labels], Vec::new());
            }
            let marks: Vec<(f32, f32, f64, String, u32)> = wp
                .markers(&c.dimension)
                .filter_map(|m| {
                    let d = [
                        f64::from(m.x) + 0.5 - eye[0],
                        f64::from(m.y) + 1.0 - eye[1],
                        f64::from(m.z) + 0.5 - eye[2],
                    ];
                    let (x, y) = project(d)?;
                    let far = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    Some((x, y, far, m.name.clone(), m.rgb()))
                })
                .collect();
            (m::MARKER_SIZES[s.size].0, m::LABELS[s.labels], marks)
        });
        // Farthest first, so the nearest draw on top.
        marks.sort_by(|a, b| b.2.total_cmp(&a.2));
        let marks = &marks[marks.len().saturating_sub(500)..];
        for (x, y, _, _, rgb) in marks {
            for (left, top, width) in m::diamond(size) {
                let rect = [(x + left).round(), (y + top).round(), width, 1.0];
                batch.fill(rect, m::MARKER_ALPHA << 24 | rgb);
            }
        }
        let off = |x: f32, y: f32| (x - w / 2.0).hypot(y - h / 2.0);
        let named: Vec<&(f32, f32, f64, String, u32)> = match labels {
            "All" => marks.iter().collect(),
            "Off" => Vec::new(),
            _ => marks
                .iter()
                .filter(|m| off(m.0, m.1) <= m::LABEL_RADIUS)
                .min_by(|a, b| off(a.0, a.1).total_cmp(&off(b.0, b.1)))
                .into_iter()
                .collect(),
        };
        for (x, y, far, name, rgb) in named {
            let text = format!("{name} {far:.0} m");
            let tw = batch.text_width(&text);
            batch.text(
                &text,
                [(x - tw / 2.0).round(), (y + size as f32 + 3.0).round()],
                0xff000000 | *rgb,
                true,
            );
        }
    }
}
