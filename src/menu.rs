use crate::runtime::{Waypoint, Waypoints};
#[derive(Clone)]
pub enum Action {
    Toggle(usize, Waypoint),
    Ask(usize, Waypoint),
    Confirm(usize, Waypoint),
    Cancel,
    Group,
    Close,
    Scroll(isize),
}
#[derive(Default)]
pub struct Menu {
    pub hits: Vec<([f32; 4], Action)>,
    pub pending: Option<(usize, Waypoint)>,
    pub offset: usize,
    pub limit: usize,
    pub close: bool,
    pub error: bool,
}
pub fn inside([x, y, w, h]: [f32; 4], [a, b]: [f32; 2]) -> bool {
    a >= x && a < x + w && b >= y && b < y + h
}
impl Menu {
    pub fn scroll(&mut self, delta: isize) {
        if self.pending.is_none() {
            self.offset = self.offset.saturating_add_signed(delta).min(self.limit);
            self.hits.clear();
        }
    }
    pub fn apply(&mut self, w: &mut Waypoints, a: Action) -> bool {
        self.hits.clear();
        match a {
            Action::Close => self.close = true,
            Action::Scroll(d) => self.scroll(d),
            Action::Group => {
                self.offset = 0;
                return w.click(4);
            }
            Action::Cancel => self.pending = None,
            Action::Ask(i, item) => {
                if w.list.get(i) == Some(&item) {
                    self.pending = Some((i, item))
                }
            }
            Action::Toggle(i, item) => {
                if w.list.get(i) == Some(&item) {
                    w.list[i].shown = !item.shown;
                    return true;
                }
            }
            Action::Confirm(i, item) => {
                if self.pending.take() == Some((i, item.clone())) && w.list.get(i) == Some(&item) {
                    w.list.remove(i);
                    return true;
                }
            }
        }
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn click_actions_survive_reload() {
        let mut w = Waypoints::load(None, None);
        w.put("Home", (1, 2, 3), "minecraft:overworld", None);
        w.put("Home", (4, 5, 6), "minecraft:the_end", None);
        let mut m = Menu::default();
        let item = w.list[1].clone();
        assert!(m.apply(&mut w, Action::Toggle(1, item)));
        let mut w = crate::runtime::decode(&w.encode()).unwrap();
        assert!(w.list[0].shown && !w.list[1].shown);
        let item = w.list[1].clone();
        assert!(m.apply(&mut w, Action::Toggle(1, item)));
        let item = w.list[1].clone();
        m.apply(&mut w, Action::Ask(1, item.clone()));
        m.apply(&mut w, Action::Cancel);
        assert!(!m.apply(&mut w, Action::Confirm(1, item.clone())));
        m.apply(&mut w, Action::Ask(1, item.clone()));
        assert!(m.apply(&mut w, Action::Confirm(1, item)));
        let w = crate::runtime::decode(&w.encode()).unwrap();
        assert_eq!(w.list.len(), 1);
        assert_eq!(w.list[0].x, 1);
    }
    #[test]
    fn scroll_and_stale_confirmation() {
        let mut m = Menu {
            limit: 4,
            ..Default::default()
        };
        m.scroll(8);
        assert_eq!(m.offset, 4);
        m.scroll(-8);
        assert_eq!(m.offset, 0);
        let mut w = Waypoints::load(None, None);
        w.put("Home", (1, 2, 3), "minecraft:overworld", None);
        let item = w.list[0].clone();
        m.apply(&mut w, Action::Ask(0, item.clone()));
        w.list[0].name = "Changed".into();
        assert!(!m.apply(&mut w, Action::Confirm(0, item)));
        assert_eq!(w.list.len(), 1);
    }
}
