//! Scene viewer: a battle stage, characters playing motions, and a camera shot, drawn with the game's own data.
//!
//!   bake_engine --data <BakeData dir> [--stage CLS] [--preset N]
//!               [--char CHR[:MOTION[:x,z,yaw]]]... [--camera FILE:SHOT[:anchor char]]
//!               [--frames N] [--start F] [--out DIR] [--scale S] [--window]
//!               [--layout N] [--eye x,y,z --target x,y,z --fov RAD]   (override the preset / camera)
//!
//! <BakeData dir> is the patch tool's output folder: extract_CPK/rom (game files), work/EBOOT_dec.BIN (file
//! registry) and work/names_rom.csv (file names). Characters default to the battle formation (x = -5 and +5,
//! turned 45 degrees towards each other, as read from the running game). Without --camera the preset's stage
//! camera is used. Frames go to DIR/frame_NNNN.png, or to a window with --window.
mod formats;
mod render;

use formats::*;
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::path::PathBuf;

const STAGES: [&str; 16] = [
    "NSP", "CLS", "ROU", "HAI", "SGT", "TKS", "BRD", "HOS", "SRE", "KRM", "SRM", "CTY", "NSM",
    "NSN", "SRN", "HAV",
];
const PSP_W: u32 = 480;
const PSP_H: u32 = 272;

struct Data {
    rom: PathBuf,
    names: HashMap<String, u32>,
    registry: Registry,
}

impl Data {
    fn load(dir: &str) -> Data {
        let dir = PathBuf::from(dir);
        let csv =
            std::fs::read_to_string(dir.join("work/names_rom.csv")).expect("work/names_rom.csv");
        let names = csv
            .lines()
            .skip(1)
            .filter_map(|l| {
                let mut f = l.split(',');
                let id = f.next()?.parse().ok()?;
                Some((f.next()?.to_string(), id))
            })
            .collect();
        let eboot = std::fs::read(dir.join("work/EBOOT_dec.BIN")).expect("work/EBOOT_dec.BIN");
        Data {
            rom: dir.join("extract_CPK/rom"),
            names,
            registry: Registry::new(eboot),
        }
    }
    fn file(&self, id: u32) -> Vec<u8> {
        let p = std::fs::read_dir(&self.rom)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with(&format!("ID{id:05}."))
            })
            .unwrap_or_else(|| panic!("file ID{id:05} not found"));
        std::fs::read(p.path()).unwrap()
    }
    fn named(&self, name: &str) -> Vec<u8> {
        self.file(
            *self
                .names
                .get(name)
                .unwrap_or_else(|| panic!("no file named {name}")),
        )
    }
}

/// A model placed in the world: its draws are re-posed each frame.
struct Actor {
    model: Model,
    tex_set: usize,
    world: Mat4,
    motion: Option<Motion>,
}

impl Actor {
    /// World-space vertices of every draw at a motion frame.
    fn vertices(&self, frame: f32) -> Vec<(Vec<Vertex>, i32, u32)> {
        let pose = self
            .motion
            .as_ref()
            .map(|m| m.sample(frame % m.frames.max(1) as f32))
            .unwrap_or_default();
        let (nodes, skinned) = self.model.pose(&pose);
        self.model
            .draws
            .iter()
            .map(|d| {
                let m = self.world * nodes[d.node];
                let verts = d
                    .verts
                    .iter()
                    .zip(&d.src)
                    .map(|(v, s)| {
                        let p = s
                            .and_then(|s| skinned.get(&s))
                            .map_or(Vec3::from(v.pos), |(p, _)| *p);
                        Vertex {
                            pos: m.transform_point3(p).into(),
                            ..*v
                        }
                    })
                    .collect();
                (verts, d.texture, d.flags)
            })
            .collect()
    }
}

struct Args {
    data: String,
    stage: usize,
    preset: usize,
    chars: Vec<String>,
    camera: Option<String>,
    frames: u32,
    start: f32,
    out: String,
    scale: u32,
    window: bool,
    layout: Option<usize>,
    raw_cam: Option<CameraState>,
}

fn args() -> Args {
    let mut a = Args {
        data: String::new(),
        stage: 1,
        preset: 0,
        chars: vec![],
        camera: None,
        frames: 1,
        start: 0.0,
        out: "frames".into(),
        scale: 2,
        window: false,
        layout: None,
        raw_cam: None,
    };
    let vec = |s: String| -> Vec3 {
        Vec3::from_slice(
            &s.split(',')
                .map(|n| n.parse().unwrap())
                .collect::<Vec<f32>>(),
        )
    };
    let mut raw = CameraState {
        eye: Vec3::ZERO,
        target: Vec3::ZERO,
        roll: 0.0,
        fov: 0.6109,
    };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().unwrap_or_else(|| panic!("{k} needs a value"));
        match k.as_str() {
            "--data" => a.data = v(),
            "--stage" => {
                let s = v();
                a.stage = s.parse().unwrap_or_else(|_| {
                    STAGES
                        .iter()
                        .position(|n| n.eq_ignore_ascii_case(&s))
                        .expect("stage name")
                })
            }
            "--preset" => a.preset = v().parse().unwrap(),
            "--char" => a.chars.push(v()),
            "--camera" => a.camera = Some(v()),
            "--frames" => a.frames = v().parse().unwrap(),
            "--start" => a.start = v().parse().unwrap(),
            "--out" => a.out = v(),
            "--scale" => a.scale = v().parse().unwrap(),
            "--window" => a.window = true,
            "--layout" => a.layout = Some(v().parse().unwrap()),
            "--eye" => (raw.eye, a.raw_cam) = (vec(v()), Some(raw)),
            "--target" => raw.target = vec(v()),
            "--fov" => raw.fov = v().parse().unwrap(),
            _ => panic!("unknown argument {k} (see the comment at the top of src/main.rs)"),
        }
    }
    assert!(!a.data.is_empty(), "--data <BakeData dir> is required");
    a.raw_cam = a.raw_cam.map(|_| raw);
    a
}

/// Everything needed to draw any frame of the scene.
struct Scene {
    actors: Vec<Actor>,
    stage_parts: Vec<(Vec<Vertex>, i32, u32)>,
    stage_tex: usize,
    preset: Preset,
    /// (file, shot, anchor, still frame for the P files)
    camera: Option<(CameraFile, usize, Mat4, Option<f32>)>,
    start: f32,
    raw_cam: Option<CameraState>,
}

impl Scene {
    fn build(a: &Args, data: &Data, r: &mut render::Renderer) -> Scene {
        // stage: registry category 4, s + 0x00 models ... s + 0x60 layouts (docs/stage-format.md)
        let s = a.stage;
        let reg = |k: usize| data.file(data.registry.get(4, s + k));
        let mut stage = Stage::parse(&reg(0x20), &reg(0x30), &reg(0x40), &reg(0x50), &reg(0x60));
        let bundle = reg(0);
        let models: Vec<Model> = amb_entries(&bundle).into_iter().map(Model::parse).collect();
        r.add_textures(0, &textures(&reg(0x10)));
        assert!(
            a.preset < stage.presets.len(),
            "preset {} out of range ({} presets)",
            a.preset,
            stage.presets.len()
        );
        let preset = stage.presets.swap_remove(a.preset);
        let mut stage_parts = Vec::new();
        for p in &stage.layouts[a.layout.unwrap_or(preset.layout)] {
            if !p.shown || p.cam_attached {
                continue; // shortcut: camera-attached parts (skies) are skipped; add them when an outdoor stage needs it
            }
            let pm = placement_matrix(p);
            let model = &models[stage.part_models[p.part]];
            let (nodes, _) = model.pose(&[]);
            for d in &model.draws {
                let m = pm * nodes[d.node];
                let verts = d
                    .verts
                    .iter()
                    .map(|v| Vertex {
                        pos: m.transform_point3(v.pos.into()).into(),
                        ..*v
                    })
                    .collect();
                stage_parts.push((verts, d.texture, d.flags));
            }
        }

        // characters: CHR[:MOTION[:x,z,yaw]]
        let mut actors = Vec::new();
        for (i, c) in a.chars.iter().enumerate() {
            let mut f = c.split(':');
            let chr = f.next().unwrap().to_uppercase();
            let model = Model::parse(&data.named(&format!("rom/chara/{chr}/{chr}.amo")));
            r.add_textures(
                1 + i,
                &textures(&data.named(&format!("rom/chara/{chr}/{chr}.amt"))),
            );
            let motion = f
                .next()
                .filter(|m| !m.is_empty())
                .map(|m| Motion::parse(&data.named(&format!("rom/chara/{chr}/MOTION/{m}.amm"))));
            let (x, z, yaw) = match f.next() {
                Some(p) => {
                    let v: Vec<f32> = p.split(',').map(|n| n.parse().unwrap()).collect();
                    (v[0], v[1], v[2])
                }
                None if i == 0 => (-5.0, 0.0, 45.0),
                None => (5.0, 0.0, -45.0),
            };
            let world = Mat4::from_translation(Vec3::new(x, 0.0, z))
                * Mat4::from_rotation_y(yaw.to_radians());
            actors.push(Actor {
                model,
                tex_set: 1 + i,
                world,
                motion,
            });
        }

        // camera: --camera FILE:SHOT[:anchor], else the preset's stage camera
        let camera = match &a.camera {
            Some(c) => {
                let f: Vec<&str> = c.split(':').collect();
                let file = CameraFile::parse(&data.named(&format!("rom/camera/{}.amc", f[0])));
                let anchor = f.get(2).map_or(Mat4::IDENTITY, |i| {
                    actors[i.parse::<usize>().unwrap()].world
                });
                Some((file, f[1].parse().unwrap(), anchor, None))
            }
            // preset camera (SCENE_PRESET, FUN_0000c0d8): ranges 0-1 (P files) = shot 0 held at frame n,
            // ranges 2-3 (M files) = shot n played from frame 0
            None => stage.camera_shot(preset.camera).map(|(k, n)| {
                let file =
                    CameraFile::parse(&data.file(data.registry.get(0x18, stage.cams[k] as usize)));
                if k < 2 {
                    (file, 0, Mat4::IDENTITY, Some(n as f32))
                } else {
                    (file, n, Mat4::IDENTITY, None)
                }
            }),
        };
        Scene {
            actors,
            stage_parts,
            stage_tex: 0,
            preset,
            camera,
            start: a.start,
            raw_cam: a.raw_cam,
        }
    }

    fn view_proj(&self, frame: f32) -> Mat4 {
        let cam = match (&self.raw_cam, &self.camera) {
            (Some(c), _) => *c,
            (None, cam) => match cam {
                Some((file, shot, anchor, still)) => {
                    let c = file.sample(*shot, still.unwrap_or(frame));
                    CameraState {
                        eye: anchor.transform_point3(c.eye),
                        target: anchor.transform_point3(c.target),
                        ..c
                    }
                }
                None => CameraState {
                    eye: Vec3::new(0.0, 12.0, 40.0),
                    target: Vec3::new(0.0, 10.0, 0.0),
                    roll: 0.0,
                    fov: 0.6109,
                },
            },
        };
        let fwd = (cam.target - cam.eye).normalize();
        let up = glam::Quat::from_axis_angle(fwd, cam.roll) * Vec3::Y;
        // assumption: the FOV is vertical (not yet checked against the GE projection)
        glam::camera::rh::proj::directx::perspective(
            cam.fov,
            PSP_W as f32 / PSP_H as f32,
            1.0,
            5000.0,
        ) * glam::camera::rh::view::look_at_mat4(cam.eye, cam.target, up)
    }

    fn frame<'a>(
        &'a self,
        f: f32,
        posed: &'a [(Vec<Vertex>, i32, u32, usize)],
    ) -> render::Frame<'a> {
        let p = &self.preset;
        let mut items: Vec<render::Item> = self
            .stage_parts
            .iter()
            .map(|(v, t, fl)| render::Item {
                verts: v,
                texture: (*t >= 0).then_some((self.stage_tex, *t)),
                flags: *fl,
            })
            .collect();
        items.extend(posed.iter().map(|(v, t, fl, set)| render::Item {
            verts: v,
            texture: (*t >= 0).then_some((*set, *t)),
            flags: *fl,
        }));
        render::Frame {
            view_proj: self.view_proj(f),
            clear: p.clear,
            fog: Some((p.fog.0, p.fog.1, p.fog_color)),
            items,
        }
    }

    fn posed(&self, f: f32) -> Vec<(Vec<Vertex>, i32, u32, usize)> {
        self.actors
            .iter()
            .flat_map(|a| {
                a.vertices(self.start + f)
                    .into_iter()
                    .map(move |(v, t, fl)| (v, t, fl, a.tex_set))
            })
            .collect()
    }
}

fn gpu() -> (wgpu::Device, wgpu::Queue) {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .expect("no GPU adapter");
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        .expect("no GPU device")
}

fn main() {
    let a = args();
    let data = Data::load(&a.data);
    if a.window {
        window::run(a, data);
        return;
    }
    let (device, queue) = gpu();
    let mut r = render::Renderer::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);
    let scene = Scene::build(&a, &data, &mut r);
    std::fs::create_dir_all(&a.out).unwrap();
    let (w, h) = (PSP_W * a.scale, PSP_H * a.scale);
    assert!(
        w * 4 % 256 == 0,
        "--scale must make the width a multiple of 64 (use an even scale)"
    );
    for f in 0..a.frames {
        let posed = scene.posed(f as f32);
        let rgba = r.draw_to_image(&scene.frame(f as f32, &posed), w, h);
        let path = format!("{}/frame_{f:04}.png", a.out);
        image::save_buffer(&path, &rgba, w, h, image::ColorType::Rgba8).unwrap();
    }
    println!("{} frames -> {}", a.frames, a.out);
}

mod window {
    use super::*;
    use std::sync::Arc;
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::window::{Window, WindowId};

    struct App {
        args: Args,
        data: Data,
        state: Option<(
            Arc<Window>,
            wgpu::Surface<'static>,
            render::Renderer,
            Scene,
            std::time::Instant,
        )>,
    }

    impl ApplicationHandler for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.state.is_some() {
                return;
            }
            let size =
                winit::dpi::LogicalSize::new(PSP_W * self.args.scale, PSP_H * self.args.scale);
            let win = Arc::new(
                el.create_window(
                    Window::default_attributes()
                        .with_title("Bakemonogatari Portable scene viewer")
                        .with_inner_size(size),
                )
                .unwrap(),
            );
            let instance = wgpu::Instance::new(
                wgpu::InstanceDescriptor::new_without_display_handle_from_env(),
            );
            let surface = instance.create_surface(win.clone()).unwrap();
            let adapter =
                pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    compatible_surface: Some(&surface),
                    ..Default::default()
                }))
                .expect("no GPU adapter");
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("no GPU device");
            let caps = surface.get_capabilities(&adapter);
            let format = caps
                .formats
                .iter()
                .copied()
                .find(|f| !f.is_srgb())
                .unwrap_or(caps.formats[0]);
            let px = win.inner_size();
            surface.configure(
                &device,
                &wgpu::SurfaceConfiguration {
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    format,
                    width: px.width,
                    height: px.height,
                    present_mode: wgpu::PresentMode::AutoVsync,
                    desired_maximum_frame_latency: 2,
                    alpha_mode: caps.alpha_modes[0],
                    color_space: Default::default(),
                    view_formats: vec![],
                },
            );
            let mut r = render::Renderer::new(device, queue, format);
            let scene = Scene::build(&self.args, &self.data, &mut r);
            self.state = Some((win.clone(), surface, r, scene, std::time::Instant::now()));
            win.request_redraw();
        }

        fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            let Some((win, surface, r, scene, t0)) = &mut self.state else {
                return;
            };
            match event {
                WindowEvent::CloseRequested => el.exit(),
                WindowEvent::RedrawRequested => {
                    let f = (t0.elapsed().as_secs_f32() * 60.0).floor(); // the game runs at 60 frames per second
                    let (wgpu::CurrentSurfaceTexture::Success(frame)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(frame)) =
                        surface.get_current_texture()
                    else {
                        win.request_redraw();
                        return;
                    };
                    let px = win.inner_size();
                    let posed = scene.posed(f);
                    r.draw(
                        &scene.frame(f, &posed),
                        &frame.texture.create_view(&Default::default()),
                        px.width,
                        px.height,
                    );
                    r.queue.present(frame);
                    win.request_redraw();
                }
                _ => {}
            }
        }
    }

    pub fn run(args: Args, data: Data) {
        let el = EventLoop::new().unwrap();
        el.run_app(&mut App {
            args,
            data,
            state: None,
        })
        .unwrap();
    }
}
