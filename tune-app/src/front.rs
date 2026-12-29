//! Puts what `view.rs` says into the window. Rows that stay are changed in place, so that news never swallow a click or the focus.
use crate::made::*;
use crate::view::{Nav, Tile, View};
use slint::{Image, Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// A picture has been asked for, has come, or cannot be had.
enum Pic { Asked, Here(Image), No }

#[derive(Default)]
struct Rows { groups: Rc<VecModel<GroupRow>>, tips: Rc<VecModel<TipRow>>, shelves: Rc<VecModel<ShelfRow>>, acts: Rc<VecModel<ActRow>>, facts: Rc<VecModel<PairRow>>, shots: Rc<VecModel<ShotRow>>, steps: Rc<VecModel<SharedString>>, about: Rc<VecModel<SharedString>>, more: Rc<VecModel<PairRow>> }

pub struct Front { pub window: Catalog, nav: RefCell<Nav>, rows: Rows, pics: RefCell<HashMap<String, Pic>>, shown: RefCell<String>, want: Box<dyn Fn(String)>, send: Box<dyn Fn(String)> }

impl Front {
    /// `send` takes what the shop or the program shall do, `want` asks for a picture, which comes back through `picture`.
    pub fn new(waiting: Vec<String>, send: impl Fn(String) + 'static, want: impl Fn(String) + 'static) -> Result<Rc<Front>, slint::PlatformError> {
        let window = Catalog::new()?;
        let f = Rc::new(Front { window, nav: RefCell::new(Nav::new(waiting)), rows: Rows::default(), pics: Default::default(), shown: Default::default(), want: Box::new(want), send: Box::new(send) });
        let (w, r) = (&f.window, &f.rows);
        w.set_groups(r.groups.clone().into()); w.set_tips(r.tips.clone().into()); w.set_shelves(r.shelves.clone().into()); w.set_acts(r.acts.clone().into()); w.set_facts(r.facts.clone().into());
        w.set_shots(r.shots.clone().into()); w.set_steps(r.steps.clone().into()); w.set_about(r.about.clone().into()); w.set_more(r.more.clone().into());
        macro_rules! on { ($how:ident, |$me:ident $(, $a:ident)*| $do:expr) => {{ let me = Rc::downgrade(&f); w.$how(move |$($a),*| { let $me = me.upgrade(); let Some($me) = $me else { return Default::default() }; $do }); }}; }
        on!(on_go, |f, g| f.go(&g, ""));
        on!(on_open, |f, id| { let g = f.nav.borrow().place.group.clone(); f.go(&g, &id) });
        on!(on_search, |f, t| { f.nav.borrow_mut().search(&t); f.window.set_at(0.0); f.draw() });
        on!(on_back, |f| f.back());
        on!(on_act, |f, a| f.act(&a));
        Ok(f)
    }
    fn go(&self, group: &str, app: &str) { let at = self.window.get_at(); self.nav.borrow_mut().go(group, app, at); self.arrive(); }
    pub fn back(&self) -> bool { if !self.nav.borrow().can_back() { return false; } self.nav.borrow_mut().back(); self.arrive(); true }
    fn arrive(&self) {
        let p = self.nav.borrow().place.clone();
        self.window.set_find(p.find.as_str().into()); self.window.set_big(-1); self.draw();
        self.window.set_at(p.at);
        // The page gets its new height only when it is laid out.
        let w = self.window.as_weak(); if p.at != 0.0 { slint::Timer::single_shot(std::time::Duration::ZERO, move || if let Some(w) = w.upgrade() { w.set_at(p.at) }); }
    }
    pub fn act(&self, a: &str) {
        if let Some((group, id)) = a.strip_prefix("page:").and_then(|r| r.split_once(':')) { return self.go(group, id); }
        let form = a.strip_prefix("get:").is_some_and(|id| self.nav.borrow().by(id).is_some_and(|p| p["source"]["webdav"] == true));
        let w = &self.window;
        (self.send)(if form { format!("{a}:{}", serde_json::json!({ "url": w.get_url().as_str(), "user": w.get_user().as_str(), "pass": w.get_pass().as_str() })) } else { a.into() });
    }
    pub fn tell(&self, state: &str) {
        let Ok(s) = serde_json::from_str(state) else { return };
        let before = self.nav.borrow().place.clone();
        let (changed, orders) = self.nav.borrow_mut().tell(s);
        if before != self.nav.borrow().place { self.arrive(); } else if changed { self.draw(); }
        for o in orders { (self.send)(o); }
    }
    pub fn picture(&self, name: &str, p: Option<Pixels>) { self.pics.borrow_mut().insert(name.into(), match p { Some(p) => Pic::Here(Image::from_rgba8(p)), None => Pic::No }); self.draw(); }
    fn pic(&self, name: &str) -> (Image, bool, bool) {
        let mut p = self.pics.borrow_mut();
        match p.get(name) { Some(Pic::Here(i)) => (i.clone(), true, false), Some(Pic::No) => (Image::default(), false, true), Some(Pic::Asked) => (Image::default(), false, false),
            None => { p.insert(name.into(), Pic::Asked); drop(p); (self.want)(name.into()); (Image::default(), false, false) } }
    }
    fn tile(&self, t: &Tile) -> TileRow { let (pic, there, _) = self.pic(&t.icon); TileRow { id: (&t.id).into(), name: (&t.name).into(), letter: letter(&t.name), what: (&t.what).into(), pic, there, note: (&t.note).into(), bad: t.bad, load: t.load } }
    pub fn draw(&self) {
        let v: View = self.nav.borrow_mut().view();
        let (w, r) = (&self.window, &self.rows);
        sync(&r.groups, v.groups.iter().map(|g| GroupRow { id: (&g.0).into(), name: (&g.1).into(), icon: glyph(&g.2), on: g.3 }).collect());
        sync(&r.tips, v.tips.iter().map(|t| TipRow { text: (&t.0).into(), act: (&t.1).into() }).collect());
        w.set_heading((&v.title).into()); w.set_lead((&v.lead).into());
        // The page first: its pictures are what the person came for.
        if let Some(p) = &v.page {
            let (pic, there, _) = self.pic(&p.icon);
            if *self.shown.borrow() != p.id { *self.shown.borrow_mut() = p.id.clone(); w.set_strip_at(0.0); }
            w.set_page(PageRow { id: (&p.id).into(), name: (&p.name).into(), letter: letter(&p.name), author: (&p.author).into(), what: (&p.what).into(), pic, there, mine: (&p.mine).into(), job: (&p.job).into(), bad: p.bad, load: p.load, form: p.form, start: (&p.start).into(), fine: p.fine });
            let pair = |n: &String, v: &String, a: &str| PairRow { name: n.into(), value: v.into(), act: a.into() };
            sync(&r.acts, p.acts.iter().map(|a| ActRow { text: (&a.text).into(), act: (&a.act).into(), main: a.main }).collect());
            sync(&r.facts, p.facts.iter().map(|f| pair(&f.0, &f.1, "")).collect());
            sync(&r.more, p.more.iter().map(|f| pair(&f.0, &f.1, &f.2)).collect());
            sync(&r.shots, p.shots.iter().map(|s| self.pic(s)).filter(|p| !p.2).map(|(pic, there, _)| ShotRow { pic, there }).collect());
            sync(&r.steps, p.steps.iter().map(Into::into).collect()); sync(&r.about, p.about.iter().map(Into::into).collect());
        }
        w.set_paged(v.page.is_some());
        while r.shelves.row_count() > v.shelves.len() { r.shelves.remove(r.shelves.row_count() - 1); }
        for (i, s) in v.shelves.iter().enumerate() {
            let tiles: Vec<_> = s.tiles.iter().map(|t| self.tile(t)).collect();
            match r.shelves.row_data(i) {
                Some(mut row) => {
                    if let Some(m) = row.tiles.as_any().downcast_ref::<VecModel<TileRow>>() { sync(m, tiles); }
                    if row.name != s.name.as_str() || row.more != s.more.as_str() { row.name = (&s.name).into(); row.more = (&s.more).into(); r.shelves.set_row_data(i, row); }
                }
                None => r.shelves.push(ShelfRow { name: (&s.name).into(), more: (&s.more).into(), tiles: ModelRc::from(Rc::new(VecModel::from(tiles))) }),
            }
        }
    }
}
