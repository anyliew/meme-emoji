use skia_safe::Image;

use meme_generator_core::error::Error;
use meme_generator_utils::{
    builder::InputImage,
    encoder::{FrameAlign, GifInfo, make_gif_or_combined_gif},
    image::ImageExt,
    tools::{load_image, local_date, new_surface},
};

use crate::{options::NoOptions, register_meme};

fn nailoong_snowballs(
    images: Vec<InputImage>,
    _: Vec<String>,
    _: NoOptions,
) -> Result<Vec<u8>, Error> {
    let positions = [
        (128, 65), (128, 64), (127, 64), (128, 64), (128, 64),
        (128, 64), (129, 65), (156, 79), (143, 59), (134, 59),
        (131, 64), (124, 68), (120, 71), (119, 67), (121, 60),
        (120, 61), (120, 64), (119, 65), (119, 65), (118, 62),
        (118, 62),
    ];
    let sizes = [
        (54, 54), (54, 54), (54, 54), (54, 54), (54, 54),
        (54, 54), (54, 54), (54, 54), (54, 54), (54, 54),
        (54, 54), (54, 54), (54, 54), (54, 54), (54, 54),
        (54, 54), (54, 54), (54, 54), (54, 54), (54, 54),
        (54, 54),
    ];
    let func = |i: usize, images: Vec<Image>| {
        let frame = load_image(format!("nailoong_snowballs/{i}.png"))?;
        let mut surface = new_surface(frame.dimensions());
        let canvas = surface.canvas();
        if i == 8 {
            canvas.draw_image(&frame, (0, 0), None);
            return Ok(surface.image_snapshot());
        }
        let idx = if i < 8 { i } else { i - 1 };
        let user_head = images[0].resize_exact(sizes[idx]);
        canvas.draw_image(&user_head, positions[idx], None);
        canvas.draw_image(&frame, (0, 0), None);
        Ok(surface.image_snapshot())
    };
    make_gif_or_combined_gif(
        images,
        func,
        GifInfo {
            frame_num: 22,
            duration: 0.06,
        },
        FrameAlign::ExtendLoop,
    )
}

register_meme!(
    "nailoong_snowballs",
    nailoong_snowballs,
    min_images = 1,
    max_images = 1,
    keywords = &["扔雪球", "奶龙扔雪球"],
    date_created = local_date(2026, 12, 15),
    date_modified = local_date(2026, 12, 15),
);
