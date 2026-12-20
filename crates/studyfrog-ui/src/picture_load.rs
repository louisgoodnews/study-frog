//! Loading a vault picture for drawing (DEC-0102). The picture is decoded on the picture worker; when its
//! pixels come back, the UI thread only uploads them and keeps the texture in the least recently used cache.
//! A picture that cannot be shown is cached as a miss, so a broken file is not read again on every frame.
//! Until its decode is done, the picture is `Loading`.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use eframe::egui::{self, Id, TextureHandle, TextureOptions};

use crate::picture_budget::texture_bytes;
use crate::picture_cache::{self, PictureCache};
use crate::picture_schedule::{self, State};
use crate::picture_worker::{self, Done, Job, Worker};

/// What a picture shows in this frame.
#[derive(Clone)]
pub enum Picture {
    /// Decoded and uploaded; the texture is ready to draw.
    Ready(TextureHandle),
    /// Queued on the picture worker; the placeholder shows until the decode is done.
    Loading,
    /// Refused by the budget, unreadable or not a picture.
    Failed,
}

/// The pictures of one context: each address and the texture loaded for it, `None` for a miss.
pub type Pictures = PictureCache<Option<TextureHandle>>;

/// The id under which the cache is kept in the context memory.
fn cache_key() -> Id {
    Id::NULL.with("studyfrog-picture-cache")
}

/// The id under which the picture worker is kept in the context memory.
fn worker_key() -> Id {
    Id::NULL.with("studyfrog-picture-worker")
}

/// The picture worker of the context, started the first time a picture is asked for.
fn shared_worker(ctx: &egui::Context) -> Arc<Mutex<Worker>> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(worker_key(), || Arc::new(Mutex::new(picture_worker::start())))
            .clone()
    })
}

/// The worker, locked. A poisoned lock is still used: the worker holds no state a panic could leave broken.
fn lock(shared: &Mutex<Worker>) -> MutexGuard<'_, Worker> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The picture at `file` under `uri` as this frame shows it. Finished decodes are uploaded first; then the
/// cache decides: a texture or a miss is shown as it is, and a picture that is neither is queued on the worker.
pub fn load(ctx: &egui::Context, uri: &str, file: &Path) -> Picture {
    let shared = shared_worker(ctx);
    let finished = {
        let mut worker = lock(&shared);
        let finished = picture_worker::collect(&worker);
        for done in &finished {
            picture_schedule::finish(&mut worker.pending, &done.uri);
        }
        finished
    };
    for done in finished {
        store(ctx, done);
    }
    let held = ctx.data_mut(|d| {
        picture_cache::lookup(d.get_temp_mut_or_default::<Pictures>(cache_key()), uri)
    });
    let state = {
        let worker = lock(&shared);
        picture_schedule::state(held.as_ref().map(Option::is_some), &worker.pending, uri)
    };
    match state {
        State::Ready => held.flatten().map_or(Picture::Failed, Picture::Ready),
        State::Failed => Picture::Failed,
        State::Loading => Picture::Loading,
        State::Unrequested => {
            request(ctx, &shared, uri, file);
            Picture::Loading
        }
    }
}

/// Queue the decode of the picture at `file` under `uri`, unless it is already queued. A worker that is gone
/// makes the picture a miss at once.
fn request(ctx: &egui::Context, shared: &Mutex<Worker>, uri: &str, file: &Path) {
    let mut worker = lock(shared);
    if !picture_schedule::queue(&mut worker.pending, uri) {
        return;
    }
    let job = Job {
        uri: uri.to_owned(),
        file: file.to_path_buf(),
        ctx: ctx.clone(),
    };
    if picture_worker::submit(&worker, job) {
        return;
    }
    picture_schedule::finish(&mut worker.pending, uri);
    drop(worker);
    store(
        ctx,
        Done {
            uri: uri.to_owned(),
            image: None,
        },
    );
}

/// Upload a finished decode and keep it in the cache: a texture when it has pixels, a miss when it has none.
/// The entries the cache drops are released after the context lock is free, since a texture frees itself
/// through the context.
fn store(ctx: &egui::Context, done: Done) {
    let texture = done
        .image
        .map(|image| ctx.load_texture(done.uri.as_str(), image, TextureOptions::default()));
    let bytes = texture.as_ref().map_or(0, |t| {
        let [w, h] = t.size();
        texture_bytes(w, h)
    });
    let dropped = ctx.data_mut(|d| {
        picture_cache::insert(
            d.get_temp_mut_or_default::<Pictures>(cache_key()),
            &done.uri,
            texture,
            bytes,
        )
    });
    drop(dropped);
}

