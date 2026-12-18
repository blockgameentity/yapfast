//! Inline file previews. Never hand a covered spoiler to the renderer.

use rune::{El, row, text};
use yapfast_core::{chat::Attachment, i18n::tr};

use crate::{
    look::{Look, type_},
    pictures,
    window::Window,
};

pub fn view(w: &Window, item: &str, index: usize, file: &Attachment) -> El {
    let look = &w.look;
    if file.spoiler {
        let key = format!("spoiler/{item}/{index}");
        if !w.revealed.contains(&key) {
            return card(look, tr("Spoiler"))
                .key(&key)
                .role("button")
                .label(tr("Spoiler"))
                .focusable(true)
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.revealed.insert(key.clone());
                });
        }
    }
    if let Some(picture) = &file.preview
        && let Some(image) = pictures::image(picture)
    {
        let width = picture.width.max(1) as f32;
        let height = picture.height.max(1) as f32;
        let (max_w, max_h) = match file.placement {
            yapfast_core::chat::Placement::Thumbnail(_) => (80.0, 80.0),
            yapfast_core::chat::Placement::Sticker => (160.0, 160.0),
            _ => (400.0, 300.0),
        };
        let scale = (max_w / width).min(max_h / height).min(1.0);
        let mut el = image
            .size(width * scale, height * scale)
            .max_w_full()
            .radius(8.0)
            .label(file.description.as_deref().unwrap_or(&file.name));
        if file.image {
            let item = item.to_owned();
            el = el
                .key(format!("image/{item}/{index}"))
                .role("button")
                .focusable(true)
                .on_press(move |w: &mut Window| {
                    w.dispatch(yapfast_core::application::Action::ViewImage {
                        item: item.clone(),
                        index,
                    });
                });
        }
        return el;
    }
    card(look, &file.name)
}

fn card(look: &Look, label: &str) -> El {
    row()
        .max_w_full()
        .px(12.0)
        .py(10.0)
        .radius(8.0)
        .fill(look.raised)
        .child(
            text(label.to_owned())
                .font(type_::ROW)
                .color(look.secondary)
                .truncate(),
        )
}
