//! Puts a page of «Настройки» or «Справка» into its window.
use crate::made::*;
use crate::pages::{Block, Item, Pages, Side};
use slint::{ModelRc, StyledText, VecModel};
use std::{cell::RefCell, rc::Rc};

pub struct Face { pub window: Panel, pages: RefCell<Box<dyn Pages>>, tabs: Rc<VecModel<TabRow>>, blocks: Rc<VecModel<BlockRow>>, send: Box<dyn Fn(String)> }

fn items(all: &[Item]) -> ModelRc<ItemRow> { ModelRc::from(Rc::new(VecModel::from(all.iter().map(|i| ItemRow { text: (&i.text).into(), act: (&i.act).into(), on: i.on }).collect::<Vec<_>>()))) }
fn rich(t: &str) -> StyledText { StyledText::from_markdown(t).unwrap_or_else(|_| StyledText::from_plain_text(t)) }
fn row(b: &Block) -> BlockRow {
    let text = |kind, t: &String| BlockRow { kind, text: t.into(), ..Default::default() };
    match b {
        Block::Title(t) => text(0, t), Block::Lead(t) => text(1, t), Block::Head(t) => text(2, t), Block::Bad(t) => text(4, t), Block::Tip(t) => text(8, t),
        Block::Text(t) => BlockRow { kind: 3, rich: rich(t), ..Default::default() }, Block::Bullet(t) => BlockRow { kind: 5, rich: rich(t), ..Default::default() }, Block::Step(n, t) => BlockRow { kind: 6, number: *n as i32, rich: rich(t), ..Default::default() },
        Block::Line(a, b) => BlockRow { small: b.into(), ..text(7, a) },
        Block::Row { name, word, good, small, side } => {
            let r = BlockRow { word: word.into(), good: *good, small: small.into(), ..text(9, name) };
            match side {
                Side::None => r,
                Side::Switch { key, on, busy, off } => BlockRow { side: 1, act: format!("set:{key}").into(), on: *on, busy: *busy, off: *off, ..r },
                Side::Button { text, act, main, off } => BlockRow { side: 2, label: text.into(), act: act.into(), on: *main, off: *off, ..r },
            }
        }
        Block::Buttons(i) => BlockRow { kind: 10, items: items(i), ..Default::default() }, Block::Chips(i) => BlockRow { kind: 11, items: items(i), ..Default::default() },
    }
}

impl Face {
    pub fn new(pages: Box<dyn Pages>, guide: bool, send: impl Fn(String) + 'static) -> Result<Rc<Face>, slint::PlatformError> {
        let f = Rc::new(Face { window: Panel::new()?, pages: RefCell::new(pages), tabs: Default::default(), blocks: Default::default(), send: Box::new(send) });
        let w = &f.window;
        w.set_guide(guide); w.set_tabs(f.tabs.clone().into()); w.set_blocks(f.blocks.clone().into());
        let me = Rc::downgrade(&f); w.on_go(move |n| if let Some(f) = me.upgrade() { f.pages.borrow_mut().go(n as usize); f.window.set_find("".into()); f.top(); });
        let me = Rc::downgrade(&f); w.on_search(move |t| if let Some(f) = me.upgrade() { f.pages.borrow_mut().find(&t); f.top(); });
        let me = Rc::downgrade(&f); w.on_act(move |a| if let Some(f) = me.upgrade() { let out = f.pages.borrow_mut().press(&a); if matches!(a.as_str(), "back" | "next") { f.top(); } else { f.draw(); } for o in out { (f.send)(o); } });
        f.draw();
        Ok(f)
    }
    fn top(&self) { self.window.set_at(0.0); self.draw(); }
    pub fn tell(&self, s: &str) { if let Ok(s) = serde_json::from_str(s) { self.pages.borrow_mut().tell(s); self.draw(); } }
    pub fn system(&self, s: &str) { if let Ok(s) = serde_json::from_str(s) { let out = self.pages.borrow_mut().system(s); self.draw(); for o in out { (self.send)(o); } } }
    fn draw(&self) {
        let v = self.pages.borrow().view();
        sync(&self.tabs, v.tabs.iter().map(|t| TabRow { name: (&t.0).into(), icon: glyph(&t.1), on: t.2 }).collect());
        self.window.set_can_back(v.back); self.window.set_next((&v.next).into());
        // Lists inside are new every time, so they are compared by what is in them: a row that is replaced loses the focus.
        for (i, b) in v.blocks.iter().enumerate() {
            use slint::Model;
            let mut new = row(b);
            match self.blocks.row_data(i) {
                Some(old) => { if old.items.iter().eq(new.items.iter()) { new.items = old.items.clone(); } else if let (true, Some(m)) = (old.kind == new.kind, old.items.as_any().downcast_ref::<VecModel<ItemRow>>()) { sync(m, new.items.iter().collect()); new.items = old.items.clone(); } if old != new { self.blocks.set_row_data(i, new); } }
                None => self.blocks.push(new),
            }
        }
        use slint::Model;
        while self.blocks.row_count() > v.blocks.len() { self.blocks.remove(self.blocks.row_count() - 1); }
    }
}
