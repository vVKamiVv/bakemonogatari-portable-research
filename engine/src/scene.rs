//! Scene interpreter: plays one scene of a `SCENE_<CHR>.amb` file frame by frame, as the game's executor
//! FUN_0004f674 does (docs/scene-opcodes.md). It runs the commands that place and animate the characters,
//! move the camera, switch stage presets and faces, and lip-sync side 0's voice. Sound, sprites, particles,
//! look-at and bone cameras are skipped.
use crate::formats::*;
use glam::{Mat4, Vec3, Vec4Swizzles};
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub struct Cmd {
    pub start: i32,
    pub op: u32,
    pub a: [f32; 10],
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
}

impl Play {
    /// Motion frame shown at scene frame f. A motion advances once in the frame it starts: live, one started
    /// at frame 70 was on its frame 2 at frame 71. Loops wrap at `frames`; others hold at `frames - 1` (live:
    /// a 41-frame loop on frame 13 after 136 frames, a 51-frame motion held at 50).
    pub fn frame(&self, f: i32, frames: u32) -> f32 {
        let t = self.start + (f - self.t0 + 1) as f32;
        if self.looped {
            t % frames.max(1) as f32
        } else {
            t.min(frames.saturating_sub(1) as f32)
        }
    }

    /// Cross-fade steps done at scene frame f, while the fade runs. The blend counter (mc+0x250) counts the
    /// motion updates since the command (not the start frame) up to blend - 1; weight = steps / (blend - 1).
    pub fn fade_steps(&self, f: i32) -> Option<i32> {
        let k = f - self.t0 + 1;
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
        /// the side whose face the target follows instead of the file's target (camera+0x980)
        lock: Option<usize>,
    },
    /// the orbit camera set by the eye/target/FOV commands
    Fixed(CameraState),
}

#[derive(Clone, Copy)]
enum Change {
    Pos(usize, Vec3, Vec3),
    /// start matrix, total rotation (degrees)
    Turn(usize, Mat4, Vec3),
    Eye(Vec3, Vec3),
    Target(Vec3, Vec3),
    Fov(f32, f32),
}

/// A change spread linearly over `dur` frames (the tasks linked into player+0xA8).
pub struct Task {
    change: Change,
    t0: i32,
    dur: f32,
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
}

/// A sound a command starts.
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
    /// orbit camera FOV in degrees (camera+0x80, FUN_0000b5d0), used when the eye or target is set
    pub orbit_fov: f32,
    pub preset: usize,
    /// per stage preset: the camera it starts (camera file, shot, still frame), if any
    pub preset_cams: Vec<Option<(u32, usize, Option<f32>)>>,
    /// CAMERA_ANIM id -> (camera file, shot) (ID08072, slot -> `<CHR>_EX.amc`)
    pub cam_anims: Vec<Option<(u32, usize)>>,
    /// MOTION_PLAY_TABLE rows (ID08076), one column per battle character
    pub motion_table: Vec<Vec<i32>>,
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
    /// RANDOM_MOTION's default category (FUN_0005c564): table ID08180 for side 0, ID08188 for side 1, at the row
    /// the talk line gives (`random_rows`, player+0x64 / +0x68; -1 = none) and the side's battle character column
    pub random_cats: [Vec<Vec<i32>>; 2],
    pub random_rows: [i32; 2],
    pub random: Option<Random>,
    /// the stage's parts shown (FUN_0002c4b0): hidden by MOVIE_START, set by STAGE_PARTS_VISIBLE
    pub stage_visible: bool,
    /// sprites on screen, in the order they were started
    pub sprites: Vec<Sprite>,
    /// SPRITE_SHOW_CHAR's and SPRITE_SHOW_STAGE's resources: ID08077 (row x battle character) and ID08080
    /// (row x stage)
    pub sprite_tables: [Vec<Vec<i32>>; 2],
    pub stage: usize,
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
    /// The scene's last frame: the first END command's start.
    pub fn length(&self) -> i32 {
        self.cmds.iter().find(|c| c.op == 1).map_or(0, |c| c.start)
    }

    /// The camera at scene frame f.
    pub fn camera(&self, f: i32) -> CameraState {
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

    /// The side whose face the camera target follows, if the playing shot is locked.
    pub fn locked(&self) -> Option<usize> {
        match self.cam {
            Cam::Anim { lock, .. } => lock,
            Cam::Fixed(_) => None,
        }
    }

    /// The characters swap list sides (the next scene's speaker is the other one).
    pub fn swap(&mut self) {
        self.actors.swap(0, 1);
        self.casts.swap(0, 1);
        if let Cam::Anim { lock, .. } = &mut self.cam {
            *lock = lock.map(|s| s ^ 1);
        }
    }

    /// Starts the next scene's commands where this one ended: motions and the camera keep playing, their frames
    /// counted from the new scene's frame 0. The old scene's tasks end (`FUN_0004ef5c` → `FUN_000587b4` on
    /// player+0xA8): moves, turns, camera moves, the lip-sync, the random motion and the sprites. A scene object
    /// that becomes active (FUN_0004edf0) shows both characters and resets their faces (FUN_0005c33c), and applies
    /// preset 0's layout, which shows the stage again. shortcut: FUN_0005c33c also puts them back in their formation
    /// slots and FUN_00027dd4 resets a costume part, and FUN_0004ef5c clears the camera anchor (+0x890) and the
    /// target lock (+0x8E0); positions, costumes and the shot's anchor carry over, and the layout stays the current
    /// preset's, not preset 0's
    pub fn next_scene(&mut self, cmds: Vec<Cmd>, listener: Vec<Cmd>, by: i32) {
        (self.cmds, self.listener) = (cmds, listener);
        for a in &mut self.actors {
            (a.visible, a.face, a.drive) = (true, [0; 4], [true; 4]);
            let mut p = a.play.as_mut();
            while let Some(play) = p {
                play.t0 -= by;
                p = play.from.as_deref_mut();
            }
        }
        if let Cam::Anim { t0, .. } = &mut self.cam {
            *t0 -= by;
        }
        self.tasks.clear();
        // a scene object's deactivation stops its movie (FUN_0004eb04 when +0x970 is set)
        (self.voice_t0, self.random, self.movie_t0) = (None, None, None);
        self.sprites.clear();
        self.stage_visible = true;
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
            t0: f,
            start,
            still,
            anchor: Mat4::IDENTITY,
            lock: None,
        };
    }

    /// FUN_0004fc64: a stage preset's layout and camera. shortcut: the number is taken modulo the preset count
    /// (RANDOM_MOTION passes 71, past HAV's 11 presets)
    fn set_preset(&mut self, p: i32, f: i32, load: &dyn Fn(u32) -> Vec<u8>) {
        self.preset = p.rem_euclid(self.preset_cams.len() as i32) as usize;
        // a layout apply (FUN_0002c888) shows the stage's parts again
        self.stage_visible = true;
        if let Some((file, shot, still)) = self.preset_cams[self.preset] {
            self.start_camera(file, (shot, f, 0.0, still), load);
        }
    }

    /// The random-motion task's next motion (FUN_000600f4) or camera shot (FUN_0006024c): row words 6-10 /
    /// 1-5. A motion plays once, the last one (next word < 0) loops. Shots are `CHR_RND.amc` shots placed with
    /// the character's matrix at their start.
    fn random_next(&mut self, motion: bool, f: i32, load: &dyn Fn(u32) -> Vec<u8>) {
        let Some(r) = &mut self.random else { return };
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
                (*anchor, *l) = (self.actors[s].world, lock.then_some(s));
            }
        }
    }

    /// Runs scene frame f (-1 = the setup pass): its commands, then the running interpolations.
    pub fn step(&mut self, f: i32, load: &dyn Fn(u32) -> Vec<u8>) {
        let due: Vec<(usize, Cmd)> = (self.cmds.iter().map(|c| (self.side, c)))
            .chain(self.listener.iter().map(|c| (1, c)))
            .filter(|(_, c)| c.start == f)
            .map(|(s, c)| (s, *c))
            .collect();
        for (side, c) in due {
            self.run(c, side, f, load);
        }
        self.sprites.retain(|s| s.until.is_none_or(|u| f < u));
        // the random-motion task (FUN_0005fc68): the next motion once the character's has ended
        // (FUN_000269a0), the next shot once the camera's is done (camera+0x118)
        if let Some(s) = self.random.as_ref().map(|r| r.side) {
            let ended = self.actors[s].play.as_ref().is_some_and(|p| {
                !p.looped && p.frame(f - 1, p.frames) >= p.frames.saturating_sub(1) as f32
            });
            let shot_done = match self.cam {
                Cam::Anim {
                    file,
                    shot,
                    t0,
                    start,
                    still: None,
                    ..
                } => start + (f - t0) as f32 >= self.cams[&file].frames(shot) as f32,
                _ => false,
            };
            if ended {
                self.random_next(true, f, load);
            }
            if shot_done {
                self.random_next(false, f, load);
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
                if let Some(p) = &self.actors[s].play {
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
                }
            }
            Change::Fov(a, b) => {
                if let Cam::Fixed(cam) = &mut self.cam {
                    cam.fov = (a + (b - a) * k).to_radians();
                }
            }
        }
    }

    fn task(&mut self, change: Change, f: i32, dur: f32) {
        if dur > 0.0 {
            self.tasks.push(Task { change, t0: f, dur });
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
                    .then(|| t0 + b[4] as i32 + play as i32);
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
            // CAMERA_FOV2: a0 degrees, a1 relative, a2 dur
            0x27 => {
                self.orbit(f);
                let from = self.orbit_fov;
                self.orbit_fov = a[0] + if a[1] != 0.0 { from } else { 0.0 };
                self.task(Change::Fov(from, self.orbit_fov), f, a[2]);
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
            // SCENE_PRESET (side 0 only): a0 preset, a1 alt; -1 = random
            0x2E if side == 0 => {
                let mut p = alt(a[0], a[1]) as i32 % self.preset_cams.len() as i32;
                if p == -1 {
                    p = 0; // shortcut: the game's first random pick is 0; later random picks are not reproduced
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
                self.random = Some(Random {
                    side: s,
                    lock: row[16] == 0,
                    row,
                    motion: 0,
                    shot: 0,
                    t0: f.max(0),
                });
                self.random_next(true, f.max(0), load);
                self.random_next(false, f.max(0), load);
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
    fn selector() {
        assert_eq!([0, 1, 2, 3].map(|s| select(s, 0, 1)), [0, 1, 1, 0]);
        assert_eq!([0, 1, 2, 3].map(|s| select(s, 1, 0)), [1, 0, 1, 0]);
        assert_eq!(select(31, 1, 0), 0);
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
