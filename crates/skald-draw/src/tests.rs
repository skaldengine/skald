use super::*;

const WHOLE: [u32; 3] = [8, 8, 1];

fn draw() -> Draw {
    Draw::new("things", "raster_draw.slang", ["vs", "fs"])
}
fn on(image: Slot) -> Target {
    Target { image, clear: None }
}
fn with(fill: impl FnOnce(&mut Plan)) -> anyhow::Result<Pass> {
    let mut p = Plan::new::<[f32; 2]>("trial");
    fill(&mut p);
    p.done()
}
fn sentence(fill: impl FnOnce(&mut Plan)) -> String {
    with(fill).expect_err("the pass should have been refused").to_string()
}
fn buffers(p: &mut Plan, n: usize) -> Vec<Slot> {
    (0..n).map(|_| p.buffer("table")).collect()
}
fn images(p: &mut Plan, n: usize, format: Format) -> Vec<Slot> {
    (0..n).map(|_| p.image("picture", format)).collect()
}

#[test]
fn a_step_uses_at_most_eight_buffers() {
    let fill = |n| {
        move |p: &mut Plan| {
            let mut all = buffers(p, n);
            let last = all.split_off(n - 1);
            p.step(Step::compute("a.slang", "sort", WHOLE).reads(&all).writes(&last));
        }
    };
    assert!(with(fill(8)).is_ok());
    assert_eq!(
        sentence(fill(9)),
        "The step 'sort' of the pass 'trial' uses 9 buffers, a browser allows 8. Put some of them into one buffer or \
         split the step."
    );
}
#[test]
fn a_step_reads_at_most_sixteen_images() {
    let fill = |n| {
        move |p: &mut Plan| {
            let all = images(p, n, Format::Rgba8);
            p.step(Step::compute("a.slang", "mix", WHOLE).reads(&all));
        }
    };
    assert!(with(fill(16)).is_ok());
    assert!(sentence(fill(17)).contains("reads 17 images, a browser allows 16"));
}
#[test]
fn the_sheets_of_a_draw_count_among_the_images() {
    let fill = |sheets| {
        move |p: &mut Plan| {
            let mut all = images(p, 15, Format::Rgba8);
            let target = all.split_off(14);
            p.step(Step::raster(&[on(target[0])], None, &[draw().sheets(sheets), draw()]).reads(&all));
        }
    };
    assert!(with(fill(2)).is_ok());
    assert!(sentence(fill(3)).contains("reads 17 images, a browser allows 16"));
}
#[test]
fn a_card_can_draw_on_more_formats_than_every_browser() {
    let fill = |also| {
        move |p: &mut Plan| {
            let scene = p.image("scene", Format::Rg11b10F);
            if also {
                p.draws_also_on(Format::Rg11b10F);
            }
            p.step(Step::raster(&[on(scene)], None, &[draw().blend(Blend::Premul)]));
        }
    };
    assert!(with(fill(true)).is_ok());
    assert!(sentence(fill(false)).contains("draws on the image 'scene' as Rg11b10F"));
}
#[test]
fn a_step_writes_at_most_four_images() {
    let fill = |n| {
        move |p: &mut Plan| {
            let all = images(p, n, Format::Rgba16F);
            p.step(Step::compute("a.slang", "shade", WHOLE).writes(&all));
        }
    };
    assert!(with(fill(4)).is_ok());
    assert!(sentence(fill(5)).contains("writes 5 images, a browser allows 4"));
}
#[test]
fn a_step_writes_only_formats_every_browser_can_write() {
    let fill = |format| {
        move |p: &mut Plan| {
            let all = images(p, 1, format);
            p.step(Step::compute("a.slang", "shade", WHOLE).writes(&all));
        }
    };
    for format in [Format::Rgba8, Format::Rgba16F, Format::R32F, Format::R32U, Format::Rg32U] {
        assert!(with(fill(format)).is_ok(), "{format:?}");
    }
    for format in [Format::R8, Format::Rg8, Format::Rg16F, Format::Rg11b10F, Format::Depth32F] {
        assert!(sentence(fill(format)).contains(&format!("writes the image 'picture' as {format:?}")));
    }
}
#[test]
fn a_group_has_at_most_256_points() {
    let fill = |group| move |p: &mut Plan| p.step(Step::compute("a.slang", "sort", group));
    assert!(with(fill([16, 16, 1])).is_ok() && with(fill([256, 1, 1])).is_ok());
    for group in [[16, 16, 2], [512, 1, 1], [1, 1, 128], [0, 8, 8], [u32::MAX; 3]] {
        assert!(sentence(fill(group)).contains("A browser allows 256 together"), "{group:?}");
    }
}
#[test]
fn a_block_has_at_most_128_bytes() {
    let fill = |n| {
        move |p: &mut Plan| {
            let (tables, all) = (buffers(p, 8), images(p, n, Format::Rgba8));
            p.step(Step::compute("a.slang", "mix", WHOLE).reads(&[tables, all].concat()));
        }
    };
    assert_eq!(with(fill(14)).unwrap().block(), BLOCK);
    assert!(sentence(fill(15)).contains("hands 132 bytes to its shaders"));
}
#[test]
fn values_come_in_whole_words() {
    let mut p = Plan::new::<[u8; 3]>("trial");
    p.step(Step::compute("a.slang", "mix", WHOLE));
    assert!(p.done().unwrap_err().to_string().contains("have 3 bytes, that has to be a multiple of 4"));
}
#[test]
fn a_step_draws_on_at_most_eight_images() {
    let fill = |n| {
        move |p: &mut Plan| {
            let all: Vec<_> = images(p, n, Format::R8).into_iter().map(on).collect();
            p.step(Step::raster(&all, None, &[draw()]));
        }
    };
    assert!(with(fill(8)).is_ok());
    assert!(sentence(fill(9)).contains("draws on 9 images at once, a browser allows 8"));
}
#[test]
fn a_step_draws_at_most_32_bytes_per_pixel() {
    let fill = |last| {
        move |p: &mut Plan| {
            let mut all = images(p, 3, Format::Rgba16F);
            all.extend(images(p, 1, Format::R8));
            all.extend(images(p, 1, last));
            let all: Vec<_> = all.into_iter().map(on).collect();
            p.step(Step::raster(&all, None, &[draw()]));
        }
    };
    assert!(with(fill(Format::R32U)).is_ok());
    assert!(sentence(fill(Format::Rg32U)).contains("draws 36 bytes per pixel, a browser allows 32"));
}
#[test]
fn a_step_draws_only_on_formats_every_browser_can_draw() {
    let fill = |format| {
        move |p: &mut Plan| {
            let image = p.image("scene", format);
            p.step(Step::raster(&[on(image)], None, &[draw()]));
        }
    };
    assert!(with(fill(Format::Rg32U)).is_ok());
    assert!(sentence(fill(Format::Rg11b10F)).contains("as Rg11b10F, not every browser can"));
    assert!(sentence(fill(Format::Depth32F)).contains("as Depth32F, not every browser can"));
}
#[test]
fn whole_numbers_do_not_blend() {
    let fill = |format| {
        move |p: &mut Plan| {
            let image = p.image("ids", format);
            p.step(Step::raster(&[on(image)], None, &[draw().blend(Blend::Add)]));
        }
    };
    assert!(with(fill(Format::Rgba16F)).is_ok());
    assert!(sentence(fill(Format::Rg32U)).contains("a browser cannot do that with Rg32U"));
}
#[test]
fn a_step_does_not_read_what_it_changes() {
    let both = sentence(|p| {
        let image = p.image("history", Format::Rgba16F);
        p.step(Step::compute("a.slang", "smooth", WHOLE).reads(&[image]).writes(&[image]));
    });
    assert!(both.contains("names the image 'history' twice") && both.contains("Intel HD 620"));
    let drawn = sentence(|p| {
        let image = p.image("scene", Format::Rgba16F);
        p.step(Step::raster(&[on(image)], None, &[draw()]).reads(&[image]));
    });
    assert!(drawn.contains("names the image 'scene' twice"));
}
#[test]
fn drawing_changes_only_its_targets() {
    let text = sentence(|p| {
        let (image, table) = (p.image("scene", Format::Rgba16F), p.buffer("asked"));
        p.step(Step::raster(&[on(image)], None, &[draw()]).writes(&[table]));
    });
    assert!(text.contains("draws and also writes"));
    assert!(sentence(|p| p.step(Step::raster(&[], None, &[draw()]))).contains("has no image to draw on"));
    let text = sentence(|p| {
        let image = p.image("scene", Format::Rgba16F);
        p.step(Step::raster(&[on(image)], None, &[]));
    });
    assert!(text.contains("draws nothing"));
}
#[test]
fn depth_and_count_have_the_right_kind() {
    let depth = |format| {
        move |p: &mut Plan| {
            let image = p.image("depth", format);
            p.step(Step::raster(&[], Some(Depth { image, clear: Some(0.0), writes: true }), &[draw()]));
        }
    };
    assert!(with(depth(Format::Depth32F)).is_ok());
    assert!(sentence(depth(Format::R32F)).contains("has a depth image that is not Depth32F"));
    let count = sentence(|p| {
        let table = p.buffer("count");
        p.step(Step::compute_counted("a.slang", "sort", WHOLE, table, 0).writes(&[table]));
    });
    assert!(count.contains("a buffer which it does not write"));
}
#[test]
fn slots_belong_to_one_pass() {
    let text = sentence(|p| p.step(Step::compute("a.slang", "mix", WHOLE).reads(&[Slot::Buffer(3)])));
    assert!(text.contains("belongs to another pass"));
    assert!(sentence(|_| {}).contains("has no steps"));
}
#[test]
fn a_pass_knows_what_it_hands_over_and_what_it_changes() {
    let pass = with(|p| {
        let (table, shown) = (p.buffer("things"), p.image("shown", Format::Rgba16F));
        let (from, to) = (p.image("from", Format::Rgba8), p.image("to", Format::Rgba16F));
        p.step(Step::compute("a.slang", "mix", WHOLE).reads(&[table, from]).writes(&[to]));
        p.step(Step::raster(&[on(shown)], None, &[draw(), draw()]).reads(&[to]));
    })
    .unwrap();
    assert_eq!((pass.numbers(), pass.changes()), (&[1, 2][..], &[0, 2][..]));
    assert_eq!((pass.block(), pass.jobs()), (8 + 8 + 2 * 4, 3));
}
#[test]
fn the_group_is_the_one_in_the_shader() {
    let pass = with(|p| p.step(Step::compute("a.slang", "sort", [64, 1, 1]))).unwrap();
    let agrees = |text: &'static str| pass.agrees_with(|_| Ok(text.into())).map_err(|e| format!("{e:#}"));
    let other = "[shader(\"compute\")] [numthreads(8, 8, 1)]\nvoid mix(uint3 id) {}\n";
    let sort = |head: &str| format!("{other}[shader(\"compute\")] {head}\nvoid sort(uint3 id) {{}}").leak() as &str;
    assert_eq!(agrees(sort("[numthreads(64, 1, 1)]")), Ok(()));
    assert!(agrees(sort("[numthreads(32, 1, 1)]")).unwrap_err().contains("a.slang says [32, 1, 1]"));
    assert!(agrees(sort("")).unwrap_err().contains("has no compute step 'sort'"));
    assert!(agrees(other).unwrap_err().contains("has no compute step 'sort'"));
}
