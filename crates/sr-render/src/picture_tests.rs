//! The whole picture on the computer's own GPU, in a window that is never shown: the Modern Renderer's scene, the
//! game's 3dfx polygons of every kind over it, its 2D pictures and HUD, at several sizes, render scales and filters.

use super::*;
use crate::native::test_scene::TestScene;
use crate::window::Window;
use sr_runtime::depth::Kind;

fn hidden_window(size: (u32, u32)) -> Window {
    use windows::Win32::UI::WindowsAndMessaging::*;
    let hwnd = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), windows::core::w!("STATIC"), windows::core::w!("test"), WS_POPUP, 0, 0, size.0 as i32, size.1 as i32, None, None, None, None) }.unwrap();
    Window { hwnd: hwnd.0 as isize, size: Arc::new(AtomicU64::new((size.0 as u64) << 32 | size.1 as u64)), closed: Default::default(), exclusive: Default::default() }
}

/// The same numbers every time.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        (self.0 >> 33) as u32
    }
    fn of(&mut self, n: u32) -> u32 {
        self.next() % n
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * (self.next() & 0xffff) as f32 / 65535.0
    }
}

/// The 3dfx card's texture memory and palette.
struct Card {
    tmu: tex::TexMemory,
    palette: [u32; 256],
    ncc: [[u8; 48]; 2],
}

impl Card {
    fn new() -> Card {
        let mut r = Rng(1);
        let mut c = Card { tmu: tex::TexMemory::new(2 << 20), palette: [0; 256], ncc: [[0; 48]; 2] };
        c.tmu.ram.iter_mut().for_each(|b| *b = r.next() as u8);
        c.palette.iter_mut().for_each(|p| *p = r.next() & 0xff_ffff);
        c.ncc.iter_mut().flatten().for_each(|b| *b = r.next() as u8);
        c
    }

    fn context<'a>(&'a self, st: &'a GlideState, part: u8, kind: Kind) -> DrawContext<'a> {
        DrawContext { st, tmu: &self.tmu, palette: &self.palette, palette_gen: 7, ncc: &self.ncc, screen: (640, 480), part, kind }
    }
}

const FORMATS: [u32; 11] = [
    GR_TEXFMT_RGB_332,
    GR_TEXFMT_ALPHA_8,
    GR_TEXFMT_INTENSITY_8,
    GR_TEXFMT_ALPHA_INTENSITY_44,
    GR_TEXFMT_P_8,
    GR_TEXFMT_ARGB_8332,
    GR_TEXFMT_RGB_565,
    GR_TEXFMT_ARGB_1555,
    GR_TEXFMT_ARGB_4444,
    GR_TEXFMT_ALPHA_INTENSITY_88,
    GR_TEXFMT_AP_88,
];

/// A drawing state of any kind the Glide layer can ask for.
fn state(r: &mut Rng) -> GlideState {
    let mut st = GlideState::default();
    let combine = |r: &mut Rng| [1 + r.of(7), [0, 1, 2, 3, 4, 8, 9, 0xb, 0xc][r.of(9) as usize], r.of(2), r.of(3), (r.of(8) == 0) as u32];
    st.color_combine = combine(r);
    st.alpha_combine = combine(r);
    let large = r.of(5);
    (st.tex.valid, st.tex.start, st.tex.even_odd) = ((r.of(6) != 0) as u32, r.of(64) * 4096, 3);
    st.tex.info = TexInfo { small_lod: large + r.of(3), large_lod: large, aspect: r.of(7), format: FORMATS[r.of(11) as usize], data: 0 };
    if r.of(2) == 0 {
        st.blend = [[GR_BLEND_SRC_ALPHA, GR_BLEND_ONE_MINUS_SRC_ALPHA, GR_BLEND_ONE, GR_BLEND_ZERO], [GR_BLEND_ONE, GR_BLEND_ONE, GR_BLEND_ONE, GR_BLEND_ZERO], [GR_BLEND_ZERO, GR_BLEND_SRC_COLOR, GR_BLEND_ONE, GR_BLEND_ZERO]][r.of(3) as usize];
    }
    st.constant_color = r.next() << 1;
    st.fog_color = r.next() & 0xff_ffff;
    st.fog_mode = r.of(3);
    st.fog_table.iter_mut().enumerate().for_each(|(i, f)| *f = (i * 4) as u8);
    st.chromakey = (r.of(4) == 0) as u8;
    st.chromakey_value = 0;
    st.alpha_test = if r.of(3) == 0 { 4 } else { GR_CMP_ALWAYS };
    st.alpha_ref = r.of(128) as u8;
    st.filter = [r.of(2); 2];
    st.clamp = [r.of(2); 2];
    st.mipmap = r.of(3);
    if r.of(4) == 0 {
        st.clip = [r.of(200), r.of(150), 400 + r.of(240), 300 + r.of(180)];
    }
    st
}

/// A few triangles around a point, `near` .. `near` * 4 units away. `ooz`: the Glide layer's marks (-1 a back face, -2 a
/// 2D shape).
fn triangles(r: &mut Rng, near: f32, size: f32, ooz: f32) -> Vec<Vertex> {
    let mut out = Vec::new();
    let (cx, cy) = (r.range(-120.0, 760.0), r.range(0.0, 480.0));
    for _ in 0..3 * (1 + r.of(6)) {
        let z = r.range(near, near * 4.0);
        let oow = 1.0 / z;
        out.push(Vertex {
            x: cx + r.range(-size, size),
            y: cy + r.range(-size, size),
            ooz,
            oow,
            r: r.range(0.0, 255.0),
            g: r.range(0.0, 255.0),
            b: r.range(0.0, 255.0),
            a: r.range(0.0, 255.0),
            sow: r.range(0.0, 512.0) * oow,
            tow: r.range(0.0, 512.0) * oow,
            tmu_oow: oow,
        });
    }
    out
}

/// One frame as the game draws it: the sky, the world (the Modern Renderer's view first, if any), objects of every kind,
/// the mirror, 2D pictures with the HUD at the view's sides, 2D shapes.
fn draw(b: &mut D3dBackend, card: &Card, scene: Option<&TestScene>, race: bool, seed: u64) {
    let mut r = Rng(seed);
    b.open(640, 480).unwrap();
    let plain = GlideState::default();
    b.clear(&card.context(&plain, 0, Kind::Scenery), r.next() & 0xff_ffff, 255, 0xffff);
    let mut fd = crate::native::FrameData::default();
    if let (Some(s), true) = (scene, race) {
        s.frame(seed as f64 * 0.37, &mut fd);
        b.native_frame(&fd).unwrap();
    }
    for view in 0..if race { 2 } else { 0 } {
        b.begin_view();
        if scene.is_some() {
            b.native_view(&fd, view).unwrap();
        }
        for _ in 0..40 {
            let mut st = state(&mut r);
            if view == 1 {
                st.clip = [230, 14, 410, 78];
            }
            let (kind, part) = [(Kind::Scenery, 0), (Kind::Scenery, 5), (Kind::Car, 0x81), (Kind::Car, 0x82), (Kind::Wheel, 0x83), (Kind::Shadow, 0), (Kind::Smoke, 0), (Kind::Marks, 0)][r.of(8) as usize];
            let (near, size) = (r.range(60.0, 4000.0), r.range(10.0, 160.0));
            let v = triangles(&mut r, near, size, if part != 0 && seed % 5 == 2 { -1.0 } else { 1.0 });
            b.triangles(&card.context(&st, part, kind), &v);
        }
    }
    // the game's picture: lettering-like detail
    let hud = |x: u32, y: u32| (y < 60 && (x / 3 + y / 2) % 3 != 0) || (y > 400 && !(128..480).contains(&x));
    let mut pixels = Vec::new();
    let mut mask = Vec::new();
    for y in 0..480u32 {
        for x in 0..640u32 {
            pixels.push((x.wrapping_mul(2654435761) ^ y.wrapping_mul(40503)) as u16);
            mask.push(!race || hud(x, y));
        }
    }
    let part = |x0, x1, y0, y1, anchor| LfbPart { x0, x1, y0, y1, anchor };
    let parts = if race { vec![part(0, 640, 0, 60, 2), part(0, 320, 60, 480, -1), part(320, 640, 60, 480, 1)] } else { vec![part(0, 640, 0, 480, 0)] };
    let (w, h) = (48, 20);
    let pic = Arc::new(Picture { key: 11 + seed % 3, w, h, rgba: (0..w * h).map(|i| if i % 7 == 0 { 0 } else { 0xff00_0000 | (i * 0x01_0305) & 0xff_ffff }).collect() });
    let sprites: Vec<Sprite2D> =
        [(-1, 30.0), (0, 250.0), (1, 500.0)].iter().map(|&(anchor, x)| Sprite2D { pic: pic.clone(), dst: [x, 320.0, 96.0, 48.0], clip: [x as i32 + 4, 324, x as i32 + 90, 480], anchor }).collect();
    b.lfb_write((0, 0, 640, 480), &pixels, &mask, &parts, race.then_some((1, seed)), &sprites);
    for _ in 0..6 {
        let mut st = state(&mut r);
        st.fog_mode = GR_FOG_DISABLE;
        let v = triangles(&mut r, 1.0, 60.0, -2.0);
        b.triangles(&card.context(&st, 0, Kind::Scenery), &v);
    }
    b.swap(1);
}

/// The pixels of the picture just shown.
fn pixels(b: &D3dBackend) -> (u32, u32, Vec<u32>) {
    let (srv, w, h) = match (&b.out, &b.scene) {
        (Some(o), _) => (&o.srv, o.width, o.height),
        (_, Some(s)) => (&s.srv, s.width, s.height),
        _ => panic!("no picture"),
    };
    unsafe {
        let tex: ID3D11Texture2D = srv.GetResource().unwrap().cast().unwrap();
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        tex.GetDesc(&mut desc);
        let sd = D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0, ..desc };
        let mut staging = None;
        b.device.CreateTexture2D(&sd, None, Some(&mut staging)).unwrap();
        let staging = staging.unwrap();
        b.ctx.CopyResource(&staging, &tex);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        b.ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
        let mut px = Vec::new();
        for y in 0..h {
            px.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add((y * m.RowPitch) as usize) as *const u32, w as usize));
        }
        b.ctx.Unmap(&staging, 0);
        (w, h, px)
    }
}

fn hash(px: &[u32]) -> u64 {
    px.iter().fold(0xcbf2_9ce4_8422_2325, |h, &p| (h ^ p as u64).wrapping_mul(0x0100_0000_01b3))
}

/// Checksums of many frames, to compare two versions of the renderer on one computer (`--ignored --nocapture`).
#[test]
#[ignore]
fn checksums() {
    use crate::display::Aspect;
    let of = |window: (u32, u32), aspect: Aspect| {
        let (scene, card) = (TestScene::build(), Card::new());
        for (scale, filter, depth, modern) in [
            (100, Filter::Bilinear, false, true),
            (100, Filter::Nearest, true, true),
            (50, Filter::Game, true, true),
            (150, Filter::Bilinear, false, true),
            (100, Filter::Game, true, false),
            (100, Filter::Nearest, false, false),
            (200, Filter::Bilinear, true, false),
        ] {
            let w = hidden_window(window);
            let mut b = D3dBackend::new(&w, RenderSettings { aspect, render_scale: scale, filter, depth, vsync: false, ..Default::default() }).unwrap();
            if modern {
                b.native_scene(&scene.scene).unwrap();
            }
            let mut sums = Vec::new();
            for (k, race) in [false, true, true, true, false, true].into_iter().enumerate() {
                draw(&mut b, &card, modern.then_some(&scene), race, k as u64 + 1);
                let (pw, ph, px) = pixels(&b);
                sums.push(format!("{pw}x{ph}:{:016x}", hash(&px)));
            }
            println!("SUM {window:?} {aspect:?} {scale} {filter:?} depth {depth} modern {modern} {}", sums.join(" "));
        }
    };
    // (each size has its own device)
    std::thread::scope(|s| {
        for (window, aspect) in [((1280, 720), Aspect::Auto), ((1024, 768), Aspect::Auto), ((2560, 1080), Aspect::Auto), ((1365, 768), Aspect::Classic4x3)] {
            s.spawn(move || of(window, aspect));
        }
    });
}
