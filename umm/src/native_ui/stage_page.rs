use super::{design::Node, Menu, Scene};
use crate::stage_policy::{cursor, stages, COLS, PAGE};

#[derive(Default)]
pub(super) struct Browser {
    pub back: u8,
    pub current: Option<usize>,
    pub index: usize,
    pub reason: Option<&'static str>,
    pub warning: Option<&'static str>,
    loading: bool,
    plan: Option<crate::stage::Plan>,
    grace: u8,

    art: previews::Pool,
}

mod previews {
    use super::*;
    use crate::native_ui::{
        game::{
            layout::{LayoutViewHandle, PaneHandle},
            texture::MemoryTexture,
        },
        sounds,
    };
    use std::collections::VecDeque;
    use std::sync::{atomic::Ordering, Arc, Mutex};
    type Pending = Arc<Mutex<VecDeque<(usize, Vec<u8>)>>>;
    #[derive(Default)]
    pub(super) struct Pool {
        slots: Vec<Option<(usize, MemoryTexture)>>,
        inbound: Option<Pending>,
        page: Option<usize>,
    }
    impl Pool {
        pub fn drain_after_close(&mut self, budget: &mut usize) {
            while *budget > 0 {
                match self.slots.pop() {
                    Some(Some(_)) => *budget -= 1,
                    Some(None) => {}
                    None => break,
                }
            }
        }
        pub fn present(&self, i: usize) -> bool {
            self.slots
                .get(i % PAGE)
                .and_then(|v| v.as_ref())
                .is_some_and(|v| v.0 == i)
        }
        pub fn leave(&mut self) {
            self.inbound = None;
            self.page = None;
        }
        pub fn request(&mut self, index: usize) {
            let page = index / PAGE;
            if self.page == Some(page) || !sounds::SUPPORTED.load(Ordering::Acquire) {
                return;
            }
            self.page = Some(page);
            self.inbound = None;
            self.slots.resize_with(PAGE, || None);
            let first = page * PAGE;
            let mut jobs: Vec<_> = (first..(first + PAGE).min(stages().len()))
                .filter(|&i| !self.present(i) && stages()[i].art.is_some())
                .collect();
            if jobs.is_empty() {
                return;
            }
            jobs.sort_by_key(|&i| i.abs_diff(index));
            let receiver: Pending = Arc::new(Mutex::new(VecDeque::with_capacity(jobs.len())));
            let sender = Arc::downgrade(&receiver);
            // Only disk IO on the worker. Page changes drop the receiver,
            // cancelling the previous job without waiting on the game thread.
            if std::thread::Builder::new()
                .stack_size(512 * 1024)
                .spawn(move || {
                    for i in jobs {
                        if let Some(bytes) =
                            stages()[i].art.as_deref().and_then(crate::stage_art::load)
                        {
                            let Some(queue) = sender.upgrade() else { break };
                            queue.lock().unwrap().push_back((i, bytes));
                        }
                    }
                })
                .is_ok()
            {
                self.inbound = Some(receiver);
            }
        }
        pub unsafe fn update(&mut self, view: *mut LayoutViewHandle) -> bool {
            let Some(rx) = &self.inbound else {
                return false;
            };
            let mut changed = false;
            for _ in 0..2 {
                let next = rx.lock().unwrap().pop_front();
                let Some((i, bytes)) = next else { break };
                if Some(i / PAGE) != self.page {
                    continue;
                }
                let pos = i % PAGE;
                let pane = |role: &str| {
                    PaneHandle::get(view, format!("set_pic_u_{role}x_{pos:02}\0").as_bytes())
                        .picture()
                };
                let (tile, zoom) = (pane("map"), pane("zoom"));
                if tile.is_null() || zoom.is_null() {
                    continue;
                }
                let Some(texture) = MemoryTexture::create(&bytes).filter(|t| t.slot_registered())
                else {
                    continue;
                };
                // Both views share one owner. Rebind both before retiring the
                // old texture, even when the zoom pane is hidden.
                texture.bind(tile);
                texture.bind(zoom);
                self.slots[pos] = Some((i, texture));
                changed = true;
            }
            changed
        }
    }
}
impl Menu {
    pub(crate) fn stage_closing(&self) -> bool {
        self.stages.plan.is_some()
    }
    // Keep the detached view alive for queued frames, then release the view
    // before freeing its picture resources. Limit bursts on custom pages.
    pub(crate) fn drain_stage(&mut self) -> Option<crate::stage::Plan> {
        self.stages.plan.as_ref()?;
        if self.stages.grace > 0 {
            self.stages.grace -= 1;
            return None;
        }
        if self.layout.take().is_some() {
            crate::ability_trace::log("Stage | Dashboard detached".into());
            return None;
        }
        let mut budget = 8;
        self.canvas.drain_after_close(&mut budget);
        self.stages.art.drain_after_close(&mut budget);
        self.icons.drain_after_close(&mut budget);
        if budget == 0 {
            return None;
        }
        self.stages.plan.take()
    }
    pub(super) unsafe fn open_stages(&mut self) {
        self.stages.back = self.page;
        self.page = 5;
        self.editing = false;
        self.stages.loading = true;
        self.prepare_stages();
        self.refresh();
    }
    unsafe fn prepare_stages(&mut self) {
        if !crate::stage::ready() {
            return;
        }
        let (current, reason) = crate::stage::status();
        self.stages.loading = false;
        self.stages.current = current;
        self.stages.reason = reason;
        self.stages.index = current.unwrap_or(0);
        self.stages.warning = None;

        self.stages.art.request(self.stages.index);
    }
    pub(super) unsafe fn stage_input(&mut self, edge: u64, bits: u64) -> bool {
        if edge & 2 != 0 {
            self.stages.art.leave();
            self.page = self.stages.back;
            self.refresh();
            return true;
        }
        if self.stages.loading {
            self.prepare_stages();
            if !self.stages.loading {
                self.refresh()
            }
            return true;
        }
        let axis = |a, b| i32::from(bits & b != 0) - i32::from(bits & a != 0);
        let dx = axis(0x11000u64, 0x44000u64);
        let dy = axis(0x22000u64, 0x88000u64);
        let page = i32::from(edge & 128 != 0) - i32::from(edge & 64 != 0);
        let mut dirty = false;
        if dx != 0 || dy != 0 || page != 0 {
            self.stages.index = cursor(self.stages.index, dx, dy, page, stages().len());
            self.stages.warning = None;
            dirty = true;

            self.stages.art.request(self.stages.index);
        } else if edge & 1 != 0 && self.stages.reason.is_none() {
            match crate::stage::plan(self.stages.index) {
                Ok(plan) => {
                    self.stages.art.leave();
                    self.icons.leave();
                    self.portrait.cancel();
                    self.stages.plan = Some(plan);
                    self.stages.grace = 3;
                    if let Some(cell) = &self.layout {
                        cell.deactivate();
                    }
                    return false;
                }
                Err(reason) => self.stages.warning = Some(reason),
            }
            dirty = true;
        }

        if let Some(cell) = self.layout.as_ref() {
            dirty |= self.stages.art.update(cell.view_handle());
        }
        if dirty {
            self.refresh()
        }
        true
    }
}
fn compact(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.into();
    }
    let mut t: String = s.chars().take(n - 1).collect();
    t.push('…');
    t
}
impl Browser {
    fn tile(&self, s: &mut Scene, i: usize, large: bool, x: i32, y: i32, w: i32) {
        let prefix = if large { "zoom" } else { "map" };

        let ready = self.art.present(i);

        let key = if ready {
            format!("set_pic_u_{prefix}x_{:02}", i % PAGE)
        } else if let Some(slot) = stages()[i].stock {
            format!("set_pic_u_{prefix}_{slot:03}")
        } else {
            if large {
                s.txt(
                    "center",
                    x,
                    y - 18,
                    618,
                    48,
                    &format!("Stage  {:03}", i + 1),
                );
                s.txt("hint", x, y + 44, 618, 26, "Custom stage");
            } else {
                let label = compact(&stages()[i].title, 8);
                if self.index == i {
                    s.txt("pick", x - 53, y, 110, 22, &label);
                } else {
                    s.txt("alt", x, y, 116, 22, &label);
                }
            }
            return;
        };
        s.nodes.push(Node {
            key,
            x,
            y,
            w,
            h: w / 2,
            text: None,
        });
    }
    pub fn draw(&self, s: &mut Scene) {
        if self.loading {
            s.txt("center", 960, 525, 1440, 40, "Finding installed stages…");
            s.footer(&[("B", "Back")]);
            return;
        }
        let entries = stages();
        let page = self.index / PAGE;
        let start = page * PAGE;
        let dest = &entries[self.index];
        s.block("card", 108, 310, 1704, 350);
        self.tile(s, self.index, true, 470, 310, 660);
        let header = if dest.stock.is_some() {
            "STAGE SELECT"
        } else {
            "STAGE SELECT    /    CUSTOM"
        };
        s.txt("sect", 855, 201, 575, 26, header);
        s.txt(
            "dim",
            1766,
            201,
            320,
            27,
            &format!("PAGE  {} / {}", page + 1, entries.len().div_ceil(PAGE)),
        );
        let size = match dest.title.chars().count() {
            0..=20 => 54,
            21..=27 => 43,
            _ => 34,
        };
        s.txt("title", 855, 281, 925, size, &compact(&dest.title, 43));
        s.block("rule", 855, 339, 908, 2);
        if let Some(i) = self.current {
            s.txt(
                "note",
                855,
                383,
                913,
                26,
                &format!("Playing on   {}", compact(&entries[i].title, 42)),
            );
        }
        let msg = self
            .reason
            .or(self.warning)
            .unwrap_or(if self.current == Some(self.index) {
                "Choose another stage."
            } else {
                "Press A, then resume the match to morph."
            });
        s.txt("sect", 855, 435, 916, 25, msg);
        for i in start..(start + PAGE).min(entries.len()) {
            let x = 174 + (i % COLS) as i32 * 131;
            let y = 589 + ((i - start) / COLS) as i32 * 132;
            let active = i == self.index;
            if active {
                s.block("focus", x - 65, y, 130, 78);
            }
            self.tile(s, i, false, x, y, if active { 120 } else { 116 });
            if self.current == Some(i) {
                s.block("mark", x - 22, y + 47, 44, 6);
            }
        }
        s.footer(&[("L/R", "Page"), ("A", "Swap stage"), ("B", "Back")]);
    }
}
