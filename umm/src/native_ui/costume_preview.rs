//! Resolve the selected skin and its neighbours off the rendering thread.
//! Texture creation and binding stay on the menu thread.
use super::{design::Node, Scene};
use crate::{
    costumes::{self, Slot},
    native_ui::{
        game::{
            layout::{LayoutViewHandle, PaneHandle},
            texture::MemoryTexture,
        },
        sounds,
    },
    portrait::{self, Image},
};
use std::{
    collections::VecDeque,
    sync::{atomic::Ordering, Arc, Mutex},
};
type Key = (usize, u8);
type Load = unsafe extern "C" fn(u64, *mut u8, usize, *mut usize) -> bool;
#[cfg(not(test))]
fn loader() -> Option<Load> {
    let mut p = 0;
    unsafe {
        skyline::nn::ro::LookupSymbol(&mut p, b"arcrop_load_file\0".as_ptr());
        if p == 0 {
            None
        } else {
            Some(std::mem::transmute(p))
        }
    }
}
#[cfg(test)]
fn loader() -> Option<Load> {
    None
}
#[cfg(not(test))]
fn original(index: usize, c: u8, load: Option<Load>) -> Option<Image> {
    let path = costumes::original(index, c)?;
    let mut b = vec![0; portrait::CAP];
    let mut len = 0;
    if unsafe {
        load?(
            crate::discovery::hash(&path),
            b.as_mut_ptr(),
            b.len(),
            &mut len,
        )
    } {
        portrait::decode(b.get(..len)?)
    } else {
        None
    }
}
#[cfg(test)]
fn original(_: usize, _: u8, _: Option<Load>) -> Option<Image> {
    None
}
#[derive(Default)]
struct Cache {
    tasks: VecDeque<(Key, Slot)>,
    images: VecDeque<(Key, Option<Arc<Image>>)>,
    working: bool,
}
#[derive(Default)]
pub(super) struct Portrait {
    queue: Arc<Mutex<Cache>>,
    target: Option<Key>,
    bound: Option<(Key, MemoryTexture, i32, i32)>,
    missing: bool,
    previous: VecDeque<MemoryTexture>,
}
impl Portrait {
    pub fn cancel(&mut self) {
        self.queue.lock().unwrap().tasks.clear();
        self.target = None;
    }
    pub fn request(&mut self, index: usize, c: u8) {
        let key = (index, c);
        self.target = Some(key);
        self.missing = !sounds::SUPPORTED.load(Ordering::Acquire);
        if self.missing {
            return;
        }
        let mut cache = self.queue.lock().unwrap();
        cache.tasks.clear();
        let list = costumes::slots(index);
        let Some(pos) = list.iter().position(|s| s.id == c) else {
            self.missing = true;
            return;
        };
        for i in [
            pos,
            (pos + 1) % list.len(),
            (pos + list.len() - 1) % list.len(),
        ] {
            let item = &list[i];
            let k = (index, item.id);
            if !cache.images.iter().any(|x| x.0 == k) {
                cache.tasks.push_back((k, item.clone()));
            }
        }
        if cache.tasks.is_empty() || cache.working {
            return;
        }
        cache.working = true;
        drop(cache);
        let weak = Arc::downgrade(&self.queue);
        let load = loader();
        if std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(move || {
                while let Some(queue) = weak.upgrade() {
                    let job = {
                        let mut cache = queue.lock().unwrap();
                        match cache.tasks.pop_front() {
                            Some(x) => x,
                            None => {
                                cache.working = false;
                                return;
                            }
                        }
                    };
                    let ((index, c), slot) = job;
                    let image = match slot.image {
                        Some(path) => portrait::from_disk(&path),
                        None => original(index, c, load),
                    };
                    let mut cache = queue.lock().unwrap();
                    cache.images.retain(|s| s.0 != (index, c));
                    cache.images.push_front(((index, c), image.map(Arc::new)));
                    cache.images.truncate(12);
                }
            })
            .is_err()
        {
            self.queue.lock().unwrap().working = false;
            self.missing = true;
        }
    }
    fn visible(&self) -> bool {
        self.bound
            .as_ref()
            .is_some_and(|v| Some(v.0) == self.target)
    }
    pub unsafe fn update(&mut self, view: *mut LayoutViewHandle) -> bool {
        let Some(key) = self.target else { return false };
        if self.missing || self.visible() {
            return false;
        }
        let ready = self
            .queue
            .lock()
            .unwrap()
            .images
            .iter()
            .find(|v| v.0 == key)
            .map(|x| x.1.clone());
        let Some(image) = ready else { return false };
        self.missing = true;
        let Some(image) = image else { return true };
        let picture = PaneHandle::get(view, b"set_pic_u_costume_00\0").picture();
        if picture.is_null() {
            return true;
        }
        let Some(texture) = MemoryTexture::create(&image.bytes).filter(|t| t.slot_registered())
        else {
            return true;
        };
        texture.bind(picture);
        if let Some((_, old, _, _)) = self.bound.replace((key, texture, image.w, image.h)) {
            self.previous.push_front(old);
            self.previous.truncate(2);
        }
        self.missing = false;
        true
    }
    pub fn draw(&self, s: &mut Scene) {
        if let Some((_, _, w, h)) = self.bound.as_ref().filter(|_| self.visible()) {
            let side = (*w).max(*h);
            s.nodes.push(Node {
                key: "set_pic_u_costume_00".into(),
                x: 1191,
                y: 536,
                w: 374 * w / side,
                h: 374 * h / side,
                text: None,
            });
        } else {
            s.txt(
                "hint",
                1191,
                536,
                364,
                25,
                if self.missing {
                    "Preview unavailable"
                } else {
                    "Loading preview…"
                },
            );
        }
    }
}
