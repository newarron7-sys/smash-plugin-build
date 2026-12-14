use super::*;
use crate::{
    movesets as roster,
    switch::{inspect, Job, Snapshot},
    switch_policy::{Choice, PAGE},
};

#[derive(Default)]
pub(super) struct Picker {
    back: u8,
    choice: Choice,
    filter: roster::Filter,
    review: Option<Snapshot>,
    row: usize,
    job: Option<Job>,
    message: &'static str,
}
impl Menu {
    pub fn loading_fighter(&self) -> bool {
        self.picker.job.is_some()
    }
    pub(super) unsafe fn open_picker(&mut self) {
        let back = self.page;
        self.page = 3;
        self.editing = false;
        self.picker = Picker {
            back,
            ..Default::default()
        };
        roster::publish();
        self.icons.leave();
        self.refresh();
    }
    pub(crate) unsafe fn pump_switch(&mut self, bits: u64) -> bool {
        self.canvas.advance();
        let (edge, _) = self.input.tick(bits);
        let Some(job) = self.picker.job.as_mut() else {
            return true;
        };
        let prev = job.step;
        match job.pump() {
            Ok(false) => {
                if job.ticks > 1800 && edge & 2 != 0 {
                    crate::ability_trace::log(format!(
                        "Switch timeout, leaving to native pause at step {}",
                        job.step
                    ));
                    return false;
                }
                if prev != job.step || job.ticks % 60 == 0 {
                    self.refresh();
                }
                return true;
            }
            Ok(true) => {
                self.picker.message = "Switched. Resume from the pause menu.";
            }
            Err(reason) => {
                crate::ability_trace::log(format!("Switch failed at {}: {}", job.step, reason));
                self.picker.message = reason;
            }
        }
        self.picker.job = None;
        self.picker.review = None;
        self.refresh();
        true
    }
    pub(super) unsafe fn picker_input(&mut self, edge: u64, direction: u64) {
        let axis = |negative: u64, positive: u64| {
            i32::from(direction & positive != 0) - i32::from(direction & negative != 0)
        };
        let dx = axis(0x11000, 0x44000);
        let dy = axis(0x22000, 0x88000);
        let page = i32::from(edge & (1 << 9) != 0) - i32::from(edge & (1 << 8) != 0);
        let player = i32::from(edge & (1 << 7) != 0) - i32::from(edge & (1 << 6) != 0);
        let badges = self
            .layout
            .as_ref()
            .is_some_and(|cell| self.icons.update(cell.view_handle()));
        let loaded = badges
            | self
                .layout
                .as_ref()
                .is_some_and(|cell| unsafe { self.portrait.update(cell.view_handle()) });
        let p = &mut self.picker;
        if edge & 2 != 0 {
            self.portrait.cancel();
            if p.review.take().is_none() {
                self.page = p.back;
            }
            p.message = "";
        } else if let Some(s) = p.review {
            if dy != 0 {
                p.row = (p.row as i32 + dy).rem_euclid(4) as usize;
                p.message = "";
            } else if p.row < 3 && (dx != 0 || edge & 1 != 0) {
                if p.row == 0 {
                    let list = crate::costumes::slots(p.choice.index);
                    p.choice.color =
                        crate::costumes::cycle(list, p.choice.color, if dx == 0 { 1 } else { dx });
                    self.portrait.request(p.choice.index, p.choice.color);
                } else {
                    p.choice.toggle(p.row);
                }
                p.message = "";
            } else if p.row == 3 && edge & 1 != 0 {
                match Job::start(s, p.choice) {
                    Ok(job) => {
                        self.portrait.cancel();
                        p.job = Some(job);
                        p.message = "";
                    }
                    Err(msg) => {
                        p.message = msg;
                        crate::ability_trace::log(format!("Switch refused: {}", msg));
                    }
                }
            } else {
                if loaded {
                    self.refresh()
                }
                return;
            }
        } else if edge & 4 != 0 && !roster::list().is_empty() {
            p.filter = p.filter.next();
            p.choice.index = p.filter.range().start;
            p.choice.color = roster::initial(p.choice.index);
            p.message = "";
        } else if player != 0 {
            gameplay::change(9, player);
            p.message = "";
        } else if page != 0 || dx != 0 || dy != 0 {
            let old = p.choice.index;
            p.choice.index = roster::navigate(p.filter.range(), p.choice.index, dx, dy, page);
            if old != p.choice.index {
                p.choice.color = roster::initial(p.choice.index);
            }
            p.message = "";
        } else if edge & 1 != 0 {
            if let Some(error) = roster::get(p.choice.index).and_then(|f| f.reason) {
                p.message = error;
                self.refresh();
                return;
            }
            match inspect(gameplay::selected_entry()) {
                Ok(s) => {
                    if !crate::costumes::available(p.choice.index, p.choice.color) {
                        p.choice.color = roster::initial(p.choice.index);
                    }
                    self.portrait.request(p.choice.index, p.choice.color);
                    p.review = Some(s);
                    p.row = 0;
                    p.message = "";
                }
                Err(msg) => {
                    p.message = msg;
                    crate::ability_trace::log(format!("Switch unavailable: {}", msg));
                }
            }
        } else if !loaded {
            return;
        }
        if self.page == 3 {
            self.icons.request(p.choice.index)
        } else {
            self.icons.leave()
        }
        self.refresh();
    }
    pub(super) unsafe fn refresh_picker(&self, s: &mut Scene) {
        let p = &self.picker;
        let (_, label) = roster::target(p.choice.index).unwrap();
        let display = roster::display(p.choice.index, p.choice.color);
        let ready = self.icons.present(p.choice.index);
        // No live player access between release and restoration.
        if let Some(job) = &p.job {
            s.fighter_icon(p.choice.index, 960, 189, 72, ready);
            let phase = match job.step {
                0..=3 => 0,
                4..=7 => 1,
                8..=11 => 2,
                _ => 3,
            };
            s.txt(
                "hint",
                960,
                255,
                1400,
                30,
                &format!("P{}   /   COSTUME  c{:02}", job.before.slot + 1, display),
            );
            s.txt("center", 960, 352, 1500, 62, label);
            for i in 0..4 {
                s.block(
                    if i <= phase { "mark" } else { "track" },
                    414 + 276 * i,
                    463,
                    264,
                    12,
                );
            }
            s.txt(
                "center",
                960,
                555,
                1560,
                38,
                [
                    "Releasing previous fighter",
                    "Loading fighter data",
                    "Building new fighter",
                    "Restoring player",
                ][phase as usize],
            );
            s.txt(
                "hint",
                960,
                636,
                1480,
                28,
                &format!("Step {}    /    {}s", job.step, job.ticks / 60),
            );
            if job.ticks > 1800 {
                s.help("Taking too long?", "Return to pause and end this match.");
                s.footer(&[("B", "Return to pause")]);
            } else {
                s.txt(
                    "hint",
                    960,
                    1013,
                    1700,
                    28,
                    "The match stays paused while the fighter changes.",
                );
            }
            return;
        }
        if let Some(snapshot) = p.review {
            let hp = snapshot.hp_max.is_some();
            s.fighter_icon(p.choice.index, 154, 181, 78, ready);
            s.txt("title", 218, 181, 1150, 43, label);
            s.txt("dim", 1812, 181, 375, 26, "SWITCH FIGHTER");
            s.section(0, 266, "SWITCH SETTINGS");
            let list = crate::costumes::slots(p.choice.index);
            let pos = list
                .iter()
                .position(|c| c.id == p.choice.color)
                .unwrap_or(0);
            s.section(1, 266, "COSTUME PREVIEW");
            s.txt(
                "dim",
                1812,
                266,
                366,
                25,
                &format!("{}  /  {}", pos + 1, list.len()),
            );
            let keep = |b| if b { "Keep" } else { "Reset" };
            let color = format!("c{display:02}");
            for (row, (title, value)) in [
                ("Costume", color.as_str()),
                (if hp { "HP" } else { "Damage" }, keep(p.choice.keep_damage)),
                ("Modifiers", keep(p.choice.keep_mods)),
                ("Switch fighter", "Confirm"),
            ]
            .into_iter()
            .enumerate()
            {
                s.row(
                    0,
                    358 + row as i32 * 119,
                    102,
                    title,
                    value,
                    p.row == row,
                    row < 3,
                );
            }
            s.block("card", 972, 536, 840, 460);
            self.portrait.draw(s);
            s.block("rule", 1401, 536, 2, 366);
            s.txt("sect", 1444, 368, 340, 24, "SELECTED");
            s.txt("title", 1444, 429, 340, 47, &format!("c{display:02}"));
            s.txt(
                "note",
                1444,
                490,
                336,
                25,
                &if roster::get(p.choice.index).is_some() {
                    format!("Moveset   /   c{:02}", p.choice.color)
                } else if p.choice.color >= 8 {
                    "Added costume".into()
                } else {
                    "Standard slot".into()
                },
            );
            s.block("rule", 1444, 539, 320, 2);
            s.txt(
                "sect",
                1444,
                588,
                338,
                24,
                &format!("CURRENT   /   P{}", snapshot.slot + 1),
            );
            s.txt(
                "title",
                1444,
                646,
                340,
                if roster::title(snapshot.old, snapshot.color).len() > 13 {
                    26
                } else {
                    31
                },
                roster::title(snapshot.old, snapshot.color),
            );
            s.txt(
                "note",
                1444,
                702,
                350,
                23,
                &crate::vitals::summary(snapshot.stocks, snapshot.damage, snapshot.hp_max),
            );
            let help = [
                "Left or right changes costume. Stocks and saved Extras carry over.",
                if hp {
                    "Keep current HP or restore full HP. A retained HP lock takes priority."
                } else {
                    "Keep current damage or start at 0%. A retained damage lock takes priority."
                },
                "Keep player settings and powers or reset them. CPU level stays with the player.",
                "Press A to switch. You cannot cancel while the fighter loads.",
            ];
            s.help(
                if p.message.is_empty() {
                    "Before switching"
                } else {
                    "Switch unavailable"
                },
                if p.message.is_empty() {
                    help[p.row]
                } else {
                    p.message
                },
            );
            if p.row == 3 {
                s.footer(&[("A", "Confirm"), ("B", "Roster")]);
            } else {
                s.footer(&[("< >", "Change"), ("A", "Cycle"), ("B", "Roster")]);
            }
            return;
        }
        let current = inspect(gameplay::selected_entry());
        let range = p.filter.range();
        let pages = range.len().div_ceil(PAGE);
        let page = (p.choice.index - range.start) / PAGE;
        let start = range.start + page * PAGE;
        let extras = !roster::list().is_empty();
        let player = gameplay::value(9);
        let identity = match &current {
            Ok(snap) => format!(
                "{player}    /    {}    c{:02}",
                roster::title(snap.old, snap.color),
                roster::owner(snap.old, snap.color)
                    .map_or(snap.color, |i| roster::display(i, snap.color))
            ),
            Err(_) => player,
        };
        s.txt(
            "title",
            108,
            164,
            if extras { 765 } else { 1200 },
            if identity.len() > 35 { 27 } else { 34 },
            &identity,
        );
        s.txt("dim", 1812, 53, 670, 25, "L / R    Change player");
        if extras {
            for (x, mode) in [
                (993, roster::Filter::All),
                (1138, roster::Filter::Original),
                (1314, roster::Filter::Custom),
            ] {
                let active = p.filter == mode;
                s.txt(
                    if active { "center" } else { "hint" },
                    x,
                    164,
                    165,
                    26,
                    mode.label(),
                );
                if active {
                    s.block("mark", x - 57, 201, 114, 5);
                }
            }
        }
        s.txt(
            "on",
            1812,
            164,
            388,
            27,
            &format!("ROSTER     {} / {}", page + 1, pages),
        );
        if !extras {
            for n in 0..pages {
                s.block(
                    if page == n { "mark" } else { "track" },
                    1644 + 88 * n as i32,
                    202,
                    80,
                    5,
                );
            }
        }
        for i in start..(start + PAGE).min(range.end) {
            let current = current.as_ref().is_ok_and(|snap| {
                roster::owner(snap.old, snap.color).map_or(
                    i < roster::BASE && snap.old == roster::target(i).unwrap().0,
                    |j| j == i,
                )
            });
            s.fighter(i, i == p.choice.index, current, self.icons.present(i));
        }
        let msg = if !p.message.is_empty() {
            p.message
        } else {
            current
                .err()
                .unwrap_or("Choose a costume and what to keep on the next screen.")
        };
        s.help(
            label,
            roster::get(p.choice.index)
                .and_then(|v| v.reason)
                .unwrap_or(msg),
        );
        if extras {
            s.txt("hint", 1152, 53, 382, 25, "X    Filter roster");
        }
        s.footer(&[("ZL/ZR", "Page"), ("A", "Review"), ("B", "Back")]);
    }
}

pub(super) mod icons {
    use super::{roster, PAGE};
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
    pub(crate) struct Pool {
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
            let mut jobs: Vec<_> = (first..(first + PAGE).min(roster::BASE + roster::list().len()))
                .filter(|&i| !self.present(i) && roster::get(i).is_some_and(|f| f.icon.is_some()))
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
                        if let Some(bytes) = roster::get(i)
                            .and_then(|f| f.icon.as_deref())
                            .and_then(crate::portrait::from_disk)
                            .map(|v| v.bytes)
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
                let tile = PaneHandle::get(view, format!("set_pic_u_echo_{pos:02}\0").as_bytes())
                    .picture();
                if tile.is_null() {
                    continue;
                }
                let Some(texture) = MemoryTexture::create(&bytes).filter(|t| t.slot_registered())
                else {
                    continue;
                };
                texture.bind(tile);
                self.slots[pos] = Some((i, texture));
                changed = true;
            }
            changed
        }
    }
}
