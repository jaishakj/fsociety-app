use fsociety_fx::Spring;
use makepad_widgets::makepad_draw::{decode_image_from_data, TextureAnimation};
use makepad_widgets::makepad_platform::event::TouchState;
use makepad_widgets::*;
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

const ATLAS_COLS: f32 = 3.0;
const DEAD_ZONE_PX: f64 = 52.0;
const HYSTERESIS_RAD: f64 = 0.12;
const BOOP_BLINK_SECS: f64 = 0.11;
const BOOP_DURATION_SECS: f64 = 0.86;
const DIZZY_WINDOW_SECS: f64 = 1.8;
const DIZZY_AFTER_COUNT: u32 = 4;
const DIZZY_DURATION_SECS: f64 = 1.35;
const MOUSE_POINTER_ID: u64 = u64::MAX;

// Eight directional sectors clockwise from right (x+ axis, y pointing down),
// mapped onto the 3x3 top half of the atlas (rows 0..2).
const SECTOR_CELLS: [usize; 8] = [
    5, // right      (row 1, col 2)
    8, // down-right (row 2, col 2)
    7, // down       (row 2, col 1)
    6, // down-left  (row 2, col 0)
    3, // left       (row 1, col 0)
    0, // up-left    (row 0, col 0)
    1, // up         (row 0, col 1)
    2, // up-right   (row 0, col 2)
];

// Normalized look-lean vectors paired with each directional sector.
const SECTOR_VECTORS: [(f32, f32); 8] = [
    (1.0, 0.0),
    (0.75, 0.75),
    (0.0, 1.0),
    (-0.75, 0.75),
    (-1.0, 0.0),
    (-0.75, -0.75),
    (0.0, -1.0),
    (0.75, -0.75),
];

// Reactions reside in rows 3..5 of the combined 3x6 atlas (indices 9..17; local 0..8):
// 0=blink, 1=heart, 2=sparkle, 3=surprised, 4=starry, 5=blush, 6=sleepy, 7=dizzy, 8=delighted.
const REACTION_BLINK: usize = 0;
const REACTION_SLEEPY: usize = 6;
const REACTION_DIZZY: usize = 7;
const BOOP_PAYOFFS: [usize; 6] = [1, 2, 8, 4, 5, 3];
const KICKS_BLINK_SECS: f64 = 0.065;
const KICKS_PAYOFFS: [usize; 6] = [4, 2, 1, 4, 2, 1];

script_mod! {
    use mod.prelude.widgets_internal.*

    set_type_default() do #(DrawLiveMascot::script_shader(vm)){
        ..mod.draw.DrawQuad
        atlas_tex: texture_2d(float)
        cell: vec2(1.0, 1.0)
        prev_cell: vec2(1.0, 1.0)
        cell_blend: 1.0
        anim_scale: vec2(1.0, 1.0)
        anim_offset: vec2(0.0, 0.0)
        anim_tilt: 0.0
        anim_bend: 0.0
        anim_pitch: 0.0
        head_lag: 0.0
        shadow_scale: 1.0
        glow_strength: 0.0
        kicks_mode: 0.0
        accent_color: vec4(1.0, 0.24, 0.34, 1.0)

        pixel: fn() {
            let min_dim = max(min(self.rect_size.x, self.rect_size.y), 1.0)
            let sp = (self.pos - vec2(0.5, 0.5)) * (self.rect_size / min_dim) + vec2(0.5, 0.5)

            // Grounded contact shadow beneath the mascot's feet.
            let shadow_center = vec2(0.5 + self.anim_offset.x * 0.35, 0.905)
            let sd = (sp - shadow_center) / vec2(0.22 * self.shadow_scale, 0.036 * self.shadow_scale)
            let shadow_a = (1.0 - smoothstep(0.20, 1.0, dot(sd, sd))) * (0.44 * clamp(self.shadow_scale, 0.4, 1.25))
            let shadow_p = vec4(0.0, 0.0, 0.0, shadow_a)

            // Neon floor turntable halo for Kicks mode (stage canvas handles aerial arcs cleanly).
            let floor_ring_d = length((sp - shadow_center) / vec2(0.32 * self.shadow_scale, 0.056 * self.shadow_scale))
            let floor_ring_a = smoothstep(1.12, 0.92, floor_ring_d) * smoothstep(0.64, 0.88, floor_ring_d) * (0.42 + self.glow_strength * 0.56) * self.kicks_mode
            let ring_p = vec4(self.accent_color.xyz * floor_ring_a, clamp(floor_ring_a, 0.0, 0.88))

            // Soft celebration glow behind the character during reactions.
            let gd = (sp - vec2(0.5, 0.48)) / vec2(0.36, 0.40)
            let glow_a = (1.0 - smoothstep(0.10, 1.0, dot(gd, gd))) * self.glow_strength
            let glow_p = vec4(self.accent_color.xyz * glow_a, glow_a)

            // Inverse rigid + squash-stretch + secondary spring follow-through warp anchored at feet.
            let pivot = vec2(0.5, 0.89)
            let rel = sp - pivot - self.anim_offset
            let cos_t = cos(-self.anim_tilt)
            let sin_t = sin(-self.anim_tilt)
            let rot = vec2(rel.x * cos_t - rel.y * sin_t, rel.x * sin_t + rel.y * cos_t)
            let unscaled = vec2(
                rot.x / max(self.anim_scale.x, 0.1),
                rot.y / max(self.anim_scale.y, 0.1)
            )
            let frame_scale = mix(0.92, 0.965, self.kicks_mode)
            let local = unscaled / frame_scale + pivot
            // Multi-zone anatomical weights: 0..0.43 head/hood, 0.43..0.72 chest, 0.72..1.0 sneakers.
            let zone_head = 1.0 - smoothstep(0.32, 0.48, local.y)
            let zone_legs = smoothstep(0.68, 0.80, local.y)
            let leg_side = smoothstep(0.42, 0.58, local.x) * 2.0 - 1.0
            let head_drift = (self.anim_bend * 0.42 + self.head_lag * 0.24) * zone_head
            let head_nod = (local.y - 0.30) * self.anim_pitch * 0.095 * zone_head
            let shoe_tap = (self.anim_scale.x - 1.0) * 0.42 * zone_legs * leg_side
            let height_factor = clamp((pivot.y - local.y) / pivot.y, 0.0, 1.0)
            let pinch_scale = mix(0.34, 0.52, self.kicks_mode)
            let depth_pinch = 1.0 - (local.y - 0.5) * (self.anim_bend + self.head_lag * 0.4) * pinch_scale
            let curved_x = (local.x - 0.5) * depth_pinch + 0.5 - self.anim_bend * height_factor * height_factor - head_drift
            let tile_uv = vec2(curved_x, clamp(local.y + shoe_tap - head_nod, 0.0, 1.0))

            let bg_base = glow_p + shadow_p * (1.0 - glow_p.w)
            let bg_p = ring_p + bg_base * (1.0 - ring_p.w)
            if tile_uv.x < 0.0 || tile_uv.x > 1.0 || tile_uv.y < 0.0 || tile_uv.y > 1.0 {
                return bg_p
            }

            let clamped_uv = clamp(tile_uv, vec2(0.002, 0.002), vec2(0.998, 0.998))
            let atlas_uv = vec2(
                (self.cell.x + clamped_uv.x) / 3.0,
                (self.cell.y + clamped_uv.y) / 6.0
            )
            let texel = self.atlas_tex.sample(atlas_uv)
            let fg_curr = Pal.premul(vec4(texel.x, texel.y, texel.z, texel.w))
            var fg_p = fg_curr
            if self.cell_blend < 0.999 {
                let prev_uv = vec2(
                    (self.prev_cell.x + clamped_uv.x) / 3.0,
                    (self.prev_cell.y + clamped_uv.y) / 6.0
                )
                let prev_tex = self.atlas_tex.sample(prev_uv)
                let fg_prev = Pal.premul(vec4(prev_tex.x, prev_tex.y, prev_tex.z, prev_tex.w))
                fg_p = mix(fg_prev, fg_curr, self.cell_blend)
            }
            // Directional 3D rim-light normal sampled strictly within current atlas cell bounds.
            let dx_uv = vec2((self.cell.x + min(clamped_uv.x + 0.014, 0.998)) / 3.0, atlas_uv.y)
            let dy_uv = vec2(atlas_uv.x, (self.cell.y + min(clamped_uv.y + 0.014, 0.998)) / 6.0)
            let edge_dx = self.atlas_tex.sample(dx_uv).w - texel.w
            let edge_dy = self.atlas_tex.sample(dy_uv).w - texel.w
            let ldir_raw = vec2(self.anim_bend * 4.5 + 0.55, self.anim_pitch * 0.85 - 0.65)
            let light_dir = ldir_raw / max(length(ldir_raw), 0.001)
            let rim_hit = clamp(dot(vec2(-edge_dx, -edge_dy), light_dir) * 2.4, 0.0, 1.0)
            let rim_boost = rim_hit * fg_p.w * (0.42 + 0.40 * self.kicks_mode + self.glow_strength * 0.58)
            let lit_rgb = fg_p.rgb + self.accent_color.xyz * (rim_boost * fg_p.w)
            let lit_fg = vec4(clamp(lit_rgb, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0)), fg_p.w)
            return lit_fg + bg_p * (1.0 - lit_fg.w)
        }
    }

    mod.widgets.LiveMascotBase = #(LiveMascotWidget::register_widget(vm))
    mod.widgets.LiveMascot = set_type_default() do mod.widgets.LiveMascotBase{
        width: 260
        height: 260
        kicks_mode: false
        accent: vec4(1.0, 0.24, 0.34, 1.0)
    }
}

#[derive(Clone, Debug, Default)]
pub enum LiveMascotAction {
    #[default]
    None,
    Booped {
        count: u32,
        dizzy: bool,
    },
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawLiveMascot {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    cell: Vec2f,
    #[live]
    prev_cell: Vec2f,
    #[live]
    cell_blend: f32,
    #[live]
    anim_scale: Vec2f,
    #[live]
    anim_offset: Vec2f,
    #[live]
    anim_tilt: f32,
    #[live]
    anim_bend: f32,
    #[live]
    anim_pitch: f32,
    #[live]
    head_lag: f32,
    #[live]
    shadow_scale: f32,
    #[live]
    glow_strength: f32,
    #[live]
    kicks_mode: f32,
    #[live]
    accent_color: Vec4f,
}

#[derive(Script, ScriptHook, Widget)]
pub struct LiveMascotWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    directions_src: Option<ScriptHandleRef>,
    #[live]
    reactions_src: Option<ScriptHandleRef>,
    #[live]
    kicks_mode: bool,
    #[live]
    accent: Vec4f,
    #[redraw]
    #[live]
    draw_bg: DrawLiveMascot,

    #[rust]
    atlas: Option<Texture>,
    #[rust]
    atlas_loaded: bool,
    #[rust]
    area: Area,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    active: bool,
    #[rust]
    last_time: Option<f64>,
    #[rust]
    anim_time: f64,

    #[rust]
    boop_started: Option<f64>,
    #[rust]
    boop_count: u32,
    #[rust]
    rapid_boops: u32,
    #[rust]
    last_boop_at: f64,
    #[rust]
    dizzy_until: f64,

    #[rust]
    active_reaction: Option<usize>,
    #[rust]
    payoff_reaction: Option<usize>,
    #[rust]
    payoff_at: f64,
    #[rust]
    reaction_until: f64,

    #[rust]
    blink_until: f64,
    #[rust]
    double_blink_at: f64,
    #[rust]
    next_blink_at: f64,
    #[rust]
    last_pointer_at: f64,
    #[rust]
    next_glance_at: f64,
    #[rust]
    glance_step: usize,

    #[rust]
    current_sector: Option<usize>,
    #[rust]
    target_cell: usize,
    #[rust]
    target_aim: Vec2f,
    #[rust]
    aim: Vec2f,
    #[rust]
    aim_vel: Vec2f,
    #[rust]
    head_lag_pos: f32,
    #[rust]
    head_lag_vel: f32,
    #[rust]
    cell_initialized: bool,
    #[rust]
    target_rendered_cell: Vec2f,
    #[rust]
    blend_from_cell: Vec2f,
    #[rust]
    cell_blend_progress: f32,

    #[rust]
    pointer_starts: HashMap<u64, Vec2d>,
    #[rust]
    reduced_motion: bool,
}

impl LiveMascotWidget {
    pub fn set_active_with_motion(&mut self, cx: &mut Cx, active: bool, reduced_motion: bool) {
        let motion_changed = self.reduced_motion != reduced_motion;
        self.reduced_motion = reduced_motion;
        if self.active == active && !motion_changed {
            return;
        }
        self.active = active;
        let loop_bit = if self.kicks_mode {
            crate::perf::LOOP_KICKS_3D
        } else {
            crate::perf::LOOP_HERO_MASCOT
        };
        if active && !reduced_motion {
            self.last_time = None;
            crate::perf::set_loop_active(loop_bit, true);
            self.next_frame = cx.new_next_frame();
        } else {
            self.last_time = None;
            self.next_frame = NextFrame::default();
            crate::perf::set_loop_active(loop_bit, false);
            if !active {
                self.pointer_starts.clear();
            }
            if reduced_motion {
                self.draw_bg.anim_scale = vec2(1.0, 1.0);
                self.draw_bg.anim_offset = vec2(0.0, 0.0);
                self.draw_bg.anim_tilt = 0.0;
                self.draw_bg.anim_bend = 0.0;
                self.draw_bg.head_lag = 0.0;
                self.draw_bg.shadow_scale = 1.0;
                self.draw_bg.glow_strength = 0.0;
                self.area.redraw(cx);
            }
        }
    }

    pub fn trigger_boop(&mut self, cx: &mut Cx) -> (u32, bool) {
        let now = Cx::monotonic_now();
        self.last_pointer_at = now;
        self.boop_count = self.boop_count.saturating_add(1);
        self.rapid_boops = if now - self.last_boop_at < DIZZY_WINDOW_SECS {
            self.rapid_boops.saturating_add(1)
        } else {
            1
        };
        self.last_boop_at = now;
        let dizzy = self.rapid_boops >= DIZZY_AFTER_COUNT;
        if self.reduced_motion {
            if dizzy {
                self.rapid_boops = 0;
            }
            // Static mascot frame under reduced motion: simple snap reaction without looping.
            let cell_idx = if dizzy {
                REACTION_DIZZY
            } else {
                let pool = if self.kicks_mode {
                    &KICKS_PAYOFFS
                } else {
                    &BOOP_PAYOFFS
                };
                pool[(self.boop_count as usize - 1) % pool.len()]
            };
            let cell = vec2((cell_idx % 3) as f32, 3.0 + (cell_idx / 3) as f32);
            self.draw_bg.cell = cell;
            self.draw_bg.prev_cell = cell;
            self.draw_bg.cell_blend = 1.0;
            self.draw_bg.anim_scale = vec2(1.0, 1.0);
            self.draw_bg.anim_offset = vec2(0.0, 0.0);
            self.draw_bg.anim_tilt = 0.0;
            self.draw_bg.anim_bend = 0.0;
            self.area.redraw(cx);
            return (self.boop_count, dizzy);
        }
        self.boop_started = Some(now);

        if dizzy {
            self.rapid_boops = 0;
            self.dizzy_until = now + DIZZY_DURATION_SECS;
            self.active_reaction = Some(REACTION_DIZZY);
            self.payoff_reaction = None;
            self.reaction_until = self.dizzy_until;
        } else {
            let pool = if self.kicks_mode {
                &KICKS_PAYOFFS
            } else {
                &BOOP_PAYOFFS
            };
            let payoff = pool[(self.boop_count as usize - 1) % pool.len()];
            if self.kicks_mode {
                self.active_reaction = None;
                self.payoff_reaction = Some(payoff);
                self.payoff_at = now + KICKS_BLINK_SECS;
            } else {
                self.active_reaction = Some(REACTION_BLINK);
                self.payoff_reaction = Some(payoff);
                self.payoff_at = now + BOOP_BLINK_SECS;
            }
            self.reaction_until = now + BOOP_DURATION_SECS;
        }

        self.target_aim = vec2(0.0, -0.15);
        self.aim_vel.y -= 2.2;
        if self.active && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        self.area.redraw(cx);
        (self.boop_count, dizzy)
    }

    fn ensure_atlas(&mut self, cx: &mut Cx) {
        if self.atlas_loaded {
            return;
        }
        let (Some(dir_ref), Some(react_ref)) =
            (self.directions_src.as_ref(), self.reactions_src.as_ref())
        else {
            self.atlas_loaded = true;
            return;
        };

        let Some(dir_bytes) = load_resource_bytes(cx, dir_ref) else {
            return;
        };
        let Some(react_bytes) = load_resource_bytes(cx, react_ref) else {
            return;
        };
        self.atlas_loaded = true;

        let Ok(mut dir_buf) = decode_image_from_data(&dir_bytes) else {
            return;
        };
        let Ok(react_buf) = decode_image_from_data(&react_bytes) else {
            return;
        };
        if dir_buf.width == 0 || dir_buf.width != react_buf.width {
            return;
        }
        let tile_w = dir_buf.width / ATLAS_COLS as usize;
        let tile_h = dir_buf.height / 3;
        dir_buf.height += react_buf.height;
        dir_buf.data.extend(react_buf.data);
        // Marking as an animation disables cross-tile mip-chain generation so neighboring cells never bleed.
        dir_buf.animation = Some(TextureAnimation {
            width: tile_w,
            height: tile_h,
            num_frames: 18,
            frame_delays: Vec::new(),
        });
        self.atlas = Some(dir_buf.into_new_texture(cx));
    }

    fn aim_toward(&mut self, cx: &Cx, pointer: Vec2d, now: f64) {
        if !self.area.is_valid(cx) {
            return;
        }
        let rect = self.area.clipped_rect(cx);
        if rect.size.x <= 1.0 || rect.size.y <= 1.0 {
            return;
        }
        self.last_pointer_at = now;
        let center_x = rect.pos.x + rect.size.x * 0.5;
        let center_y = rect.pos.y + rect.size.y * 0.44;
        let dx = pointer.x - center_x;
        let dy = pointer.y - center_y;
        let dist = dx.hypot(dy);
        if dist < DEAD_ZONE_PX {
            self.current_sector = None;
            self.target_cell = 4; // center
            self.target_aim = vec2(0.0, 0.0);
            return;
        }

        let norm_x = (dx / (rect.size.x * 0.9)).clamp(-1.0, 1.0) as f32;
        let norm_y = (dy / (rect.size.y * 0.9)).clamp(-1.0, 1.0) as f32;
        self.target_aim = vec2(norm_x, norm_y);
        if self.kicks_mode {
            self.current_sector = None;
            self.target_cell = 4;
            return;
        }

        let angle = dy.atan2(dx);
        let sector_span = TAU / SECTOR_CELLS.len() as f64;
        if let Some(prev) = self.current_sector {
            let diff = wrap_angle(angle - prev as f64 * sector_span).abs();
            if diff < sector_span * 0.5 + HYSTERESIS_RAD {
                return;
            }
        }
        let sector = (angle / sector_span)
            .round()
            .rem_euclid(SECTOR_CELLS.len() as f64) as usize;
        self.current_sector = Some(sector);
        self.target_cell = SECTOR_CELLS[sector];
    }

    fn step_animation(&mut self, now: f64) {
        let dt = self
            .last_time
            .map(|prev| (now - prev).clamp(0.0, 0.05))
            .unwrap_or(1.0 / 60.0) as f32;
        self.last_time = Some(now);
        self.anim_time += f64::from(dt);

        if !self.cell_initialized {
            self.cell_initialized = true;
            self.target_cell = 4;
            let start = vec2(1.0, 1.0);
            self.target_rendered_cell = start;
            self.blend_from_cell = start;
            self.cell_blend_progress = 1.0;
        }
        if self.next_blink_at == 0.0 {
            self.next_blink_at = now + 2.8;
            self.last_pointer_at = now;
            self.next_glance_at = now + 2.2;
        }

        // Advance active boop reaction phases.
        if let Some(payoff) = self.payoff_reaction {
            if now >= self.payoff_at {
                self.active_reaction = Some(payoff);
                self.payoff_reaction = None;
            }
        }
        if self.active_reaction.is_some() && now >= self.reaction_until {
            self.active_reaction = None;
        }

        // Natural autonomous blink cadence.
        if self.active_reaction.is_none() && now >= self.next_blink_at {
            self.blink_until = now + 0.13;
            if self.double_blink_at <= 0.0 && (self.glance_step % 3 == 1) {
                self.double_blink_at = now + 0.24;
            } else {
                self.double_blink_at = 0.0;
            }
            let jitter = ((self.anim_time * 17.3).sin().abs()) * 1.8;
            self.next_blink_at = if self.double_blink_at > 0.0 {
                self.double_blink_at
            } else {
                now + 3.1 + jitter
            };
        }

        // Curious autonomous gaze + drowsy rest when user is not actively touching.
        let idle_for = now - self.last_pointer_at;
        if self.kicks_mode {
            self.current_sector = None;
            self.target_cell = 4;
            if idle_for > 1.8 && self.active_reaction.is_none() {
                self.target_aim = vec2(0.0, 0.0);
            }
        } else if idle_for > 1.8 && now >= self.next_glance_at && self.active_reaction.is_none() {
            const IDLE_PATTERN: [Option<usize>; 8] = [
                Some(5), // up-left
                None,    // center
                Some(0), // right
                Some(1), // down-right
                None,    // center
                Some(4), // left
                Some(7), // up-right
                None,    // center
            ];
            let step = IDLE_PATTERN[self.glance_step % IDLE_PATTERN.len()];
            self.glance_step = self.glance_step.wrapping_add(1);
            match step {
                Some(sector) => {
                    self.current_sector = Some(sector);
                    self.target_cell = SECTOR_CELLS[sector];
                    let (vx, vy) = SECTOR_VECTORS[sector];
                    self.target_aim = vec2(vx * 0.55, vy * 0.45);
                }
                None => {
                    self.current_sector = None;
                    self.target_cell = 4;
                    self.target_aim = vec2(0.0, 0.0);
                }
            }
            let pause = 2.0 + ((self.anim_time * 7.1).sin().abs()) * 1.5;
            self.next_glance_at = now + pause;

            // Gentle sleepy yawn every ~14s of stillness.
            if idle_for > 14.0 && self.glance_step.is_multiple_of(4) {
                self.active_reaction = Some(REACTION_SLEEPY);
                self.reaction_until = now + 2.2;
            }
        }

        // Smooth critically damped spring toward target look aim + secondary head-lag spring.
        let body_spring = Spring {
            stiffness: 135.0,
            damping: 17.0,
            mass: 1.0,
        };
        (self.aim.x, self.aim_vel.x) =
            body_spring.step(self.aim.x, self.aim_vel.x, self.target_aim.x, dt);
        (self.aim.y, self.aim_vel.y) =
            body_spring.step(self.aim.y, self.aim_vel.y, self.target_aim.y, dt);
        let head_spring = Spring {
            stiffness: 88.0,
            damping: 12.5,
            mass: 0.9,
        };
        (self.head_lag_pos, self.head_lag_vel) =
            head_spring.step(self.head_lag_pos, self.head_lag_vel, self.aim.x, dt);

        // Ambient breathing + weight sway.
        let t = self.anim_time as f32;
        let breath = (t * 2.15).sin();
        let sway = (t * 1.12).sin();
        let mut sx = 1.0 - 0.016 * breath;
        let mut sy = 1.0 + 0.022 * breath;
        let mut off_x = 0.012 * sway + self.aim.x * 0.020;
        let mut off_y = -0.007 * breath + self.aim.y * 0.012;
        let mut tilt = 0.024 * sway + self.aim.x * 0.095;
        let mut bend = self.aim.x * 0.042 + self.aim_vel.x * 0.018;
        let mut shadow_scale = 1.0 - 0.04 * breath;
        let mut glow = 0.0_f32;
        if self.kicks_mode {
            let beat = (t * 4.2).sin();
            let groove = (t * 2.1).sin();
            let step_bounce = (t * 8.4).sin().max(0.0);
            sx *= 1.0 + beat * 0.036;
            sy *= 1.0 - beat * 0.032;
            off_x += groove * 0.024 + self.aim.x * 0.018;
            off_y += -step_bounce * 0.028;
            tilt += groove * 0.068 + self.aim.x * 0.135;
            bend += groove * 0.042 + self.aim.x * 0.065;
            shadow_scale *= 1.0 - step_bounce * 0.12;
            glow = 0.30 + 0.18 * (0.5 + 0.5 * (t * 4.2).sin()) + (self.aim.x.abs() * 0.24);
        }

        // Multi-stage volume-preserving squash & stretch on boop.
        if let Some(started) = self.boop_started {
            let elapsed = (now - started).max(0.0) as f32;
            if elapsed < 0.56 {
                let u = elapsed / 0.56;
                let (bsx, bsy, bjump, btilt) = boop_squash_curve(u);
                let dir_sign = if self.boop_count.is_multiple_of(2) {
                    1.0
                } else {
                    -1.0
                };
                sx *= bsx;
                sy *= bsy;
                off_y += bjump;
                tilt += btilt * dir_sign;
                bend += btilt * dir_sign * 0.35;
                shadow_scale *= (1.0 + bjump * 4.5).clamp(0.68, 1.15);
            } else {
                self.boop_started = None;
            }
        }

        // Dizzy head wobble override on rapid boops.
        if now < self.dizzy_until {
            let rem = ((self.dizzy_until - now) / DIZZY_DURATION_SECS).clamp(0.0, 1.0) as f32;
            let wobble = (t * 17.5).sin() * 0.14 * rem;
            tilt += wobble;
            off_x += (t * 17.5).cos() * 0.016 * rem;
            bend += wobble * 0.45;
            glow = glow.max(0.42 * rem);
        } else if self.active_reaction.is_some() && now < self.reaction_until {
            let rem = ((self.reaction_until - now) / BOOP_DURATION_SECS).clamp(0.0, 1.0) as f32;
            glow = glow.max(0.36 * (1.0 - (1.0 - rem) * (1.0 - rem)));
        }

        // Resolve active atlas cell (rows 0..2 = directions, rows 3..5 = reactions).
        let (cell_idx, row_base) = if let Some(reaction) = self.active_reaction {
            (reaction.min(8), 3.0_f32)
        } else if now < self.blink_until {
            (REACTION_BLINK, 3.0_f32)
        } else {
            (self.target_cell.min(8), 0.0_f32)
        };
        let col = (cell_idx % 3) as f32;
        let row = row_base + (cell_idx / 3) as f32;
        let next_cell = vec2(col, row);
        if next_cell != self.target_rendered_cell {
            self.blend_from_cell = self.target_rendered_cell;
            self.target_rendered_cell = next_cell;
            self.cell_blend_progress = 0.0;
        }
        let blend_secs = if self.kicks_mode { 0.045 } else { 0.16 };
        self.cell_blend_progress = (self.cell_blend_progress + dt / blend_secs).min(1.0);
        let smooth_blend = smoothstep01(self.cell_blend_progress);

        self.draw_bg.cell = next_cell;
        self.draw_bg.prev_cell = self.blend_from_cell;
        self.draw_bg.cell_blend = smooth_blend;
        self.draw_bg.anim_scale = vec2(sx, sy);
        self.draw_bg.anim_offset = vec2(off_x, off_y);
        self.draw_bg.anim_tilt = tilt;
        self.draw_bg.anim_bend = bend;
        self.draw_bg.anim_pitch = self.aim.y;
        self.draw_bg.head_lag = (self.aim.x - self.head_lag_pos) * 0.28 + self.head_lag_pos * 0.035;
        self.draw_bg.shadow_scale = shadow_scale;
        self.draw_bg.glow_strength = glow;
        self.draw_bg.kicks_mode = if self.kicks_mode { 1.0 } else { 0.0 };
        self.draw_bg.accent_color = self.accent;
    }
}

impl Widget for LiveMascotWidget {
    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::Button;
        let label = if self.kicks_mode {
            "Kaiyo mascot, tap to react"
        } else {
            "HOPE mascot, tap to react"
        };
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, label);
        node.actions
            .insert(makepad_widgets::makepad_platform::a11y_tree::Actions::PRESS);
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &makepad_widgets::makepad_platform::a11y_tree::ActionRequest,
        _scope: &mut Scope,
    ) -> makepad_widgets::makepad_platform::a11y_tree::ActionResult {
        if action
            .action
            .contains(makepad_widgets::makepad_platform::a11y_tree::Actions::PRESS)
        {
            let (count, dizzy) = self.trigger_boop(cx);
            cx.widget_action(self.widget_uid(), LiveMascotAction::Booped { count, dizzy });
            makepad_widgets::makepad_platform::a11y_tree::ActionResult::Handled
        } else {
            makepad_widgets::makepad_platform::a11y_tree::ActionResult::Unhandled
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        let now = Cx::monotonic_now();
        match event {
            Event::TouchUpdate(e) => {
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start => {
                            self.pointer_starts.insert(touch.uid, touch.abs);
                            self.aim_toward(cx, touch.abs, now);
                        }
                        TouchState::Move => {
                            self.aim_toward(cx, touch.abs, now);
                        }
                        TouchState::Stop => {
                            if let Some(start) = self.pointer_starts.remove(&touch.uid) {
                                let delta = touch.abs - start;
                                if delta.x * delta.x + delta.y * delta.y < 144.0
                                    && self.area.is_valid(cx)
                                    && self.area.clipped_rect(cx).contains(touch.abs)
                                {
                                    let (count, dizzy) = self.trigger_boop(cx);
                                    cx.widget_action(
                                        self.widget_uid(),
                                        LiveMascotAction::Booped { count, dizzy },
                                    );
                                }
                            }
                        }
                        TouchState::Cancel => {
                            self.pointer_starts.remove(&touch.uid);
                        }
                        TouchState::Stable => {}
                    }
                }
            }
            Event::MouseDown(e) if e.button.is_primary() => {
                self.pointer_starts.insert(MOUSE_POINTER_ID, e.abs);
                self.aim_toward(cx, e.abs, now);
            }
            Event::MouseMove(e) => {
                self.aim_toward(cx, e.abs, now);
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                if let Some(start) = self.pointer_starts.remove(&MOUSE_POINTER_ID) {
                    let delta = e.abs - start;
                    if delta.x * delta.x + delta.y * delta.y < 144.0
                        && self.area.is_valid(cx)
                        && self.area.clipped_rect(cx).contains(e.abs)
                    {
                        let (count, dizzy) = self.trigger_boop(cx);
                        cx.widget_action(
                            self.widget_uid(),
                            LiveMascotAction::Booped { count, dizzy },
                        );
                    }
                }
            }
            _ => {}
        }

        if self.next_frame.is_event(event).is_some() {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 4.0 && rect.size.y > 4.0
            };
            let loop_bit = if self.kicks_mode {
                crate::perf::LOOP_KICKS_3D
            } else {
                crate::perf::LOOP_HERO_MASCOT
            };
            if self.active && visible && !self.reduced_motion {
                let interactive = self.boop_started.is_some() || now < self.dizzy_until;
                if !interactive && crate::kicks_fx::is_ambient_paused(now) {
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(loop_bit, false);
                    return;
                }
                if !interactive
                    && self
                        .last_time
                        .is_some_and(|prev| now - prev < crate::kicks_fx::AMBIENT_MIN_FRAME_SECS)
                {
                    self.next_frame = cx.new_next_frame();
                    return;
                }
                crate::perf::set_loop_active(loop_bit, true);
                self.step_animation(now);
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
                crate::perf::set_loop_active(loop_bit, false);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        self.ensure_atlas(cx);
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        if let Some(atlas) = &self.atlas {
            self.draw_bg.draw_vars.set_texture(0, atlas);
        } else {
            self.draw_bg.draw_vars.empty_texture(0);
        }
        self.draw_bg.accent_color = self.accent;
        self.draw_bg.kicks_mode = if self.kicks_mode { 1.0 } else { 0.0 };
        if self.draw_bg.anim_scale.x <= 0.0 {
            self.draw_bg.anim_scale = vec2(1.0, 1.0);
        }
        if self.draw_bg.shadow_scale <= 0.0 {
            self.draw_bg.shadow_scale = 1.0;
        }
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

pub(crate) fn resume_if_active(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut mascot) = widget.borrow_mut::<LiveMascotWidget>() {
        if mascot.active && !mascot.reduced_motion && mascot.next_frame.0 == 0 {
            mascot.last_time = None;
            mascot.next_frame = cx.new_next_frame();
        }
    } else {
        crate::kicks_3d::resume_if_active(cx, widget);
    }
}

pub(crate) fn set_active_with_motion(
    cx: &mut Cx,
    widget: &WidgetRef,
    active: bool,
    reduced_motion: bool,
) {
    if let Some(mut mascot) = widget.borrow_mut::<LiveMascotWidget>() {
        mascot.set_active_with_motion(cx, active, reduced_motion);
    } else {
        crate::kicks_3d::set_active_with_motion(cx, widget, active, reduced_motion);
    }
}

pub(crate) fn trigger_boop(cx: &mut Cx, widget: &WidgetRef) -> Option<(u32, bool)> {
    widget
        .borrow_mut::<LiveMascotWidget>()
        .map(|mut mascot| mascot.trigger_boop(cx))
        .or_else(|| crate::kicks_3d::trigger_boop(cx, widget))
}

pub(crate) fn booped_action(widget: &WidgetRef, actions: &Actions) -> Option<(u32, bool)> {
    if let Some(item) = actions.find_widget_action(widget.widget_uid()) {
        if let LiveMascotAction::Booped { count, dizzy } = item.cast() {
            return Some((count, dizzy));
        }
    }
    None
}

fn load_resource_bytes(cx: &mut Cx, handle_ref: &ScriptHandleRef) -> Option<Rc<Vec<u8>>> {
    let handle = handle_ref.as_handle();
    let heap_key = handle_ref.heap_key();
    if let Some(data) = cx.get_resource(heap_key, handle) {
        return Some(data);
    }
    cx.load_script_resource(heap_key, handle);
    cx.get_resource(heap_key, handle)
}

fn wrap_angle(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smoothstep01(t: f32) -> f32 {
    let c = t.clamp(0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

/// Multi-stage squash-and-stretch curve `(scale_x, scale_y, jump_y, tilt_rad)`.
fn boop_squash_curve(u: f32) -> (f32, f32, f32, f32) {
    if u < 0.16 {
        let p = smoothstep01(u / 0.16);
        (
            lerp(1.0, 1.13, p),
            lerp(1.0, 0.85, p),
            lerp(0.0, 0.008, p),
            lerp(0.0, -0.04, p),
        )
    } else if u < 0.42 {
        let p = smoothstep01((u - 0.16) / 0.26);
        (
            lerp(1.13, 0.93, p),
            lerp(0.85, 1.10, p),
            lerp(0.008, -0.068, p),
            lerp(-0.04, 0.09, p),
        )
    } else if u < 0.70 {
        let p = smoothstep01((u - 0.42) / 0.28);
        (
            lerp(0.93, 1.05, p),
            lerp(1.10, 0.95, p),
            lerp(-0.068, 0.005, p),
            lerp(0.09, -0.04, p),
        )
    } else {
        let p = smoothstep01((u - 0.70) / 0.30);
        (
            lerp(1.05, 1.0, p),
            lerp(0.95, 1.0, p),
            lerp(0.005, 0.0, p),
            lerp(-0.04, 0.0, p),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::boop_squash_curve;
    use fsociety_fx::Spring;

    #[test]
    fn squash_and_stretch_returns_to_neutral_rest_pose() {
        let (sx, sy, jump, tilt) = boop_squash_curve(1.0);
        assert!((sx - 1.0).abs() < 1e-5);
        assert!((sy - 1.0).abs() < 1e-5);
        assert!(jump.abs() < 1e-5);
        assert!(tilt.abs() < 1e-5);
    }

    #[test]
    fn squash_phase_compresses_vertically_before_hop() {
        let (sx, sy, _, _) = boop_squash_curve(0.16);
        assert!(sx > 1.05);
        assert!(sy < 0.92);

        let (hop_sx, hop_sy, jump, _) = boop_squash_curve(0.42);
        assert!(hop_sx < 1.0);
        assert!(hop_sy > 1.05);
        assert!(jump < -0.03);
    }

    #[test]
    fn head_lag_spring_converges_cleanly() {
        let spring = Spring {
            stiffness: 88.0,
            damping: 12.5,
            mass: 0.9,
        };
        let (mut pos, mut vel) = (0.0, 0.0);
        for _ in 0..120 {
            (pos, vel) = spring.step(pos, vel, 1.0, 1.0 / 60.0);
        }
        assert!((pos - 1.0).abs() < 0.02);
        assert!(vel.abs() < 0.05);
    }
}
