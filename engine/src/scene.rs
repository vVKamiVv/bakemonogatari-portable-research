// SPDX-License-Identifier: MPL-2.0
//! Scene interpreter: plays one scene of a `SCENE_<CHR>.amb` file frame by frame, as the game's executor
//! FUN_0004f674 does (docs/scene-opcodes.md). It runs the commands that place and animate the characters,
//! move the camera, switch stage presets and faces, and lip-sync side 0's voice. What needs a character's bones, the
//! bone cameras and the attached particles, is queued for main.rs, which has the models.
use crate::formats::*;
use crate::particle;
use glam::{Mat4, Vec3, Vec4Swizzles};
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct Cmd {
    pub start: i32,
    pub op: u32,
    pub a: [f32; 10],
}

/// A scene's last frame: its first END command's start.
fn length(cmds: &[Cmd]) -> i32 {
    cmds.iter().find(|c| c.op == 1).map_or(0, |c| c.start.clamp(0, LONGEST))
}

/// No scene is longer, 10 minutes: a damaged file's length would fill the disk with frames. The longest voice or music
/// file is 10,138 frames (counted in the files).
const LONGEST: i32 = 18_000;

/// A scene has at most this many random motions, bone cameras, particle effects, sprites or undrawn sounds at once,
/// port-only: a damaged file could start thousands, each with its cost every frame. The files' scenes have at most
/// 10 commands of any of these kinds (MYO scene 55's sounds).
pub const MANY: usize = 16;

/// A scene's updates until the game takes it as finished (FUN_0004e4d4; docs/scene-opcodes.md#how-scenes-run), with
/// the lengths of its voice, the listener's reply and its movie in frames (30 per second): `END`, or with a voice and
/// END.a0 >= 0 the last voice's end instead (FUN_0004e5a4 waits for both sides'), and in both cases not before the
/// movie's end. The updates after each end are logged ones (test 99).
pub fn finished(cmds: &[Cmd], voice: Option<f64>, reply: Option<f64>, movie: Option<f64>) -> i32 {
    let end = |op: u32, len: Option<f64>| {
        let c = cmds.iter().find(|c| c.op == op)?;
        Some(((c.start.max(0) as f64 + len?).ceil() as i32).saturating_add(2))
    };
    let wait = cmds.iter().find(|c| c.op == 1).map_or(-1, |c| c.a[0] as i32);
    let over = match end(0x0F, voice).max(end(0x44, reply)) {
        Some(v) if wait >= 0 => v.saturating_add((wait - 1).max(0)),
        _ => length(cmds) + 1,
    };
    over.max(end(0x3A, movie).unwrap_or(0)).min(LONGEST)
}

/// A scene: u32 count, then 0x30-byte commands {s32 start (-1 = setup), u32 opcode, f32 args[10]}.
pub fn commands(scene: &[u8]) -> Vec<Cmd> {
    (0..u32_at(scene, 0) as usize)
        .map(|i| 4 + 0x30 * i)
        .map(|o| Cmd {
            start: i32_at(scene, o),
            op: u32_at(scene, o + 4),
            a: std::array::from_fn(|k| f32_at(scene, o + 8 + 4 * k)),
        })
        .collect()
}

/// What a character can play: scene motion index -> motion number (`motion_no_<chr>.bin`) -> index in its
/// motion list (`<CHR>.bsk`) -> file ID (registry category 0x29 + battle index).
pub struct Cast {
    /// battle character index (column of the motion table)
    pub chr: usize,
    pub numbers: Vec<u32>,
    /// per motion number: motion list index and face keys
    pub bsk: Vec<Option<(u16, Vec<FaceKey>)>>,
    pub files: Vec<u32>,
    /// `random_motion_<chr>.bin` rows (RANDOM_MOTION, docs/scene-opcodes.md#random_motion)
    pub random: Vec<Vec<i32>>,
}

impl Cast {
    /// scene motion index -> (motion number, file)
    pub fn motion(&self, idx: i32) -> Option<(u32, u32)> {
        let n = *self.numbers.get(usize::try_from(idx).ok()?)?;
        Some((n, self.by_number(n)?))
    }
    pub fn by_number(&self, n: u32) -> Option<u32> {
        let i = self.bsk.get(n as usize)?.as_ref()?.0;
        self.files.get(i as usize).copied()
    }
    fn keys(&self, n: Option<u32>) -> &[FaceKey] {
        n.and_then(|n| self.bsk.get(n as usize)?.as_ref())
            .map_or(&[], |b| &b.1)
    }
}

/// A motion playing on a character.
#[derive(Clone)]
pub struct Play {
    pub file: u32,
    /// scene frame it started on
    pub t0: i32,
    pub start: f32,
    pub looped: bool,
    /// motion number (its `.bsk` record: face keys)
    pub number: Option<u32>,
    pub frames: u32,
    /// cross-fade frames (the MOTION_PLAY blend argument) and the motion it fades from
    pub blend: f32,
    pub from: Option<Box<Play>>,
    /// the scene frame it stopped on: a scene's start takes the motions off, and a character that the new scene
    /// gives none keeps its last pose (live, test 100)
    pub hold: Option<i32>,
}

impl Play {
    /// Motion frame shown at scene frame f. A motion advances once in the frame it starts: live, one started
    /// at frame 70 was on its frame 2 at frame 71. Loops wrap at `frames`; others hold at `frames - 1` (live:
    /// a 41-frame loop on frame 13 after 136 frames, a 51-frame motion held at 50).
    pub fn frame(&self, f: i32, frames: u32) -> f32 {
        let t = self.start + (self.hold.map_or(f, |h| h.min(f)) - self.t0 + 1) as f32;
        if self.looped {
            t % frames.max(1) as f32
        } else {
            t.min(frames.saturating_sub(1) as f32)
        }
    }

    /// Cross-fade steps done at scene frame f, while the fade runs. The blend counter (mc+0x250) counts the
    /// motion updates since the command (not the start frame) up to blend - 1; weight = steps / (blend - 1).
    pub fn fade_steps(&self, f: i32) -> Option<i32> {
        let k = self.hold.map_or(f, |h| h.min(f)) - self.t0 + 1;
        (self.from.is_some() && (k as f32) < self.blend - 1.0).then_some(k)
    }
}

pub struct Actor {
    pub world: Mat4,
    pub visible: bool,
    pub play: Option<Play>,
    /// face pattern (= node slot) per part, in the motions' face-key numbering: 0 left hand, 1 right hand,
    /// 2 upper face + eyes, 3 mouth (char+0x38.. node indices, FUN_00028110..FUN_0002833c)
    pub face: [i32; 4],
    /// whether the motion's face keys may change each part (char+0xCC..0xD8, on by default)
    pub drive: [bool; 4],
    /// the eye textures' offset (char+0x1E0/0x1E4, LOOK_AT)
    pub pupils: [f32; 2],
    /// CHAR_TINT: the one colour the character is drawn in, unlit, and the first frame it is over, if it has a duration
    pub tint: Option<([f32; 3], Option<i32>)>,
}

#[derive(Clone, Copy)]
pub enum Cam {
    /// a shot of a camera file, from frame `start`; `still` holds one frame (preset P files)
    Anim {
        file: u32,
        shot: usize,
        t0: i32,
        start: f32,
        still: Option<f32>,
        /// matrix the shot's eye and target are placed with (camera+0x890; a character's for random motions)
        anchor: Mat4,
        /// the target follows a face instead of the file's target (camera+0x980)
        lock: bool,
    },
    /// the orbit camera set by the eye/target/FOV commands
    Fixed(CameraState),
}

/// What a stage preset does with the camera (its word 0, FUN_0004fc64).
#[derive(Clone, Copy)]
pub enum PresetCam {
    /// -1
    Keep,
    /// -2 (FUN_0000addc): at the origin, looking along -Z, 45 degrees
    Reset,
    /// camera file, shot, still frame
    Shot(u32, usize, Option<f32>),
}

impl Default for Cam {
    /// The view before a scene's first camera command.
    fn default() -> Cam {
        let (eye, target) = (Vec3::new(0.0, 12.0, 40.0), Vec3::new(0.0, 10.0, 0.0));
        Cam::Fixed(CameraState { eye, target, roll: 0.0, fov: 0.6109 })
    }
}

#[derive(Clone, Copy)]
enum Change {
    Pos(usize, Vec3, Vec3),
    /// start matrix, total rotation (degrees)
    Turn(usize, Mat4, Vec3),
    Eye(Vec3, Vec3),
    Target(Vec3, Vec3),
    Fov(f32, f32),
    /// the view at the start, and the eye's yaw about the target from and to (degrees)
    Yaw(CameraState, f32, f32),
}

/// A change spread linearly over `dur` frames (the tasks linked into player+0xA8).
pub struct Task {
    change: Change,
    t0: i32,
    dur: f32,
}

/// A point on a character's bone (FUN_0004fa4c): an offset in the space of an attach slot (`Model::parts`), mirrored
/// for role 1 when asked.
#[derive(Clone)]
pub struct Bone {
    /// list side of the character
    pub side: usize,
    pub slot: usize,
    offset: Vec3,
    mirror: bool,
    /// the character's place and motion as the command ran, for the first read: a later command of the same frame
    /// may start another motion (MYO scene 103)
    pub then: (Mat4, Option<Play>),
}

impl Bone {
    pub fn point(&self, m: Mat4) -> Vec3 {
        let p = m.transform_point3(self.offset);
        if self.mirror { mirror(p, m) } else { p }
    }
}

/// A CAMERA_EYE_BONE or CAMERA_TARGET_BONE (FUN_00051ea0, FUN_00052208).
pub struct BoneCam {
    pub bone: Bone,
    eye: bool,
    blend: f32,
    follow: f32,
    pub t0: i32,
    /// where the eye or target was at the start, the bone's point, and the point last written
    ends: Option<(Vec3, Vec3, Vec3)>,
}

impl BoneCam {
    /// Scene frame f, with the bone's point `at`: moves the eye or target, false once done. The task (FUN_0005dca4,
    /// FUN_0005da1c) reads the bone again for `follow` frames and closes in over `blend` frames; the point stops at
    /// (blend - 1) / blend of the way, and is written again until max(blend, follow)
    pub fn step(&mut self, f: i32, at: Vec3, cam: &mut CameraState) -> bool {
        let p = if self.eye { &mut cam.eye } else { &mut cam.target };
        let k = (f - self.t0 + 1) as f32;
        let (from, to, now) = self.ends.get_or_insert((*p, at, *p));
        if k < self.follow {
            *to = at;
        }
        if self.blend <= 0.0 {
            *now = *to;
        } else if k < self.blend {
            *now = from.lerp(*to, k / self.blend);
        }
        *p = *now;
        k < self.blend.max(self.follow)
    }
}

/// A particle effect a command started (scene tasks FUN_0005e5e4, FUN_0005e8b4).
pub struct Particles {
    /// a row of ID08178
    pub res: usize,
    /// placed on a bone at its start, or every frame with `follow`; else at `origin`
    pub bone: Option<Bone>,
    pub follow: bool,
    pub origin: Vec3,
    /// the first frame it is gone, if it has a duration (FUN_0005e7ac)
    pub until: Option<i32>,
    /// its scale grows with side 0's mashes (FUN_0005ee3c)
    pub mash: bool,
    /// made at its first update
    pub fx: Option<particle::Effect>,
}

/// The formation slots (FUN_0005c33c): x = -5 turned 45 degrees, x = +5 turned -45 degrees.
pub fn formation(slot: usize) -> Mat4 {
    let (x, yaw) = if slot == 0 {
        (-5.0, 45.0)
    } else {
        (5.0, -45.0)
    };
    Mat4::from_translation(Vec3::new(x, 0.0, 0.0)) * rotation(Vec3::new(0.0, yaw, 0.0))
}

/// Euler degrees -> rotation: Rz · Ry · Rx (`FUN_000e4c48`: X turns first).
fn rotation(deg: Vec3) -> Mat4 {
    let r = deg * (std::f32::consts::PI / 180.0);
    Mat4::from_rotation_z(r.z) * Mat4::from_rotation_y(r.y) * Mat4::from_rotation_x(r.x)
}

/// The degrees `Player::stage_turn` has turned the stage's world parts by at scene frame f: the task turns before its
/// first draw (FUN_00061320) and puts them back when it ends (FUN_000612b4).
pub fn stage_yaw(turn: Option<(f32, i32, i32)>, f: i32) -> f32 {
    match turn {
        Some((by, t0, frames)) if f < t0.saturating_add(frames) => by * (f - t0 + 1) as f32,
        _ => 0.0,
    }
}

/// Target selector (FUN_0004f778): 0 own side, 1 other side, 2 other if role != 0, 3 other if role != 1.
fn select(sel: i32, side: usize, role: usize) -> usize {
    match sel {
        0 => side,
        1 => side ^ 1,
        2 if role != 0 => side ^ 1,
        2 => side,
        3 if role != 1 => side ^ 1,
        3 => side,
        _ => 0,
    }
}

/// FUN_0002f650: negate x in the frame's local space, the frame flattened onto the ground plane.
fn mirror(p: Vec3, m: Mat4) -> Vec3 {
    let f = if m.x_axis.x != 0.0 && m.z_axis.z != 0.0 {
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalize().extend(0.0);
        Mat4::from_cols(
            flat(m.x_axis.xyz()),
            glam::Vec4::Y,
            flat(m.z_axis.xyz()),
            m.w_axis,
        )
    } else {
        m
    };
    let mut l = f.inverse().transform_point3(p);
    l.x = -l.x;
    f.transform_point3(l)
}

/// A running RANDOM_MOTION (the 0x70-byte task, FUN_0005fd3c / FUN_0005fc68): one row of the side's
/// `random_motion_<chr>.bin`, its motions and camera shots played one after another.
pub struct Random {
    pub side: usize,
    row: Vec<i32>,
    /// next motion / camera shot of the row (0-4), -1 = done
    motion: i32,
    shot: i32,
    /// scene frame it started
    pub t0: i32,
    /// row +0x40 == 0: the camera target follows the face, eased by 1/16 a frame (FUN_0005ff10)
    pub lock: bool,
    /// the target that follows it (task +0x50)
    pub at: Vec3,
}

/// A sound a command starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// an ADX file: the talk line's voice (VOICE_START)
    File(u32),
    /// SE_PLAY (FUN_00050fc4 -> FUN_0004e670): tone `id` of the common bank (`es_s_btl`, a1 = 0) or of the
    /// command side's character bank (`es_s_<chr>`)
    Se { chr: Option<usize>, id: i32 },
    /// tone `id` of the menus' bank, `es_s_sys` (`FUN_00006c4c(DAT_00174fb8, 0, id)`)
    Sys(i32),
}

/// The talk script's lip-sync line for side 0's `VOICE_START` (player+0x58 clipper id, +0x5C mouth row).
pub struct Lip {
    pub levels: Vec<(i16, i8)>,
    pub row: i32,
    pub table: MouthTable,
}

#[derive(Default)]
pub struct Player {
    pub cmds: Vec<Cmd>,
    /// side 1's commands: the listener's scene, if the line has one (`FUN_00066270`); it runs on the same frame
    /// counter, and the length and the voice's wait come from side 0's list only (`FUN_0004df48`)
    pub listener: Vec<Cmd>,
    /// the side whose command list this is
    pub side: usize,
    pub roles: [usize; 2],
    pub casts: [Option<Cast>; 2],
    pub actors: Vec<Actor>,
    pub cam: Cam,
    /// the view a random motion last aimed at a face during this shot (`aim`)
    pub follow: Option<CameraState>,
    /// orbit camera FOV in degrees (camera+0x80, FUN_0000b5d0), used when the eye or target is set
    pub orbit_fov: f32,
    pub preset: usize,
    /// per stage preset
    pub preset_cams: Vec<PresetCam>,
    /// CAMERA_ANIM id -> (camera file, shot) (ID08072, slot -> `<CHR>_EX.amc`)
    pub cam_anims: Vec<Option<(u32, usize)>>,
    /// MOTION_PLAY_TABLE rows (ID08076), one column per battle character
    pub motion_table: Vec<Vec<i32>>,
    /// CAMERA_ANIM_CHAR rows (ID08073): a CAMERA_ANIM id per battle character
    pub cam_table: Vec<Vec<i32>>,
    /// FACE_SET_TABLE rows for parts 1 and 2 (ID08075, ID08078), one column per battle character
    pub face_tables: [Vec<Vec<i32>>; 2],
    pub cams: HashMap<u32, CameraFile>,
    pub tasks: Vec<Task>,
    pub lip: Option<Lip>,
    /// scene frame the voice (and its lip-sync) started
    pub voice_t0: Option<i32>,
    /// the talk line's voice file (player+0x54), and the sounds started since they were last taken
    pub voice: Option<u32>,
    pub sounds: Vec<Sound>,
    /// the talk line's movie file (player+0x60, registry category 28), and the scene frame MOVIE_START started it
    pub movie: Option<u32>,
    pub movie_t0: Option<i32>,
    /// per side: the random number a RANDOM_MOTION row is picked with (player+0x38 / +0x3C)
    pub rand: [u32; 2],
    /// a random stage preset has been picked this battle: only the first one is always preset 0
    pub picked: bool,
    /// RANDOM_MOTION's default category (FUN_0005c564): table ID08180 for side 0, ID08188 for side 1, at the row
    /// the talk line gives (`random_rows`, player+0x64 / +0x68; -1 = none) and the side's battle character column
    pub random_cats: [Vec<Vec<i32>>; 2],
    pub random_rows: [i32; 2],
    /// the random motions running, oldest first: a new one does not end the ones before it (FUN_000533a4)
    pub randoms: Vec<Random>,
    /// the stage's parts shown (FUN_0002c4b0): hidden by MOVIE_START, set by STAGE_PARTS_VISIBLE
    pub stage_visible: bool,
    /// updates run, and how many had when the stage's layout was last applied (FUN_0002c888).
    /// shortcut: the game's counter (scene manager +0x6C) starts at the match and also counts while no scene plays
    pub updates: u32,
    pub layout_at: u32,
    /// updates since then with the parts shown: a hidden part's motion stands still (FUN_0002c438)
    pub layout_t: u32,
    /// STAGE_ROT_Y: degrees a frame, first frame, frames
    pub stage_turn: Option<(f32, i32, i32)>,
    /// sprites on screen, in the order they were started
    pub sprites: Vec<Sprite>,
    /// SPRITE_SHOW_CHAR's and SPRITE_SHOW_STAGE's resources: ID08077 (row x battle character) and ID08080
    /// (row x stage)
    pub sprite_tables: [Vec<Vec<i32>>; 2],
    pub stage: usize,
    /// particle effects playing, and the bone cameras at work
    pub particles: Vec<Particles>,
    pub bone_cams: Vec<BoneCam>,
    /// VOICE_START_TABLE's voice files (ID08079), one column per battle character
    pub replies: Vec<Vec<Option<u32>>>,
    /// side 0's extra presses in a wide window this scene (scene object +0x7E8, FUN_000561e0; 0 at each scene's
    /// start, FUN_0004f328), set by the window from its prompt
    pub mashes: u32,
}

/// A sprite task (class A FUN_00052e94, class B FUN_000530d4). `res` is a row of ID08246, which names the
/// `.ama` and `.amt` (registry categories 9 and 10).
pub struct Sprite {
    pub res: usize,
    pub anim: usize,
    pub start: f32,
    pub t0: i32,
    /// class B plays the animation from `start`; class A and the background hold frame `start`
    pub play: bool,
    /// draw priority (FUN_00060d70): under the stage (4) and characters (5) below 4, over them from 10
    pub layer: i32,
    /// the first frame it is gone, if it has a duration
    pub until: Option<i32>,
    /// class B with its a6 flag: a meter of side 0's mashes (`Player::mashes`) in place of its animation
    pub meter: bool,
}

impl Sprite {
    /// The animation's time at scene frame f.
    pub fn time(&self, f: i32) -> f32 {
        // class B steps in its draw before its first draw (`FUN_0002bce0`): frame 1 on its start frame
        if self.play {
            self.start + (f - self.t0 + 1) as f32
        } else {
            self.start
        }
    }
}

impl Player {
    /// The scene's last frame.
    pub fn length(&self) -> i32 {
        length(&self.cmds)
    }

    /// The camera at scene frame f.
    pub fn camera(&self, f: i32) -> CameraState {
        match self.cam {
            Cam::Fixed(c) => c,
            Cam::Anim { .. } => self.follow.unwrap_or_else(|| self.sample(f).stored()),
        }
    }

    /// Points the camera of scene frame f at `target` (a random motion's write, FUN_0000b678). A shot writes the view
    /// after the scene's tasks: an unlocked one its own target, a locked one its eye with this target. Past the
    /// shot's last frame the eye stays where the last write left it.
    pub fn aim(&mut self, f: i32, target: Vec3) {
        let c = match self.cam {
            Cam::Anim { lock: false, .. } if self.in_shot(f) => return,
            Cam::Anim { .. } if self.in_shot(f) => self.sample(f),
            _ => self.camera(f),
        };
        let c = CameraState { target, ..c }.stored();
        match &mut self.cam {
            Cam::Fixed(cam) => *cam = c,
            Cam::Anim { .. } => self.follow = Some(c),
        }
    }

    /// Whether a shot still sets the camera at scene frame f; past its last frame the view holds (FUN_0000be58).
    /// shortcut: a preset's still counts as one; the game writes it once (FUN_0000c0d8), so a random motion could
    /// move it. No scene sets one while a random motion runs
    fn in_shot(&self, f: i32) -> bool {
        matches!(self.cam, Cam::Anim { file, shot, t0, start, still, .. }
            if still.is_some() || start + ((f - t0) as f32) < self.cams[&file].frames(shot) as f32)
    }

    /// The same as the shot's file has it.
    fn sample(&self, f: i32) -> CameraState {
        match self.cam {
            Cam::Fixed(c) => c,
            Cam::Anim {
                file,
                shot,
                t0,
                start,
                still,
                anchor,
                ..
            } => {
                let c = self.cams[&file].sample(shot, still.unwrap_or(start + (f - t0) as f32));
                CameraState {
                    eye: anchor.transform_point3(c.eye),
                    target: anchor.transform_point3(c.target),
                    ..c
                }
            }
        }
    }

    /// The stage's layout is applied: its parts show, their motions and texture offsets start again (FUN_0002c888).
    fn apply_layout(&mut self) {
        self.stage_visible = true;
        (self.layout_at, self.layout_t) = (self.updates, 0);
    }

    /// The characters swap list sides (the next scene's speaker is the other one).
    pub fn swap(&mut self) {
        self.actors.swap(0, 1);
        self.casts.swap(0, 1);
    }

    /// Starts the next scene's commands where this one ended. The motions are taken off (`FUN_0004ef5c` →
    /// `FUN_000266ec`): each character holds its last pose until it gets a new motion. The camera shot stops where it
    /// is, and the roll goes to 0 (`FUN_0000b1ac`, `FUN_0000b734`; logged live, test 99: KYM's line 4 after a missed
    /// press). The old scene's tasks end
    /// (`FUN_0004ef5c` → `FUN_000587b4` on player+0xA8): moves, turns, camera moves, the lip-sync, the random motions,
    /// the sprites and the particles. A scene object that becomes active (FUN_0004edf0) shows both characters, resets
    /// their faces and puts each back in its own formation slot (FUN_0005c33c), and applies preset 0's layout, clear
    /// colour and fog, which shows the stage again (KYM 63 and 103, live).
    /// shortcut: FUN_00027dd4 also resets one costume part of TUK, MEM and TUB; costumes carry over
    pub fn next_scene(&mut self, cmds: Vec<Cmd>, listener: Vec<Cmd>, roles: [usize; 2], by: i32) {
        (self.cmds, self.listener, self.roles, self.preset) = (cmds, listener, roles, 0);
        for (a, slot) in self.actors.iter_mut().zip(roles) {
            (a.visible, a.face, a.drive) = (true, [0; 4], [true; 4]);
            a.world = formation(slot);
            (a.pupils, a.tint) = ([0.0; 2], None);
            let mut p = a.play.as_mut();
            while let Some(play) = p {
                play.t0 -= by;
                play.hold = play.hold.map(|h| h - by);
                p = play.from.as_deref_mut();
            }
            if let Some(play) = &mut a.play {
                play.hold.get_or_insert(-1);
            }
        }
        self.orbit(by);
        if let Cam::Fixed(c) = &mut self.cam {
            c.roll = 0.0;
        }
        self.tasks.clear();
        // a scene object's deactivation stops its movie (FUN_0004eb04 when +0x970 is set)
        (self.voice_t0, self.movie_t0) = (None, None);
        self.randoms.clear();
        self.sprites.clear();
        self.particles.clear();
        self.bone_cams.clear();
        self.stage_turn = None;
        self.apply_layout();
        self.mashes = 0;
    }

    pub fn start_camera(
        &mut self,
        file: u32,
        (shot, f, start, still): (usize, i32, f32, Option<f32>),
        load: &dyn Fn(u32) -> Vec<u8>,
    ) {
        self.cams
            .entry(file)
            .or_insert_with(|| CameraFile::parse(&load(file)));
        self.cam = Cam::Anim {
            file,
            shot,
            t0: f.max(0), // the setup pass runs in frame 0's update: its shots start with it (KYM 54, live)
            start,
            still,
            anchor: Mat4::IDENTITY,
            lock: false,
        };
        self.follow = None;
    }

    /// FUN_0004fc64: a stage preset's layout and camera. shortcut: the number is taken modulo the preset count
    /// (RANDOM_MOTION passes 71, past HAV's 11 presets)
    fn set_preset(&mut self, p: i32, f: i32, load: &dyn Fn(u32) -> Vec<u8>) {
        self.preset = p.rem_euclid(self.preset_cams.len() as i32) as usize;
        self.apply_layout();
        self.preset_camera(f, load);
    }

    /// The current preset's camera.
    pub fn preset_camera(&mut self, f: i32, load: &dyn Fn(u32) -> Vec<u8>) {
        match self.preset_cams[self.preset] {
            PresetCam::Keep => {}
            PresetCam::Reset => {
                self.orbit_fov = 45.0;
                let fov = self.orbit_fov.to_radians();
                self.cam = Cam::Fixed(CameraState { eye: Vec3::ZERO, target: Vec3::NEG_Z, roll: 0.0, fov });
                self.follow = None;
            }
            PresetCam::Shot(file, shot, still) => self.start_camera(file, (shot, f, 0.0, still), load),
        }
    }

    /// Random motion n's next motion (FUN_000600f4) or camera shot (FUN_0006024c): row words 6-10 /
    /// 1-5. A motion plays once, the last one (next word < 0) loops. Shots are `CHR_RND.amc` shots placed with
    /// the character's matrix at their start.
    fn random_next(&mut self, n: usize, motion: bool, f: i32, load: &dyn Fn(u32) -> Vec<u8>) {
        let r = &mut self.randoms[n];
        let (i, base) = if motion {
            (&mut r.motion, 6)
        } else {
            (&mut r.shot, 1)
        };
        // FUN_0005fc68 runs it while 0 <= i < 5; rows are 18 words (int_table)
        let Some(k) = usize::try_from(*i).ok().filter(|&k| k < 5) else {
            return;
        };
        let v = r.row[base + k];
        if v < 0 {
            return;
        }
        let last = k + 1 < 5 && r.row[base + k + 1] < 0;
        *i = if last { -1 } else { *i + 1 };
        let (s, lock) = (r.side, r.lock);
        if motion {
            self.play(s, v, f, (last, 0.0, 0.0), load);
        } else if let Some(&Some((file, shot))) = self.cam_anims.get(v as usize) {
            // shortcut: the last shot's flag (camera+0x104) is not decoded; the shot holds its last frame
            self.start_camera(file, (shot, f, 0.0, None), load);
            if let Cam::Anim {
                anchor, lock: l, ..
            } = &mut self.cam
            {
                (*anchor, *l) = (self.actors[s].world, lock);
            }
        }
    }

    /// Runs scene frame f (-1 = the setup pass): its commands, then the running interpolations. A scene that waits
    /// for its voice goes on past its END: the game's frame counter stops there (player+0x14), so no later command
    /// runs (only HTG scene 63 has some), but the tasks, motions and sprites count for themselves.
    pub fn step(&mut self, f: i32, load: &dyn Fn(u32) -> Vec<u8>) {
        let end = self.length();
        // the game stops reading a list at the first command that starts later (FUN_0004f674); 11 scenes list others
        // after it, which never run
        let due: Vec<(usize, Cmd)> = (self.cmds.iter().take_while(|c| c.start <= f).map(|c| (self.side, c)))
            .chain(self.listener.iter().take_while(|c| c.start <= f).map(|c| (1, c)))
            .filter(|(_, c)| c.start == f && f <= end)
            .map(|(s, c)| (s, *c))
            .collect();
        for (side, c) in due {
            self.run(c, side, f, load);
        }
        self.sprites.retain(|s| s.until.is_none_or(|u| f < u));
        self.particles.retain(|p| p.until.is_none_or(|u| f < u));
        for a in &mut self.actors {
            a.tint = a.tint.filter(|t| t.1.is_none_or(|u| f < u));
        }
        // the random-motion tasks (FUN_0005fc68): the next motion once the character's has ended
        // (FUN_000269a0), the next shot once the camera's is done (camera+0x118, which a new shot clears)
        for n in 0..self.randoms.len() {
            let shot_done = matches!(self.cam, Cam::Anim { .. }) && !self.in_shot(f);
            let ended = self.actors[self.randoms[n].side].play.as_ref().is_some_and(|p| {
                !p.looped && p.frame(f - 1, p.frames) >= p.frames.saturating_sub(1) as f32
            });
            if ended {
                self.random_next(n, true, f, load);
            }
            if shot_done {
                self.random_next(n, false, f, load);
            }
        }
        // the lip-sync task (FUN_0005f86c, a scene task at priority 4, before the characters' update at 5): its
        // counter is 1 in the frame the voice starts and indexes the line. It writes the mouth whatever the
        // face-key flags say (FUN_000283c4); a motion's mouth key on that frame, where its flag allows, comes after
        if let (Some(t0), Some(lip)) = (self.voice_t0, &self.lip) {
            let k = (f - t0 + 1) as usize;
            // shortcut: the task ends with the voice; taken as the line's length (its entries cover the voice).
            // Ending resets the mouth to level 0, vowel 0 (FUN_0005f7e8)
            let entry = match lip.levels.get(k) {
                Some(&e) => Some(e),
                None => (k == lip.levels.len()).then_some((0, 0)),
            };
            if let Some(m) =
                entry.and_then(|(level, vowel)| lip.table.pattern(lip.row, level, vowel))
            {
                self.actors[0].face[3] = m;
            }
        }
        // the character update (FUN_0002abec, then FUN_000262d8): face keys of the motion's current frame,
        // then the motion advances
        if f >= 0 {
            for s in 0..self.actors.len() {
                if let Some(p) = self.actors[s].play.as_ref().filter(|p| p.hold.is_none()) {
                    let now = p.frame(f - 1, p.frames);
                    self.face_keys(s, p.number, |k| k as f32 == now);
                }
            }
        }
        let mut tasks = std::mem::take(&mut self.tasks);
        tasks.retain(|t| {
            // the counter counts before the lerp (`FUN_0005ca0c`): 1/dur on the start frame
            let k = ((f - t.t0 + 1) as f32 / t.dur).clamp(0.0, 1.0);
            self.apply(t.change, k);
            k < 1.0
        });
        self.tasks.append(&mut tasks);
        // the stage updates after the scene (FUN_0002c438); the setup pass runs in frame 0's update (FUN_0004edf0)
        if f >= 0 {
            self.updates += 1;
            self.layout_t += self.stage_visible as u32;
        }
    }

    fn apply(&mut self, c: Change, k: f32) {
        match c {
            Change::Pos(s, a, b) => self.actors[s].world.w_axis = a.lerp(b, k).extend(1.0),
            Change::Turn(s, m, by) => self.actors[s].world = m * rotation(by * k),
            Change::Eye(a, b) | Change::Target(a, b) => {
                if let Cam::Fixed(cam) = &mut self.cam {
                    let v = a.lerp(b, k);
                    if matches!(c, Change::Eye(..)) {
                        cam.eye = v
                    } else {
                        cam.target = v
                    }
                    *cam = cam.stored();
                }
            }
            Change::Fov(a, b) => {
                if let Cam::Fixed(cam) = &mut self.cam {
                    cam.fov = (a + (b - a) * k).to_radians();
                }
            }
            Change::Yaw(c, a, b) => {
                if let Cam::Fixed(cam) = &mut self.cam {
                    let (d, yaw) = (c.eye - c.target, (a + (b - a) * k).to_radians());
                    let flat = d.x.hypot(d.z);
                    cam.eye = cam.target + Vec3::new(yaw.sin() * flat, d.y, yaw.cos() * flat);
                    *cam = cam.stored();
                }
            }
        }
    }

    fn task(&mut self, change: Change, f: i32, dur: f32) {
        if dur > 0.0 {
            self.tasks.push(Task { change, t0: f.max(0), dur });
        } else {
            self.apply(change, 1.0);
        }
    }

    /// Applies the face keys of motion `number` whose frame matches, to parts the motion may drive.
    fn face_keys(&mut self, s: usize, number: Option<u32>, hit: impl Fn(u16) -> bool) {
        let Some(cast) = &self.casts[s] else { return };
        let actor = &mut self.actors[s];
        for &(k, part, pattern) in cast.keys(number) {
            if hit(k) && actor.drive[part] {
                actor.face[part] = pattern;
            }
        }
    }

    /// Starts scene motion `idx` on side s; `how` = (loop, start frame, blend frames).
    fn play(
        &mut self,
        s: usize,
        idx: i32,
        f: i32,
        how: (bool, f32, f32),
        load: &dyn Fn(u32) -> Vec<u8>,
    ) {
        let (looped, start, blend) = how;
        // port-only: every drawn frame works through a fade from its start; the files' longest is 45 frames
        let blend = blend.min(60.0);
        let Some((number, file)) = self.casts[s].as_ref().and_then(|c| c.motion(idx)) else {
            return;
        };
        let t0 = f.max(0);
        let from = self.actors[s]
            .play
            .take()
            .filter(|_| blend > 1.0)
            .map(|mut p| {
                if p.fade_steps(t0 - 1).is_none() {
                    p.from = None; // its own fade is over: it no longer depends on what came before
                }
                // a damaged scene could start fades without end
                if std::iter::successors(p.from.as_ref(), |q| q.from.as_ref()).count() > 16 {
                    p.from = None;
                }
                Box::new(p)
            });
        self.actors[s].play = Some(Play {
            file,
            t0,
            start,
            looped,
            number: Some(number),
            frames: u32_at(&load(file), 0x20),
            blend,
            from,
            hold: None,
        });
        // FUN_000285b0: a start frame > 0 runs the face keys of the frames skipped
        for i in 0..start.max(0.0) as u16 {
            self.face_keys(s, Some(number), |k| k == i);
        }
    }

    /// FUN_0004f7e8: a point from an offset in world (frame 0), own (1) or other character's (2) space,
    /// mirrored for role 1 when asked. a = offset xyz, frame, mirror.
    fn point(&self, side: usize, a: &[f32]) -> Vec3 {
        let m = match a[3] as i32 {
            1 => self.actors[side].world,
            2 => self.actors[side ^ 1].world,
            _ => Mat4::IDENTITY,
        };
        let p = m.transform_point3(Vec3::new(a[0], a[1], a[2]));
        if self.roles[side] == 1 && a[4] != 0.0 {
            mirror(p, m)
        } else {
            p
        }
    }

    /// A bone command's point: a = offset xyz, other side, attach slot, mirror for role 1.
    fn bone(&self, side: usize, a: &[f32]) -> Bone {
        let side_of = side ^ (a[3] != 0.0) as usize;
        let of = &self.actors[side_of];
        Bone {
            side: side_of,
            slot: a[4] as usize,
            offset: Vec3::new(a[0], a[1], a[2]),
            mirror: self.roles[side] == 1 && a[5] as i32 != 0,
            then: (of.world, of.play.clone()),
        }
    }

    /// Cancels a camera animation (FUN_0004fdb8): the orbit camera continues from the last shown frame, with the
    /// shot's roll and FOV.
    fn orbit(&mut self, f: i32) -> CameraState {
        let c = self.camera(f - 1);
        if let Cam::Anim { .. } = self.cam {
            // the shot wrote its roll and FOV into the orbit (camera +0x7C/+0x80, FUN_0000b744) every frame, so
            // both carry over
            self.orbit_fov = c.fov.to_degrees();
            self.cam = Cam::Fixed(c);
        }
        c
    }

    fn run(&mut self, c: Cmd, side: usize, f: i32, load: &dyn Fn(u32) -> Vec<u8>) {
        let running = match c.op {
            0x0D | 0x0F | 0x44 => self.sounds.len(),
            0x22 | 0x25 => self.bone_cams.len(),
            0x2C | 0x2D => self.particles.len(),
            0x36 | 0x37 | 0x3E..=0x41 => self.sprites.len(),
            0x39 => self.randoms.len(),
            _ => 0,
        };
        if running >= MANY {
            return;
        }
        let a = c.a;
        let role = self.roles[side];
        // role-1 alternative argument, used when >= 0
        let alt = |main: f32, alt: f32| if role == 1 && alt >= 0.0 { alt } else { main };
        match c.op {
            // MOTION_PLAY: a0 motion, a1 mode (0 = once), a2 blend
            0x04 => self.play(side, a[0] as i32, f, (a[1] != 0.0, 0.0, a[2]), load),
            // MOTION_PLAY_EX: a0 motion, a1 alt, a2 blend, a3 mode, a4 start frame
            0x1D => self.play(
                side,
                alt(a[0], a[1]) as i32,
                f,
                (a[3] != 0.0, a[4], a[2]),
                load,
            ),
            // MOTION_PLAY_TABLE: a0 side (absolute), a1 row, a2 alt, a3 blend, a4 mode, a5 start
            0x3C => {
                let s = (a[0] != 0.0) as usize;
                let row = if self.roles[s] == 1 && a[2] >= 0.0 {
                    a[2]
                } else {
                    a[1]
                } as usize;
                let idx = self.casts[s]
                    .as_ref()
                    .and_then(|cast| self.motion_table.get(row)?.get(cast.chr).copied())
                    .unwrap_or(-1);
                self.play(s, idx, f, (a[4] != 0.0, a[5], a[3]), load);
            }
            // VOICE_START (side 0 only): a1 = -1 plays the voice without lip-sync. The voice and its lip-sync line
            // come from the talk script, not the scene (FUN_0005109c)
            0x0F if side == 0 => {
                self.sounds.extend(self.voice.map(Sound::File));
                if a[1] != -1.0 {
                    self.voice_t0 = Some(f.max(0));
                }
            }
            // VOICE_START_TABLE (side 0 only, FUN_0005109c): a0 table row, the column is side 1's character. Its lip-sync
            // (a1, a2) is off in every use (a4 = -1)
            0x44 if side == 0 => {
                let reply = self.casts[1].as_ref().and_then(|cast| *self.replies.get(a[0] as usize)?.get(cast.chr)?);
                self.sounds.extend(reply.map(Sound::File));
            }
            // LOOK_AT (FUN_00054054, FUN_00028a64): a0 mode (0 ahead, 2 to a direction), a1 numpad direction, a2 weight,
            // a3 other side. The game makes a point 10 units off and clamps it to 0.07 and 0.06, so each axis is full or 0.
            // shortcut: modes 1 (the other's bone) and 3 (the camera) are in no scene file and do nothing
            0x30 => {
                let (x, y) = match (a[0] as i32, a[1] as i32) {
                    (2, d @ 1..=9) => ((d - 1) % 3 - 1, (d - 1) / 3 - 1),
                    (0 | 2, _) => (0, 0),
                    _ => return,
                };
                self.actors[side ^ (a[3] != 0.0) as usize].pupils = [x as f32 * -0.07 * a[2], y as f32 * 0.06 * a[2]];
            }
            // CHAR_TINT (FUN_000529c0): a0 other side, a1-a3 RGB, a4 frames (<= 0: to the scene's end, 0x5FA64)
            0x31 => {
                let rgb = [a[1], a[2], a[3]].map(|v| (v as i32 & 0xFF) as f32 / 255.0);
                let until = (a[4] >= 1.0).then(|| f.max(0).saturating_add(a[4] as i32));
                self.actors[side ^ (a[0] != 0.0) as usize].tint = Some((rgb, until));
            }
            // MOVIE_START (side 0, when the talk line has a movie; FUN_00053600): hides both characters and the
            // stage, and plays the movie over the whole screen
            0x3A if side == 0 && self.movie.is_some() => {
                for actor in &mut self.actors {
                    actor.visible = false;
                }
                self.stage_visible = false;
                self.movie_t0 = Some(f.max(0));
            }
            // STAGE_PARTS_VISIBLE (FUN_00051524): a0 shows or hides the layout's parts
            0x1B => self.stage_visible = a[0] != 0.0,
            // STAGE_ROT_Y (FUN_0005367c): the world parts turn a0 degrees a frame for a1 frames. shortcut: a1 <= 0
            // (turned at once, for good; in no scene file) does nothing
            0x3B if side == 0 => self.stage_turn = Some((a[0], f.max(0), a[1] as i32)),
            // MOVIE_STOP (FUN_00053ba4)
            0x43 if side == 0 && self.movie.is_some() => self.movie_t0 = None,
            // SE_PLAY: a0 tone, a1 = 0 the common bank, else the side's character's
            0x0D => {
                let chr = match a[1] as i32 {
                    0 => Some(None),
                    _ => self.casts[side].as_ref().map(|c| Some(c.chr)),
                };
                self.sounds.extend(chr.map(|chr| Sound::Se {
                    chr,
                    id: a[0] as i32,
                }));
            }
            // SPRITE_SHOW (0x36 class A, 0x37 class B): a0 background animation + 1 (resource 8, CMN/bg; 0 = none),
            // a1 resource, a2 animation, a3 start frame, a4 frames (-1 = no end), a5 layer. The character variant
            // (0x3E/0x3F) has a0 = side and the rest one later, with a row of ID08077 for a1; the stage variant
            // (0x40/0x41) has a row of ID08080. Class B's a6 makes the sprite a meter (`Sprite::meter`)
            0x36 | 0x37 | 0x3E | 0x3F | 0x40 | 0x41 if side == 0 => {
                let b = &a[matches!(c.op, 0x3E | 0x3F) as usize..];
                let res = match c.op {
                    0x3E | 0x3F => self.casts.get(a[0] as usize).and_then(|cast| {
                        let chr = cast.as_ref()?.chr;
                        self.sprite_tables[0].get(b[1] as usize)?.get(chr).copied()
                    }),
                    0x40 | 0x41 => self.sprite_tables[1]
                        .get(b[1] as usize)
                        .and_then(|row| row.get(self.stage).copied()),
                    _ => Some(b[1] as i32),
                };
                let t0 = f.max(0);
                let play = c.op & 1 == 1;
                // class B sets its timer only for a4 > 0 (FUN_00060de0), class A for a4 >= 0 (FUN_0006084c); class
                // B ends a frame later (its update flags the end on the tick after its count is full, 0x60B4C)
                let until = (if play { b[4] > 0.0 } else { b[4] >= 0.0 })
                    .then(|| t0.saturating_add(b[4] as i32).saturating_add(play as i32));
                let layer = match b[5] as i32 {
                    -2 => 2,
                    -1 => 3,
                    1 => 11,
                    2 => 12,
                    3 => 14,
                    _ => 10,
                };
                // the background never plays; class B restarts its sprite at frame 0 (FUN_0002b568)
                let start = if play { 0.0 } else { b[3].trunc() };
                let shown = [
                    (b[0] >= 1.0).then_some((8, b[0] - 1.0, 0.0, false)),
                    res.filter(|&r| r >= 0).map(|r| (r, b[2], start, play)),
                ];
                let meter = play && b.get(6).is_some_and(|&m| m != 0.0);
                for (k, s) in shown.into_iter().enumerate() {
                    let Some((res, anim, start, play)) = s else {
                        continue;
                    };
                    self.sprites.push(Sprite {
                        res: res as usize,
                        anim: anim as usize,
                        start,
                        t0,
                        play,
                        layer,
                        until,
                        meter: meter && k == 1,
                    });
                }
            }
            // FACE_SET: a0 part (1 upper face + eyes, 2 mouth, 3 left hand, 4 right hand), a1 pattern, a2 let the
            // motion's face keys change it again. FUN_0005133c writes parts 1 and 2's flag to the same field
            // (char+0xD4, the upper face's)
            0x16 => {
                let p = a[0] as i32;
                if (1..=4).contains(&p) {
                    let actor = &mut self.actors[side];
                    actor.face[[2, 3, 0, 1][p as usize - 1]] = a[1] as i32;
                    actor.drive[[2, 2, 0, 1][p as usize - 1]] = a[2] != 0.0;
                }
            }
            // FACE_SET_TABLE (FUN_00053988): a0 side (absolute), a1 part (1 or 2), a2 table row, a3 as FACE_SET's a2
            0x3D => {
                let (s, p) = ((a[0] != 0.0) as usize, a[1] as i32);
                if let (Some(cast), 1..=2) = (&self.casts[s], p) {
                    let row = self.face_tables[p as usize - 1].get(a[2] as usize);
                    if let Some(&pattern) = row.and_then(|r| r.get(cast.chr)) {
                        self.actors[s].face[p as usize + 1] = pattern;
                        self.actors[s].drive[2] = a[3] != 0.0;
                    }
                }
            }
            // CHAR_VISIBLE: a0 side (absolute, >= 2 both), a1 visible
            0x1A => {
                for (s, actor) in self.actors.iter_mut().enumerate() {
                    if a[0] as i32 > 1 || a[0] as i32 == s as i32 {
                        actor.visible = a[1] != 0.0;
                    }
                }
            }
            // SET_FORMATION (side 0 only): 1 = side 0 in slot 0, 2 = swapped
            0x32 if side == 0 => {
                if let Some(x) = [1.0, 2.0].iter().position(|&v| v == a[0]) {
                    for (s, actor) in self.actors.iter_mut().enumerate() {
                        actor.world = formation(s ^ x);
                    }
                }
            }
            // CHAR_SET_POS_EX: a0 selector, a1-a3 offset, a4 frame, a5 mirror, a6 dur
            0x1E => {
                let t = select(a[0] as i32, side, role);
                let to = self.point(side, &a[1..6]);
                let from = self.actors[t].world.w_axis.xyz();
                self.task(Change::Pos(t, from, to), f, a[6]);
            }
            // CHAR_SET_ROT_EX: a0 selector, a1-a3 degrees (absolute), a4 mirror (negates Y for role 1)
            0x1F => {
                let t = select(a[0] as i32, side, role);
                let y = if role == 1 && a[4] != 0.0 {
                    -a[2]
                } else {
                    a[2]
                };
                let w = &mut self.actors[t].world;
                *w = Mat4::from_translation(w.w_axis.xyz()) * rotation(Vec3::new(a[1], y, a[3]));
            }
            // CHAR_ROTATE_EX: a0 selector, a1-a3 degrees (relative), a4 mirror, a5 dur.
            // shortcut: turned in the character's own space (FUN_000e4b4c not decoded); 3 uses, all pitch only
            0x20 => {
                let t = select(a[0] as i32, side, role);
                let y = if role == 1 && a[4] != 0.0 {
                    -a[2]
                } else {
                    a[2]
                };
                let m = self.actors[t].world;
                self.task(Change::Turn(t, m, Vec3::new(a[1], y, a[3])), f, a[5]);
            }
            // CAMERA_EYE_REL / CAMERA_TARGET_REL: a0-a2 offset, a3 frame, a4 mirror, a5 dur
            0x21 | 0x24 => {
                let cam = self.orbit(f);
                let p = self.point(side, &a[0..5]);
                let change = if c.op == 0x21 {
                    Change::Eye(cam.eye, p)
                } else {
                    Change::Target(cam.target, p)
                };
                self.task(change, f, a[5]);
            }
            // CAMERA_EYE_BONE / CAMERA_TARGET_BONE: a0-a5 the bone's point, a6 blend, a7 follow frames
            0x22 | 0x25 => {
                self.orbit(f);
                self.bone_cams.push(BoneCam {
                    bone: self.bone(side, &a),
                    eye: c.op == 0x22,
                    blend: a[6],
                    follow: a[7],
                    t0: f.max(0),
                    ends: None,
                });
            }
            // PARTICLE_PLAY_REL (FUN_00052614): a0 resource, a1-a3 offset, a4 frame, a5 mirror, a6 dur, a7 mash flag
            // PARTICLE_ATTACH (FUN_0005270c): a0 resource, a1-a6 the bone's point, a7 follow it, a8 dur, a9 mash flag
            0x2C | 0x2D => {
                let attach = c.op == 0x2D;
                let [dur, mash] = if attach { [a[8], a[9]] } else { [a[6], a[7]] };
                self.particles.push(Particles {
                    res: a[0] as usize,
                    bone: attach.then(|| self.bone(side, &a[1..])),
                    follow: attach && a[7] != 0.0,
                    origin: if attach { Vec3::ZERO } else { self.point(side, &a[1..6]) },
                    until: (dur > 0.0).then(|| f.max(0).saturating_add(dur as i32)),
                    mash: mash != 0.0,
                    fx: None,
                });
            }
            // CAMERA_FOV2: a0 degrees, a1 relative, a2 dur
            0x27 => {
                self.orbit(f);
                let from = self.orbit_fov;
                self.orbit_fov = a[0] + if a[1] != 0.0 { from } else { 0.0 };
                self.task(Change::Fov(from, self.orbit_fov), f, a[2]);
            }
            // CAMERA_YAW_EX (FUN_00053df8): a0 degrees, a1 relative, a2 dur, a3 mirror. The eye turns about the target
            // to that yaw. a1 does nothing: the handler adds the old yaw only for opcode 0A's number
            0x2A => {
                let c = self.orbit(f);
                let d = c.eye - c.target;
                let to = if role == 1 && a[3] as i32 != 0 { -a[0] } else { a[0] };
                self.task(Change::Yaw(c, d.x.atan2(d.z).to_degrees(), to), f, a[2]);
            }
            // CAMERA_ANIM: a0 id, a1 alt, a2 mode, a3 dur, a4 start frame. The shot plays and holds its last frame;
            // the mode is stored at camera +0x104, which nothing reads, and dur only keeps the command's task alive
            // (FUN_0000b2c8, FUN_0005e0d8), so neither changes what is seen
            0x28 => {
                let id = usize::try_from(alt(a[0], a[1]) as i32).ok();
                if let Some(&Some((file, shot))) = id.and_then(|i| self.cam_anims.get(i)) {
                    self.start_camera(file, (shot, f, a[4], None), load);
                }
            }
            // CAMERA_ANIM_CHAR (side 0 only, FUN_00053a74): a0 side, a1 row, a2 row for role 1, a5 start frame: 0x28
            // with the camera id of that side's character
            0x42 if side == 0 => {
                let s = (a[0] != 0.0) as usize;
                let row = if self.roles[s] == 1 && a[2] >= 0.0 { a[2] } else { a[1] } as usize;
                let id = self.casts[s].as_ref().and_then(|cast| self.cam_table.get(row)?.get(cast.chr).copied());
                let id = id.and_then(|i| usize::try_from(i).ok());
                if let Some(&Some((file, shot))) = id.and_then(|i| self.cam_anims.get(i)) {
                    self.start_camera(file, (shot, f, a[5], None), load);
                }
            }
            // SCENE_PRESET (side 0 only): a0 preset, a1 alt; -1 = random (FUN_000528ac), preset 0 for a battle's first.
            // shortcut: the game's own number for it also skips the last 40 drawn (FUN_0005c0e0)
            0x2E if side == 0 => {
                let n = self.preset_cams.len() as i32;
                let mut p = alt(a[0], a[1]) as i32 % n;
                if p == -1 {
                    let random = (self.rand[0] >> 16) as i32 % 40 % n;
                    p = if self.picked { random } else { 0 };
                    self.picked = true;
                }
                self.set_preset(p, f, load);
            }
            // RANDOM_MOTION (side 0 only, FUN_000533a4): a0 side (absolute), a1 category (< 0: the default),
            // a2 keep the other side visible. Picks row rand % n among the side's rows of that category, shows
            // its face, starts its first motion and shot, then the row's stage preset.
            // shortcut: the category swap for character model 0x1D (category 3 -> 0xD, else 0xE) is skipped;
            // the engine draws base models only
            0x39 if side == 0 => {
                let s = (a[0] != 0.0) as usize;
                let Some(cast) = self.casts[s].as_ref() else {
                    return;
                };
                let cat = match a[1] as i32 {
                    c if c >= 0 => c,
                    _ => match usize::try_from(self.random_rows[s])
                        .ok()
                        .and_then(|r| self.random_cats[s].get(r)?.get(cast.chr))
                    {
                        Some(&c) if c >= 0 => c,
                        _ => return, // the game's "not found random motion category"
                    },
                };
                let rows: Vec<&Vec<i32>> = cast.random.iter().filter(|r| r[0] == cat).collect();
                if rows.is_empty() {
                    return;
                }
                let row = rows[self.rand[s] as usize % rows.len()].clone();
                self.actors[s].visible = true;
                self.actors[s ^ 1].visible = a[2] != 0.0;
                // FUN_00028198 / FUN_0002822c: the upper face and the mouth
                for (part, &v) in [2, 3].iter().zip(&row[11..13]) {
                    if v >= 0 {
                        self.actors[s].face[*part] = v;
                    }
                }
                let preset = row[17];
                let n = self.randoms.len();
                self.randoms.push(Random {
                    side: s,
                    lock: row[16] == 0,
                    row,
                    motion: 0,
                    shot: 0,
                    t0: f.max(0),
                    at: Vec3::ZERO,
                });
                self.random_next(n, true, f.max(0), load);
                self.random_next(n, false, f.max(0), load);
                self.set_preset(preset, f, load);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bone_camera_blends_and_follows() {
        // MYO scene 106: blend 10, follow 20. The bone is read again each frame; the last write is at 9/10 of the way
        let then = (Mat4::IDENTITY, None);
        let bone = Bone { side: 0, slot: 0, offset: Vec3::ZERO, mirror: false, then };
        let mut c = BoneCam { bone, eye: true, blend: 10.0, follow: 20.0, t0: 10, ends: None };
        let mut cam = CameraState { eye: Vec3::ZERO, target: Vec3::Z, roll: 0.0, fov: 1.0 };
        assert!(c.step(10, Vec3::X, &mut cam));
        assert_eq!(cam.eye, Vec3::X * 0.1);
        for f in 11..29 {
            assert!(c.step(f, Vec3::X * 2.0, &mut cam));
        }
        assert_eq!((cam.eye, cam.target), (Vec3::X * 1.8, Vec3::Z));
        // held: the point is written again
        cam.eye = Vec3::ZERO;
        assert!(!c.step(29, Vec3::ZERO, &mut cam));
        assert_eq!(cam.eye, Vec3::X * 1.8);
        // KYM scene 62: neither, so the eye jumps
        c = BoneCam { blend: 0.0, follow: 0.0, ends: None, ..c };
        assert!(!c.step(10, Vec3::Y, &mut cam));
        assert_eq!(cam.eye, Vec3::Y);
    }

    #[test]
    fn next_scene_freezes_the_camera() {
        // logged live (test 99): KYM's press 1 ends rolled by -13.5 degrees; the line after it starts unrolled
        let (eye, target) = (Vec3::new(-22.0555, 5.3444, 0.8666), Vec3::new(11.659, 17.434, -0.388));
        let fov = 30f32.to_radians();
        let rolled = CameraState { eye, target, roll: -0.2357, fov };
        let mut p = Player { cam: Cam::Fixed(rolled), ..Player::default() };
        p.next_scene(vec![], vec![], [0, 1], 241);
        let c = p.camera(0);
        assert_eq!((c.eye, c.target, c.roll, c.fov), (eye, target, 0.0, fov));
        // a random motion's write moves the target; the eye stays within a cut step (35.8 * TAU / 65536)
        p.aim(0, Vec3::ZERO);
        assert_eq!(p.camera(0).target, Vec3::ZERO);
        assert!((p.camera(0).eye - eye).length() < 0.005);
    }

    #[test]
    fn goes_on_past_the_end() {
        // END on 5: a zoom of 10 frames goes on, a command on 7 never runs
        let cmd = |start, op| Cmd { start, op, a: [0.0; 10] };
        let cam = CameraState { eye: Vec3::ZERO, target: Vec3::Z, roll: 0.0, fov: 1.0 };
        let zoom = Task { change: Change::Fov(10.0, 20.0), t0: 0, dur: 10.0 };
        let mut p = Player { cam: Cam::Fixed(cam), tasks: vec![zoom], ..Player::default() };
        p.cmds = vec![cmd(4, 0x0D), cmd(5, 0x0D), cmd(5, 1), cmd(7, 0x0D)];
        for f in 0..10 {
            p.step(f, &|_| vec![]);
        }
        assert_eq!(p.sounds.len(), 2);
        assert!((p.camera(9).fov - 20f32.to_radians()).abs() < 1e-6);
        // a damaged scene
        p.cmds = [vec![cmd(0, 0x0D); 1000], vec![cmd(5, 1)]].concat();
        p.step(0, &|_| vec![]);
        assert_eq!(p.sounds.len(), MANY);
    }

    #[test]
    fn a_command_listed_after_a_later_one_never_runs() {
        let cmd = |start, op| Cmd { start, op, a: [0.0; 10] };
        let mut p = Player { cmds: vec![cmd(5, 0x0D), cmd(3, 0x0D), cmd(9, 1)], ..Player::default() };
        let heard = [-1, 3, 5, 9].map(|f| {
            p.step(f, &|_| vec![]);
            p.sounds.len()
        });
        assert_eq!(heard, [0, 0, 1, 1]);
    }

    fn cmd(start: i32, op: u32, a: &[f32]) -> Cmd {
        let mut c = Cmd { start, op, a: [0.0; 10] };
        c.a[..a.len()].copy_from_slice(a);
        c
    }

    /// Two characters; side 1 plays a looping motion of 60 frames.
    fn two_actors() -> Vec<Actor> {
        let actor = |play| Actor {
            world: Mat4::IDENTITY,
            visible: true,
            play,
            face: [0; 4],
            drive: [true; 4],
            pupils: [0.0; 2],
            tint: None,
        };
        let play = Play {
            file: 0,
            t0: 0,
            start: 0.0,
            looped: true,
            number: None,
            frames: 60,
            blend: 0.0,
            from: None,
            hold: None,
        };
        vec![actor(None), actor(Some(play))]
    }

    #[test]
    fn look_turn_and_tint() {
        // NAD scene 54: to a yaw of 25.65 degrees, whatever a1 says; the distance and the height stay
        let (eye, target) = (Vec3::new(0.0, 14.0, 10.0), Vec3::new(0.0, 12.0, 0.0));
        let cam = CameraState { eye, target, roll: 0.0, fov: 1.0 };
        let mut p = Player { cam: Cam::Fixed(cam), roles: [0, 1], ..Player::default() };
        p.cmds = vec![cmd(0, 0x2A, &[25.65, 1.0, 2.0]), cmd(9, 1, &[])];
        for (f, yaw) in [(0, 12.825f32), (1, 25.65), (2, 25.65)] {
            p.step(f, &|_| vec![]);
            let d = p.camera(f).eye - target;
            assert!((d.x.atan2(d.z).to_degrees() - yaw).abs() < 0.01 && (d.y - 2.0).abs() < 0.01, "{f}");
        }
        // MYO scene 101: both black on frames 0 to 14
        p.actors = two_actors();
        p.cmds = vec![cmd(-1, 0x31, &[1.0, 0.0, 0.0, 0.0, 15.0]), cmd(-1, 0x31, &[0.0, 0.0, 0.0, 0.0, -1.0]), cmd(99, 1, &[])];
        let tinted = [-1, 14, 15].map(|f| {
            p.step(f, &|_| vec![]);
            [0, 1].map(|s| p.actors[s].tint.is_some())
        });
        assert_eq!(tinted, [[true, true], [true, true], [true, false]]);
        // KYM scene 52 looks to its right with weight 0.7: (-0.049, 0) in the game's memory (test 100)
        p.cmds = vec![cmd(0, 0x30, &[2.0, 6.0, 0.7]), cmd(1, 0x30, &[2.0, 7.0, 1.0]), cmd(2, 0x30, &[]), cmd(9, 1, &[])];
        let pupils = [0, 1, 2].map(|f| {
            p.step(f, &|_| vec![]);
            p.actors[0].pupils.map(|v| (v * 1000.0).round())
        });
        assert_eq!(pupils, [[-49.0, 0.0], [70.0, 60.0], [0.0, 0.0]]);
    }

    #[test]
    fn scene_start() {
        let mut p = Player { actors: two_actors(), roles: [0, 1], ..Player::default() };
        // a scene that sets no place or preset: both in their own slots, preset 0's layout (KYM 63, live); a battle's
        // first random preset is 0, the next one (a random number % 40) % the count
        (p.preset_cams, p.preset, p.rand) = (vec![PresetCam::Keep; 11], 9, [35 << 16, 0]);
        p.next_scene(vec![cmd(0, 0x2E, &[-1.0, -1.0]), cmd(9, 1, &[])], vec![], [1, 0], 12);
        // a character without a motion of its own keeps its last pose, here the motion's frame 12 (MYO 56, live)
        let frame = |p: &Player, f| p.actors[1].play.as_ref().unwrap().frame(f, 60);
        assert_eq!([frame(&p, 0), frame(&p, 40)], [12.0; 2]);
        p.next_scene(p.cmds.clone(), vec![], [1, 0], 41);
        assert_eq!(frame(&p, 40), 12.0);
        assert_eq!((p.preset, p.actors[0].world, p.actors[1].world), (0, formation(1), formation(0)));
        let picks = [0, 0].map(|f| {
            p.step(f, &|_| vec![]);
            p.preset
        });
        assert_eq!(picks, [0, 2]);
        // a preset that resets the camera (TUB 59 on NSM, live)
        p.preset_cams[2] = PresetCam::Reset;
        p.set_preset(2, 5, &|_| vec![]);
        let c = p.camera(5);
        assert_eq!((c.eye, c.target, c.roll, c.fov.to_degrees()), (Vec3::ZERO, Vec3::NEG_Z, 0.0, 45.0));
        // KYM scene 54: a shot from the setup pass shows its first frame in the scene's frame 0 (test 100)
        p.cam_anims = vec![Some((7, 0))];
        p.cmds = vec![cmd(-1, 0x28, &[0.0, -1.0]), cmd(9, 1, &[])];
        p.step(-1, &|_| [b"#AMC".to_vec(), vec![0; 0x20]].concat());
        assert!(matches!(p.cam, Cam::Anim { t0: 0, .. }));
    }

    #[test]
    fn scene_finished() {
        // logged live (test 99); lengths from the files
        let cmd = |start, op, a0| Cmd { start, op, a: [a0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] };
        // CMN 130 with a 1.4 s voice: finished before its END; without a voice, and with END.a0 = -1: after END
        let s = [cmd(30, 0x0F, 0.0), cmd(90, 1, 0.0)];
        assert_eq!(finished(&s, Some(41.355), None, None), 74);
        assert_eq!(finished(&s, Some(77.691), None, None), 110);
        assert_eq!(finished(&s, None, None, None), 91);
        // a damaged header: a rate of 0
        assert_eq!(finished(&s, Some(f64::INFINITY), None, None), LONGEST);
        assert_eq!(finished(&[cmd(30, 0x0F, 0.0), cmd(136, 1, -1.0)], Some(103.2), None, None), 137);
        // two voices, as in CMN 103 and 108 (made-up lengths): the later end counts, and a reply alone is waited for too
        let two = [cmd(39, 0x0F, 0.0), cmd(70, 0x44, 0.0), cmd(210, 1, 0.0)];
        assert_eq!(finished(&two, Some(50.0), Some(90.0), None), 162);
        assert_eq!(finished(&two, Some(150.0), Some(90.0), None), 191);
        assert_eq!(finished(&two, None, Some(90.0), None), 162);
        // CMN 141: the voice ends first, then the movie of 75 frames
        let s = [cmd(75, 0x3A, 0.0), cmd(75, 0x0F, 0.0), cmd(105, 1, 0.0)];
        assert_eq!(finished(&s, Some(58.9), None, Some(75.0 * 1.001)), 153);
    }

    #[test]
    fn selector() {
        assert_eq!([0, 1, 2, 3].map(|s| select(s, 0, 1)), [0, 1, 1, 0]);
        assert_eq!([0, 1, 2, 3].map(|s| select(s, 1, 0)), [1, 0, 1, 0]);
        assert_eq!(select(31, 1, 0), 0);
    }

    #[test]
    fn stage_turns() {
        // MYO scene 58's STAGE_ROT_Y
        let turn = Some((0.25, 0, 125));
        assert_eq!([0, 124, 125].map(|f| stage_yaw(turn, f)), [0.25, 31.25, 0.0]);
    }

    #[test]
    fn mirror_in_frame() {
        // a frame at x = 10 turned 90 degrees: the point's local x flips, y and z stay
        let m =
            Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)) * rotation(Vec3::new(0.0, 90.0, 0.0));
        let q = mirror(m.transform_point3(Vec3::new(3.0, 1.0, 2.0)), m);
        assert!((m.inverse().transform_point3(q) - Vec3::new(-3.0, 1.0, 2.0)).length() < 1e-4);
    }

    #[test]
    fn fade_counts_updates_since_command() {
        // live: blend 30 set on a motion started at frame 70: counter 2 of 29 at frame 71, 29 from frame 98 on
        let prev = Play {
            file: 0,
            t0: 0,
            start: 5.0,
            looped: true,
            number: None,
            frames: 10,
            blend: 0.0,
            from: None,
            hold: None,
        };
        let p = Play {
            t0: 70,
            blend: 30.0,
            from: Some(Box::new(prev.clone())),
            ..prev
        };
        assert_eq!(p.fade_steps(71), Some(2));
        assert_eq!(p.fade_steps(97), Some(28));
        assert_eq!(p.fade_steps(98), None);
    }

    #[test]
    fn formation_matches_game() {
        // live: side 0 at (-5, 0, 0) turned +45 degrees about Y
        let m = formation(0);
        assert!((m.w_axis.xyz() - Vec3::new(-5.0, 0.0, 0.0)).length() < 1e-6);
        assert!((m.x_axis.xyz() - Vec3::new(0.70710677, 0.0, -0.70710677)).length() < 1e-6);
    }
}
