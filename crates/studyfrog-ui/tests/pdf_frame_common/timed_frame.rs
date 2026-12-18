use super::*;

/// One frame: input, update and layout, then tessellation; the time (ms) is for all of it.
pub fn timed_frame(f: &mut Frames, events: Vec<Event>) -> (Vec<Effect>, f64) {
    f.time += 1.0 / 60.0;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, f.size)),
        time: Some(f.time),
        max_texture_side: Some(f.max_side),
        events,
        ..Default::default()
    };
    let start = Instant::now();
    let mut fx = Vec::new();
    let model = &mut f.model;
    let mut out = f.ctx.run_ui(input, |ui| fx.extend(frame(model, ui)));
    out.textures_delta.clear(); // no graphics card to upload to
    let shapes = f.ctx.tessellate(out.shapes, out.pixels_per_point);
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    assert!(!shapes.is_empty());
    (fx, ms)
}

/// Deliver what `first` asks for, then draw and deliver until the screen asks for nothing more.
pub fn settle(f: &mut Frames, first: Vec<Effect>) {
    run(f, first);
    for _ in 0..30 {
        let fx = frame_of(f, Vec::new());
        if renders(&fx).is_empty() && view(f).requested.is_empty() {
            return;
        }
        run(f, fx);
    }
    panic!("the screen did not settle");
}

/// A picture painted in a frame: the texture's size in texels and the painted rectangle in points.
#[derive(Debug, Clone, Copy)]
pub struct Painted {
    pub texels: [usize; 2],
    pub rect: egui::Rect,
}

pub(super) fn collect(shape: &egui::Shape, out: &mut Vec<(egui::TextureId, egui::Rect)>) {
    match shape {
        egui::Shape::Vec(v) => v.iter().for_each(|s| collect(s, out)),
        egui::Shape::Rect(r) => out.extend(r.brush.as_ref().map(|b| (b.fill_texture_id, r.rect))),
        egui::Shape::Mesh(m) => out.push((m.texture_id, m.calc_bounds())),
        _ => {}
    }
}

/// One frame, returning the user textures (pictures, not the font atlas) it painted.
pub fn painted(f: &mut Frames) -> (Vec<Effect>, Vec<Painted>) {
    f.time += 1.0 / 60.0;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, f.size)),
        time: Some(f.time),
        max_texture_side: Some(f.max_side),
        ..Default::default()
    };
    let mut fx = Vec::new();
    let model = &mut f.model;
    let mut out = f.ctx.run_ui(input, |ui| fx.extend(frame(model, ui)));
    out.textures_delta.clear();
    let mut found = Vec::new();
    out.shapes
        .iter()
        .for_each(|c| collect(&c.shape, &mut found));
    let manager = f.ctx.tex_manager();
    let textures = manager.read();
    let pictures = found
        .into_iter()
        .filter(|(id, _)| matches!(id, egui::TextureId::Managed(n) if *n > 0))
        .filter_map(|(id, rect)| {
            let texels = textures.meta(id)?.size;
            Some(Painted { texels, rect })
        })
        .collect();
    (fx, pictures)
}

/// The largest picture on screen (the page being read), and its texels per physical pixel across.
pub fn page_sharpness(f: &mut Frames) -> (Painted, f32) {
    let (fx, pictures) = painted(f);
    assert!(renders(&fx).is_empty(), "settled before measuring: {fx:?}");
    let page = pictures
        .into_iter()
        .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
        .expect("a page picture is painted");
    let physical = page.rect.width() * f.ctx.pixels_per_point();
    (page, page.texels[0] as f32 / physical)
}
