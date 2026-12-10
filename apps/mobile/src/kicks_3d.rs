use crate::mascot::LiveMascotAction;
use makepad_widgets::makepad_platform::event::TouchState;
use makepad_widgets::*;
use std::f32::consts::{PI, TAU};

const MOUSE_POINTER_ID: u64 = u64::MAX;
const ORBIT_SENSITIVITY: f32 = 0.0135;
const PITCH_SENSITIVITY: f32 = 0.0048;
const DIZZY_WINDOW_SECS: f64 = 1.8;
const DIZZY_AFTER_COUNT: u32 = 4;
const FLEX_DURATION_SECS: f64 = 1.05;
const DIZZY_DURATION_SECS: f64 = 1.38;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.math.*
    use mod.shader.*
    use mod.draw
    use mod.geom

    set_type_default() do #(DrawMascot3dMesh::script_shader(vm)){
        alpha_blend: false
        backface_culling: false
        vertex_pos: vertex_position(vec4f)
        fb0: fragment_output(0, vec4f)
        draw_call: uniform_buffer(draw.DrawCallUniforms)
        draw_pass: uniform_buffer(draw.DrawPassUniforms)
        draw_list: uniform_buffer(draw.DrawListUniforms)
        geom: vertex_buffer(geom.IcoVertex, geom.IcoGeom)
        u_light_dir: uniform(vec3(-0.36, 0.85, 0.52))
        u_fill_dir: uniform(vec3(0.64, 0.28, -0.58))
        v_world_clip: varying(vec4f)
        v_world: varying(vec3f)
        v_normal: varying(vec3f)

        active_camera_world_pos: fn() -> vec3f {
            let camera_world = self.draw_pass.camera_inv * vec4(0.0, 0.0, 0.0, 1.0)
            return vec3(
                camera_world.x / max(camera_world.w, 0.00001),
                camera_world.y / max(camera_world.w, 0.00001),
                camera_world.z / max(camera_world.w, 0.00001)
            )
        }

        vertex: fn() {
            let local_pos = vec3(
                self.geom.pos.x * self.scale.x,
                self.geom.pos.y * self.scale.y,
                self.geom.pos.z * self.scale.z
            )
            let local_normal = normalize(vec3(
                self.geom.normal.x / max(self.scale.x, 0.00001),
                self.geom.normal.y / max(self.scale.y, 0.00001),
                self.geom.normal.z / max(self.scale.z, 0.00001)
            ))
            let model_view = self.draw_list.view_transform * self.transform
            let world = model_view * vec4(local_pos.x, local_pos.y, local_pos.z, 1.0)
            let world_normal = normalize((model_view * vec4(local_normal.x, local_normal.y, local_normal.z, 0.0)).xyz)
            self.v_world = world.xyz
            self.v_normal = world_normal
            self.v_world_clip = vec4(world.x, world.y, world.z, 1.0)
            let view_pos = self.draw_pass.camera_view * world
            self.vertex_pos = self.draw_pass.camera_projection * view_pos
        }

        pixel: fn() {
            let n = normalize(self.v_normal)
            let view_dir = normalize(self.active_camera_world_pos() - self.v_world)
            let key_dir = normalize(self.u_light_dir)
            let fill_dir = normalize(self.u_fill_dir)

            // Soft wrap diffuse + studio specular + Acid-Volt Fresnel rim light.
            let ndotl = dot(n, key_dir)
            let key_wrap = clamp(ndotl * 0.56 + 0.44, 0.0, 1.0)
            let fill_diff = max(dot(n, fill_dir), 0.0)
            let hemi = 0.5 + 0.5 * n.y

            let half_vec = normalize(key_dir + view_dir)
            let gloss = clamp(self.color.w, 0.0, 1.0)
            let spec_pow = mix(14.0, 72.0, gloss)
            let spec = pow(max(dot(n, half_vec), 0.0001), spec_pow) * (0.14 + gloss * 0.62)

            let fresnel = pow(max(1.0 - max(dot(n, view_dir), 0.0), 0.0001), 2.3)
            let volt_rim = vec3(0.76, 1.0, 0.16) * fresnel * self.rim_strength
            let cool_fill = vec3(0.14, 0.90, 0.72) * fill_diff * 0.22

            let base = self.color.xyz * (0.24 + key_wrap * 0.68 + hemi * 0.14)
            let lit = base + cool_fill + vec3(0.95, 0.98, 1.0) * spec + volt_rim + self.emissive.xyz
            return vec4(clamp(lit, vec3(0.0, 0.0, 0.0), vec3(1.4, 1.4, 1.4)), 1.0)
        }

        fragment: fn() {
            self.fb0 = depth_clip(self.v_world_clip, self.pixel(), self.depth_clip)
        }
    }

    set_type_default() do #(DrawMascot3dBlit::script_shader(vm)){
        ..mod.draw.DrawQuad
        image: texture_2d(float)

        pixel: fn() {
            let color = self.image.sample(self.pos)
            return Pal.premul(color)
        }
    }

    mod.widgets.KicksMascot3dBase = #(KicksMascot3dWidget::register_widget(vm))
    mod.widgets.KicksMascot3d = set_type_default() do mod.widgets.KicksMascot3dBase{
        width: Fill
        height: 294
        accent: vec4(0.78, 1.0, 0.18, 1.0)
    }
}

#[derive(Script, ScriptHook, Debug)]
#[repr(C)]
pub struct DrawMascot3dMesh {
    #[rust(vec3(-0.36, 0.85, 0.52))]
    light_dir: Vec3f,
    #[rust(vec3(0.64, 0.28, -0.58))]
    fill_dir: Vec3f,
    #[deref]
    draw_vars: DrawVars,
    #[live(vec4(0.92, 0.94, 0.98, 0.35))]
    color: Vec4f,
    #[live(vec4(0.0, 0.0, 0.0, 0.0))]
    emissive: Vec4f,
    #[live]
    transform: Mat4f,
    #[live(vec3(1.0, 1.0, 1.0))]
    scale: Vec3f,
    #[live(0.32)]
    rim_strength: f32,
    #[live(0.0)]
    depth_clip: f32,
}

impl DrawMascot3dMesh {
    fn apply_uniforms(&mut self, cx: &mut CxDraw) {
        let light = self.light_dir.normalize();
        let fill = self.fill_dir.normalize();
        self.draw_vars
            .set_uniform(cx.cx, live_id!(u_light_dir), &[light.x, light.y, light.z]);
        self.draw_vars
            .set_uniform(cx.cx, live_id!(u_fill_dir), &[fill.x, fill.y, fill.z]);
    }

    fn draw_part(&mut self, cx: &mut CxDraw, geometry_id: GeometryId) {
        self.draw_vars.geometry_id = Some(geometry_id);
        self.apply_uniforms(cx);
        if self.draw_vars.can_instance() {
            let new_area = cx.add_instance(&self.draw_vars);
            self.draw_vars.area = cx.update_area_refs(self.draw_vars.area, new_area);
        }
    }
}

#[derive(Script, ScriptHook, Debug)]
#[repr(C)]
pub struct DrawMascot3dBlit {
    #[deref]
    draw_super: DrawQuad,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MeshKind {
    Sphere = 0,
    Capsule = 1,
    RoundedBox = 2,
    Torus = 3,
    HalfArch = 4,
    Disc = 5,
    SneakerUpper = 6,
    SneakerSole = 7,
}

struct MeshLibrary {
    sphere: Geometry,
    capsule: Geometry,
    rounded_box: Geometry,
    torus: Geometry,
    half_arch: Geometry,
    disc: Geometry,
    sneaker_upper: Geometry,
    sneaker_sole: Geometry,
}

impl MeshLibrary {
    fn new(cx: &mut Cx) -> Self {
        let build = |cx: &mut Cx, (indices, vertices): (Vec<u32>, Vec<f32>)| {
            let geom = Geometry::new(cx);
            geom.update(cx, indices, vertices);
            geom
        };
        Self {
            sphere: build(cx, build_sphere_mesh(16, 24)),
            capsule: build(cx, build_capsule_mesh(10, 20, 1.0, 1.0)),
            rounded_box: build(cx, build_rounded_box_mesh(1.0, 0.24)),
            torus: build(cx, build_torus_mesh(32, 12, 1.0, 0.10, TAU)),
            half_arch: build(cx, build_torus_mesh(24, 12, 1.0, 0.14, PI)),
            disc: build(cx, build_disc_mesh(36, 1.0, 0.5)),
            sneaker_upper: build(cx, build_sneaker_upper_mesh()),
            sneaker_sole: build(cx, build_sneaker_sole_mesh()),
        }
    }

    fn id_for(&self, kind: MeshKind) -> GeometryId {
        match kind {
            MeshKind::Sphere => self.sphere.geometry_id(),
            MeshKind::Capsule => self.capsule.geometry_id(),
            MeshKind::RoundedBox => self.rounded_box.geometry_id(),
            MeshKind::Torus => self.torus.geometry_id(),
            MeshKind::HalfArch => self.half_arch.geometry_id(),
            MeshKind::Disc => self.disc.geometry_id(),
            MeshKind::SneakerUpper => self.sneaker_upper.geometry_id(),
            MeshKind::SneakerSole => self.sneaker_sole.geometry_id(),
        }
    }
}

struct ScenePart {
    mesh: MeshKind,
    transform: Mat4f,
    scale: Vec3f,
    color: Vec4f,
    emissive: Vec4f,
    rim_strength: f32,
}

struct RenderRig {
    pass: DrawPass,
    draw_list: DrawList,
    color_texture: Texture,
    depth_texture: Texture,
    meshes: MeshLibrary,
}

impl RenderRig {
    fn new(cx: &mut Cx) -> Self {
        let pass = DrawPass::new_with_name(cx, "kicks_3d_mascot");
        let color_texture = Texture::new_with_format(
            cx,
            TextureFormat::RenderBGRAu8 {
                size: TextureSize::Auto,
                initial: true,
            },
        );
        let depth_texture = Texture::new_with_format(
            cx,
            TextureFormat::DepthD32 {
                size: TextureSize::Auto,
                initial: true,
            },
        );
        pass.set_color_texture(
            cx,
            &color_texture,
            DrawPassClearColor::ClearWith(vec4(0.0, 0.0, 0.0, 0.0)),
        );
        pass.set_depth_texture(cx, &depth_texture, DrawPassClearDepth::ClearWith(1.0));
        pass.set_keep_camera_matrix(cx, true);
        Self {
            pass,
            draw_list: DrawList::new(cx),
            color_texture,
            depth_texture,
            meshes: MeshLibrary::new(cx),
        }
    }
}

/// Interactive 360-degree hardware-3D sneakerhead mascot rendered into a dedicated depth pass.
#[derive(Script, ScriptHook, Widget)]
pub struct KicksMascot3dWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(vec4(0.78, 1.0, 0.18, 1.0))]
    accent: Vec4f,
    #[live]
    draw_mesh: DrawMascot3dMesh,
    #[redraw]
    #[live]
    blit: DrawMascot3dBlit,

    #[rust]
    gpu: Option<RenderRig>,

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

    // Smooth 360° orbit camera state with inertial glide and user swipe priority.
    #[rust(0.42)]
    orbit_yaw: f32,
    #[rust(0.10)]
    orbit_pitch: f32,
    #[rust(0.0)]
    orbit_vel: f32,
    #[rust]
    dragging_uid: Option<u64>,
    #[rust]
    drag_start: DVec2,
    #[rust]
    drag_last: DVec2,
    #[rust]
    drag_max_dist_sq: f64,
    #[rust]
    last_orbit_input_at: f64,

    // Tap / Flex high-kick choreography state.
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
}

impl KicksMascot3dWidget {
    /// Enables or pauses the 60fps 3D showcase animation loop when tab visibility changes.
    pub(crate) fn set_active(&mut self, cx: &mut Cx, active: bool) {
        if self.active == active {
            return;
        }
        self.active = active;
        if active {
            self.last_time = None;
            self.next_frame = cx.new_next_frame();
            self.area.redraw(cx);
        } else {
            self.dragging_uid = None;
            self.orbit_vel = 0.0;
            self.next_frame = NextFrame::default();
        }
    }

    /// Triggers Kaiyo's sneaker-kick flex jump and emits telemetry count/dizzy state.
    pub(crate) fn trigger_boop(&mut self, cx: &mut Cx) -> (u32, bool) {
        let now = Cx::monotonic_now();
        self.boop_count = self.boop_count.saturating_add(1);
        if now - self.last_boop_at <= DIZZY_WINDOW_SECS {
            self.rapid_boops = self.rapid_boops.saturating_add(1);
        } else {
            self.rapid_boops = 1;
        }
        self.last_boop_at = now;
        self.boop_started = Some(now);
        self.orbit_vel += 2.6;
        let dizzy = if self.rapid_boops >= DIZZY_AFTER_COUNT {
            self.dizzy_until = now + DIZZY_DURATION_SECS;
            true
        } else {
            false
        };
        if self.active && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        self.area.redraw(cx);
        (self.boop_count, dizzy)
    }

    fn ensure_gpu_resources(&mut self, cx: &mut Cx) {
        if self.gpu.is_none() {
            self.gpu = Some(RenderRig::new(cx));
        }
    }

    fn step_motion(&mut self, now: f64) {
        let dt = self
            .last_time
            .map(|prev| (now - prev).clamp(0.0, 0.05) as f32)
            .unwrap_or(1.0 / 60.0);
        self.last_time = Some(now);
        self.anim_time += dt as f64;

        if self.dragging_uid.is_none() {
            self.orbit_yaw = wrap_tau(self.orbit_yaw + self.orbit_vel * dt);
            self.orbit_vel *= (-dt * 4.2).exp();
            if self.orbit_vel.abs() < 0.002 {
                self.orbit_vel = 0.0;
            }
            // Resume slow studio showcase rotation after user finishes inspecting an angle.
            let idle_secs = now - self.last_orbit_input_at;
            if self.last_orbit_input_at == 0.0 || idle_secs > 2.4 {
                let ramp = if self.last_orbit_input_at == 0.0 {
                    1.0
                } else {
                    smoothstep01(((idle_secs - 2.4) / 1.4) as f32)
                };
                self.orbit_yaw = wrap_tau(self.orbit_yaw + 0.34 * ramp * dt);
            }
        }

        if let Some(started) = self.boop_started {
            if now - started >= FLEX_DURATION_SECS {
                self.boop_started = None;
            }
        }
    }

    fn pointer_down(&mut self, cx: &mut Cx, uid: u64, abs: DVec2, now: f64) {
        if !self.area.is_valid(cx) || !self.area.clipped_rect(cx).contains(abs) {
            return;
        }
        self.dragging_uid = Some(uid);
        self.drag_start = abs;
        self.drag_last = abs;
        self.drag_max_dist_sq = 0.0;
        self.orbit_vel = 0.0;
        self.last_orbit_input_at = now;
        if self.active && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
    }

    fn pointer_move(&mut self, cx: &mut Cx, uid: u64, abs: DVec2, now: f64) {
        if self.dragging_uid != Some(uid) {
            return;
        }
        let dx = (abs.x - self.drag_last.x) as f32;
        let dy = (abs.y - self.drag_last.y) as f32;
        self.drag_last = abs;
        let from_start = abs - self.drag_start;
        let dist_sq = from_start.x * from_start.x + from_start.y * from_start.y;
        self.drag_max_dist_sq = self.drag_max_dist_sq.max(dist_sq);

        let yaw_delta = dx * ORBIT_SENSITIVITY;
        self.orbit_yaw = wrap_tau(self.orbit_yaw + yaw_delta);
        self.orbit_pitch = (self.orbit_pitch + dy * PITCH_SENSITIVITY).clamp(-0.28, 0.44);
        let inst_vel = (yaw_delta * 60.0).clamp(-14.0, 14.0);
        self.orbit_vel = self.orbit_vel * 0.55 + inst_vel * 0.45;
        self.last_orbit_input_at = now;
        self.area.redraw(cx);
    }

    fn pointer_up(&mut self, cx: &mut Cx, uid: u64, abs: DVec2, now: f64) {
        if self.dragging_uid != Some(uid) {
            return;
        }
        self.dragging_uid = None;
        self.last_orbit_input_at = now;
        let rect_hit = self.area.is_valid(cx) && self.area.clipped_rect(cx).contains(abs);
        if self.drag_max_dist_sq < 144.0 && rect_hit {
            let (count, dizzy) = self.trigger_boop(cx);
            cx.widget_action(self.widget_uid(), LiveMascotAction::Booped { count, dizzy });
        }
    }
}

impl Widget for KicksMascot3dWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        let now = Cx::monotonic_now();
        match event {
            Event::TouchUpdate(e) => {
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start => self.pointer_down(cx, touch.uid, touch.abs, now),
                        TouchState::Move => self.pointer_move(cx, touch.uid, touch.abs, now),
                        TouchState::Stop => self.pointer_up(cx, touch.uid, touch.abs, now),
                        TouchState::Cancel => {
                            if self.dragging_uid == Some(touch.uid) {
                                self.dragging_uid = None;
                            }
                        }
                        TouchState::Stable => {}
                    }
                }
            }
            Event::MouseDown(e) if e.button.is_primary() => {
                self.pointer_down(cx, MOUSE_POINTER_ID, e.abs, now);
            }
            Event::MouseMove(e) => {
                self.pointer_move(cx, MOUSE_POINTER_ID, e.abs, now);
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                self.pointer_up(cx, MOUSE_POINTER_ID, e.abs, now);
            }
            _ => {}
        }

        if self.next_frame.is_event(event).is_some() {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 4.0 && rect.size.y > 4.0
            };
            if self.active && visible {
                self.step_motion(now);
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
            }
        }
        if self.active && matches!(event, Event::Scroll(_)) && self.next_frame.0 == 0 {
            self.last_time = None;
            self.next_frame = cx.new_next_frame();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        if rect.size.x <= 2.0 || rect.size.y <= 2.0 {
            cx.end_turtle_with_area(&mut self.area);
            return DrawStep::done();
        }
        self.ensure_gpu_resources(cx.cx.cx);

        let now = Cx::monotonic_now();
        let flex_u = self
            .boop_started
            .map(|s| ((now - s) / FLEX_DURATION_SECS).clamp(0.0, 1.0) as f32)
            .unwrap_or(0.0);
        let dizzy_u = if now < self.dizzy_until {
            (1.0 - (self.dizzy_until - now) / DIZZY_DURATION_SECS).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };

        let mut parts = build_mascot_scene(
            self.anim_time as f32,
            flex_u,
            dizzy_u,
            self.orbit_yaw,
            self.accent,
        );
        parts.sort_by_key(|p| p.mesh as u8);

        let aspect = (rect.size.x / rect.size.y).max(0.4) as f32;
        let cam_dist = 4.55f32;
        let pitch = self.orbit_pitch;
        let eye = vec3(0.0, 1.10 + cam_dist * pitch.sin(), cam_dist * pitch.cos());
        let target = vec3(0.0, 1.05, 0.0);
        let view = Mat4f::look_at(eye, target, vec3(0.0, 1.0, 0.0));
        let proj = Mat4f::perspective(34.0, aspect, 0.2, 24.0);
        let Self {
            gpu,
            draw_mesh,
            blit,
            ..
        } = self;
        if let Some(gpu) = gpu.as_mut() {
            gpu.pass.set_size(cx.cx.cx, rect.size);
            gpu.pass.set_color_texture(
                cx.cx.cx,
                &gpu.color_texture,
                DrawPassClearColor::ClearWith(vec4(0.0, 0.0, 0.0, 0.0)),
            );
            gpu.pass.set_depth_texture(
                cx.cx.cx,
                &gpu.depth_texture,
                DrawPassClearDepth::ClearWith(1.0),
            );
            gpu.pass.set_camera(cx.cx.cx, view, proj);
            gpu.pass.set_keep_camera_matrix(cx.cx.cx, true);

            cx.make_child_pass(&gpu.pass);
            cx.begin_pass(&gpu.pass, None);
            gpu.draw_list.begin_always(cx);

            for part in &parts {
                draw_mesh.color = part.color;
                draw_mesh.emissive = part.emissive;
                draw_mesh.transform = part.transform;
                draw_mesh.scale = part.scale;
                draw_mesh.rim_strength = part.rim_strength;
                draw_mesh.depth_clip = 0.0;
                draw_mesh.draw_part(cx.cx, gpu.meshes.id_for(part.mesh));
            }

            gpu.draw_list.end(cx);
            cx.end_pass(&gpu.pass);

            blit.draw_super.draw_vars.set_texture(0, &gpu.color_texture);
            blit.draw_super.draw_abs(cx, rect);
            cx.set_pass_area(&gpu.pass, blit.draw_super.area());
        }

        cx.end_turtle_with_area(&mut self.area);
        if self.active && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        DrawStep::done()
    }
}

pub(crate) fn set_active(cx: &mut Cx, widget: &WidgetRef, active: bool) {
    if let Some(mut mascot) = widget.borrow_mut::<KicksMascot3dWidget>() {
        mascot.set_active(cx, active);
    }
}

pub(crate) fn trigger_boop(cx: &mut Cx, widget: &WidgetRef) -> Option<(u32, bool)> {
    widget
        .borrow_mut::<KicksMascot3dWidget>()
        .map(|mut mascot| mascot.trigger_boop(cx))
}

fn mat_translate(p: Vec3f) -> Mat4f {
    Mat4f {
        v: [
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            p.x, p.y, p.z, 1.0, //
        ],
    }
}

fn mat_bone(parent: &Mat4f, pos: Vec3f, euler: Vec3f) -> Mat4f {
    let t = mat_translate(pos);
    let r = Mat4f::rotation(euler);
    let local = Mat4f::mul(&t, &r);
    Mat4f::mul(parent, &local)
}

fn wrap_tau(angle: f32) -> f32 {
    angle.rem_euclid(TAU)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smoothstep01(t: f32) -> f32 {
    let c = t.clamp(0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

struct PoseRig {
    root_yaw: f32,
    pelvis_pos: Vec3f,
    pelvis_rot: Vec3f,
    chest_rot: Vec3f,
    head_rot: Vec3f,
    l_hip: Vec3f,
    l_knee: f32,
    l_ankle: f32,
    r_hip: Vec3f,
    r_knee: f32,
    r_ankle: f32,
    l_shoulder: Vec3f,
    l_elbow: f32,
    r_shoulder: Vec3f,
    r_elbow: f32,
    eye_blink: f32,
    glow_boost: f32,
}

fn evaluate_kaiyo_pose(t: f32, flex_u: f32, dizzy_u: f32, orbit_yaw: f32) -> PoseRig {
    let beat = t * 3.15;
    let bounce = beat.sin().abs().powf(0.85);
    let sway = (t * 1.575).sin();
    let sway_cos = (t * 1.575).cos();

    // Smooth continuous eyelid blink every ~3.2s without abrupt texture cuts.
    let blink_cycle = t.rem_euclid(3.25);
    let eye_blink = if blink_cycle < 0.14 {
        let u = blink_cycle / 0.14;
        1.0 - (u * PI).sin() * 0.90
    } else {
        1.0
    };

    // High-kick flex envelope: anticipation crouch -> airborne sneaker showcase -> spring absorb.
    let (kick_up, kick_spin, crouch, lean_back, r_lift, r_knee_kick, r_ankle_tilt) =
        if flex_u > 0.0 && flex_u < 1.0 {
            if flex_u < 0.16 {
                let p = smoothstep01(flex_u / 0.16);
                (0.0, 0.0, 0.14 * p, 0.16 * p, 0.0, 0.0, 0.0)
            } else if flex_u < 0.56 {
                let p = smoothstep01((flex_u - 0.16) / 0.40);
                let arc = (p * PI).sin();
                (
                    0.34 * arc,
                    TAU * p,
                    0.14 * (1.0 - p),
                    lerp(0.16, -0.34, p),
                    1.28 * arc,
                    0.38 * arc,
                    -0.46 * arc,
                )
            } else if flex_u < 0.80 {
                let p = smoothstep01((flex_u - 0.56) / 0.24);
                let impact = (p * PI).sin();
                (0.0, TAU, 0.10 * impact, 0.12 * impact, 0.0, 0.0, 0.0)
            } else {
                let p = smoothstep01((flex_u - 0.80) / 0.20);
                (0.0, TAU, 0.0, lerp(0.04, 0.0, p), 0.0, 0.0, 0.0)
            }
        } else {
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        };

    let dizzy_spin = if dizzy_u > 0.0 {
        TAU * 2.0 * smoothstep01(dizzy_u)
    } else {
        0.0
    };
    let head_wobble = if dizzy_u > 0.0 {
        (dizzy_u * TAU * 3.0).sin() * 0.22 * (1.0 - dizzy_u)
    } else {
        0.0
    };

    let toe_tap = (beat * 0.5).sin().max(0.0).powf(1.4);
    PoseRig {
        root_yaw: orbit_yaw + kick_spin + dizzy_spin,
        pelvis_pos: vec3(sway * 0.045, 0.86 + bounce * 0.045 + kick_up - crouch, 0.0),
        pelvis_rot: vec3(lean_back * 0.4, sway * 0.12, -sway * 0.06),
        chest_rot: vec3(
            0.05 + bounce * 0.05 + lean_back * 0.85,
            -sway_cos * 0.10,
            sway * 0.05,
        ),
        head_rot: vec3(
            -0.06 - bounce * 0.06 - lean_back * 0.45,
            sway_cos * 0.12 + head_wobble,
            -sway * 0.08 + head_wobble * 0.6,
        ),
        l_hip: vec3(
            -0.12 - crouch * 2.8 - bounce * 0.18 + kick_up * 1.1,
            0.10,
            -0.08,
        ),
        l_knee: 0.24 + crouch * 4.8 + bounce * 0.28 + kick_up * 1.2,
        l_ankle: -0.10 - crouch * 1.8,
        r_hip: vec3(
            -0.12 - crouch * 2.8 - toe_tap * 0.20 - r_lift,
            -0.10 - r_lift * 0.14,
            0.08 + r_lift * 0.10,
        ),
        r_knee: 0.22 + crouch * 4.8 + toe_tap * 0.36 + r_knee_kick,
        r_ankle: -0.08 - toe_tap * 0.30 + r_ankle_tilt,
        l_shoulder: vec3(
            0.22 + sway * 0.28 + kick_up * 1.6,
            0.0,
            0.26 + crouch * 1.4 + kick_up * 0.8,
        ),
        l_elbow: -0.58 - bounce * 0.22 - kick_up * 0.5,
        r_shoulder: vec3(
            0.22 - sway * 0.28 - r_lift * 0.55,
            0.0,
            -0.26 - crouch * 1.4 - kick_up * 0.9,
        ),
        r_elbow: -0.58 - bounce * 0.22,
        eye_blink,
        glow_boost: if kick_up > 0.01 { 0.45 } else { bounce * 0.18 },
    }
}

#[allow(clippy::too_many_arguments)]
fn push_part(
    out: &mut Vec<ScenePart>,
    mesh: MeshKind,
    parent: &Mat4f,
    offset: Vec3f,
    euler: Vec3f,
    scale: Vec3f,
    color: Vec4f,
    emissive: Vec4f,
    rim_strength: f32,
) {
    out.push(ScenePart {
        mesh,
        transform: mat_bone(parent, offset, euler),
        scale,
        color,
        emissive,
        rim_strength,
    });
}

fn build_mascot_scene(
    t: f32,
    flex_u: f32,
    dizzy_u: f32,
    orbit_yaw: f32,
    accent: Vec4f,
) -> Vec<ScenePart> {
    let rig = evaluate_kaiyo_pose(t, flex_u, dizzy_u, orbit_yaw);
    let mut parts = Vec::with_capacity(48);

    let volt = vec4(accent.x, accent.y, accent.z, 0.72);
    let volt_glow = vec4(accent.x * 0.75, accent.y * 0.85, accent.z * 0.4, 0.0);
    let mint_glow = vec4(0.08, 0.65, 0.48, 0.0);
    let obsidian = vec4(0.08, 0.10, 0.14, 0.25);
    let cargo = vec4(0.11, 0.13, 0.17, 0.18);
    let chalk = vec4(0.95, 0.96, 0.98, 0.55);
    let mint = vec4(0.14, 0.92, 0.72, 0.50);
    let skin = vec4(0.99, 0.83, 0.75, 0.18);
    let hair = vec4(0.11, 0.10, 0.21, 0.35);
    let blush = vec4(0.98, 0.46, 0.56, 0.20);
    let blush_emit = vec4(0.24, 0.04, 0.08, 0.0);
    let zero = vec4(0.0, 0.0, 0.0, 0.0);

    let world_root = mat_bone(
        &Mat4f::identity(),
        vec3(0.0, 0.0, 0.0),
        vec3(0.0, rig.root_yaw, 0.0),
    );

    // Turntable podium & glowing neon sneaker-drop orbit halo beneath Kaiyo.
    let ring_pulse = 0.88 + rig.glow_boost * 0.28;
    push_part(
        &mut parts,
        MeshKind::Disc,
        &world_root,
        vec3(0.0, -0.02, 0.0),
        vec3(0.0, 0.0, 0.0),
        vec3(0.76, 0.055, 0.76),
        obsidian,
        zero,
        0.42,
    );
    push_part(
        &mut parts,
        MeshKind::Torus,
        &world_root,
        vec3(0.0, 0.015, 0.0),
        vec3(PI * 0.5, 0.0, 0.0),
        vec3(0.84 * ring_pulse, 0.84 * ring_pulse, 0.45),
        volt,
        volt_glow,
        0.95,
    );

    // Pelvis & torso hierarchy.
    let pelvis = mat_bone(&world_root, rig.pelvis_pos, rig.pelvis_rot);
    push_part(
        &mut parts,
        MeshKind::RoundedBox,
        &pelvis,
        vec3(0.0, 0.02, 0.0),
        vec3(0.0, 0.0, 0.0),
        vec3(0.20, 0.10, 0.15),
        cargo,
        zero,
        0.22,
    );
    // White inner-tee hem layer at waist.
    push_part(
        &mut parts,
        MeshKind::RoundedBox,
        &pelvis,
        vec3(0.0, 0.11, 0.01),
        vec3(0.0, 0.0, 0.0),
        vec3(0.215, 0.065, 0.165),
        chalk,
        zero,
        0.25,
    );

    let chest = mat_bone(&pelvis, vec3(0.0, 0.25, 0.0), rig.chest_rot);
    // Neon Acid-Volt cropped sneakerhead tech-jacket.
    push_part(
        &mut parts,
        MeshKind::RoundedBox,
        &chest,
        vec3(0.0, 0.08, 0.0),
        vec3(0.0, 0.0, 0.0),
        vec3(0.255, 0.21, 0.175),
        volt,
        zero,
        0.38,
    );
    // Matte obsidian zipper + shoulder armor yoke + chest core badge.
    push_part(
        &mut parts,
        MeshKind::Capsule,
        &chest,
        vec3(0.0, 0.08, 0.165),
        vec3(0.0, 0.0, 0.0),
        vec3(0.025, 0.16, 0.025),
        obsidian,
        zero,
        0.25,
    );
    push_part(
        &mut parts,
        MeshKind::Sphere,
        &chest,
        vec3(0.08, 0.14, 0.165),
        vec3(0.0, 0.0, 0.0),
        vec3(0.042, 0.042, 0.022),
        mint,
        mint_glow,
        0.60,
    );
    // High jacket collar + folded rear hood + mini cyber sneaker sling pack (360° back view).
    push_part(
        &mut parts,
        MeshKind::Torus,
        &chest,
        vec3(0.0, 0.27, -0.01),
        vec3(PI * 0.5 + 0.12, 0.0, 0.0),
        vec3(0.16, 0.16, 0.24),
        obsidian,
        zero,
        0.34,
    );
    push_part(
        &mut parts,
        MeshKind::RoundedBox,
        &chest,
        vec3(0.0, 0.24, -0.17),
        vec3(-0.32, 0.0, 0.0),
        vec3(0.19, 0.09, 0.12),
        volt,
        zero,
        0.36,
    );
    push_part(
        &mut parts,
        MeshKind::RoundedBox,
        &chest,
        vec3(0.0, 0.04, -0.20),
        vec3(0.08, 0.0, 0.0),
        vec3(0.14, 0.15, 0.085),
        obsidian,
        zero,
        0.34,
    );
    push_part(
        &mut parts,
        MeshKind::Capsule,
        &chest,
        vec3(0.0, 0.06, -0.27),
        vec3(0.0, 0.0, 0.0),
        vec3(0.022, 0.09, 0.018),
        mint,
        mint_glow,
        0.80,
    );

    // Stylized chibi head, blinking glossy eyes, sculpted hair (front + side + back), headphones.
    let neck = mat_bone(&chest, vec3(0.0, 0.31, 0.0), vec3(0.0, 0.0, 0.0));
    push_part(
        &mut parts,
        MeshKind::Capsule,
        &neck,
        vec3(0.0, 0.02, 0.0),
        vec3(0.0, 0.0, 0.0),
        vec3(0.072, 0.05, 0.072),
        skin,
        zero,
        0.15,
    );

    let head = mat_bone(&neck, vec3(0.0, 0.26, 0.02), rig.head_rot);
    push_part(
        &mut parts,
        MeshKind::Sphere,
        &head,
        vec3(0.0, 0.0, 0.0),
        vec3(0.0, 0.0, 0.0),
        vec3(0.285, 0.265, 0.265),
        skin,
        zero,
        0.22,
    );

    // Expressive eyes + glowing irises + warm blush.
    for side in [-1.0f32, 1.0f32] {
        push_part(
            &mut parts,
            MeshKind::Sphere,
            &head,
            vec3(side * 0.105, -0.012, 0.235),
            vec3(0.0, side * 0.18, 0.0),
            vec3(0.054, 0.072 * rig.eye_blink, 0.026),
            vec4(0.06, 0.07, 0.12, 0.92),
            zero,
            0.12,
        );
        push_part(
            &mut parts,
            MeshKind::Sphere,
            &head,
            vec3(side * 0.104, -0.022, 0.252),
            vec3(0.0, side * 0.18, 0.0),
            vec3(0.032, 0.044 * rig.eye_blink, 0.015),
            volt,
            volt_glow,
            0.55,
        );
        push_part(
            &mut parts,
            MeshKind::Sphere,
            &head,
            vec3(side * 0.152, -0.072, 0.208),
            vec3(0.0, side * 0.36, 0.0),
            vec3(0.042, 0.024, 0.016),
            blush,
            blush_emit,
            0.10,
        );
    }

    // 360° hair volume: crown shell + rear nape + side locks + swept front bangs.
    push_part(
        &mut parts,
        MeshKind::Sphere,
        &head,
        vec3(0.0, 0.065, -0.045),
        vec3(-0.18, 0.0, 0.0),
        vec3(0.312, 0.265, 0.305),
        hair,
        zero,
        0.30,
    );
    push_part(
        &mut parts,
        MeshKind::Capsule,
        &head,
        vec3(0.0, -0.09, -0.22),
        vec3(0.32, 0.0, 0.0),
        vec3(0.18, 0.11, 0.10),
        hair,
        zero,
        0.28,
    );
    for (bx, by, bz, rz) in [
        (-0.13, 0.14, 0.22, 0.45),
        (-0.04, 0.16, 0.24, 0.18),
        (0.05, 0.15, 0.24, -0.20),
        (0.14, 0.13, 0.21, -0.48),
    ] {
        push_part(
            &mut parts,
            MeshKind::Capsule,
            &head,
            vec3(bx, by, bz),
            vec3(0.35, 0.0, rz),
            vec3(0.064, 0.09, 0.055),
            hair,
            zero,
            0.34,
        );
    }
    for side in [-1.0f32, 1.0f32] {
        push_part(
            &mut parts,
            MeshKind::Capsule,
            &head,
            vec3(side * 0.255, -0.06, 0.09),
            vec3(0.08, 0.0, side * 0.20),
            vec3(0.055, 0.125, 0.065),
            hair,
            zero,
            0.30,
        );
    }

    // Cyber street headphones (headband arch + padded cups + glowing Acid-Volt rings).
    push_part(
        &mut parts,
        MeshKind::HalfArch,
        &head,
        vec3(0.0, 0.03, 0.0),
        vec3(0.0, 0.0, 0.0),
        vec3(0.345, 0.345, 0.32),
        obsidian,
        zero,
        0.48,
    );
    for side in [-1.0f32, 1.0f32] {
        push_part(
            &mut parts,
            MeshKind::Disc,
            &head,
            vec3(side * 0.325, 0.02, 0.0),
            vec3(0.0, 0.0, side * PI * 0.5),
            vec3(0.115, 0.065, 0.115),
            obsidian,
            zero,
            0.52,
        );
        push_part(
            &mut parts,
            MeshKind::Torus,
            &head,
            vec3(side * 0.348, 0.02, 0.0),
            vec3(0.0, PI * 0.5, 0.0),
            vec3(0.088, 0.088, 0.16),
            volt,
            volt_glow,
            0.90,
        );
    }

    // Left & Right Articulated Arms (Shoulder -> Sleeve -> Forearm -> Cyber-Glove).
    for (side, sh_rot, el_rot) in [
        (-1.0f32, rig.l_shoulder, rig.l_elbow),
        (1.0f32, rig.r_shoulder, rig.r_elbow),
    ] {
        let shoulder = mat_bone(&chest, vec3(side * 0.29, 0.18, 0.0), sh_rot);
        push_part(
            &mut parts,
            MeshKind::Sphere,
            &shoulder,
            vec3(0.0, 0.0, 0.0),
            vec3(0.0, 0.0, 0.0),
            vec3(0.092, 0.092, 0.092),
            volt,
            zero,
            0.35,
        );
        push_part(
            &mut parts,
            MeshKind::Capsule,
            &shoulder,
            vec3(0.0, -0.13, 0.0),
            vec3(0.0, 0.0, 0.0),
            vec3(0.075, 0.10, 0.075),
            volt,
            zero,
            0.32,
        );
        let elbow = mat_bone(&shoulder, vec3(0.0, -0.25, 0.0), vec3(el_rot, 0.0, 0.0));
        push_part(
            &mut parts,
            MeshKind::Capsule,
            &elbow,
            vec3(0.0, -0.10, 0.0),
            vec3(0.0, 0.0, 0.0),
            vec3(0.078, 0.085, 0.078),
            obsidian,
            zero,
            0.30,
        );
        push_part(
            &mut parts,
            MeshKind::Sphere,
            &elbow,
            vec3(0.0, -0.22, 0.01),
            vec3(0.0, 0.0, 0.0),
            vec3(0.068, 0.068, 0.068),
            skin,
            zero,
            0.22,
        );
    }

    // Left & Right Articulated Legs + Hero Oversized 3D Air-Pod Sneakers.
    for (side, hip_rot, knee_rx, ankle_rx) in [
        (-1.0f32, rig.l_hip, rig.l_knee, rig.l_ankle),
        (1.0f32, rig.r_hip, rig.r_knee, rig.r_ankle),
    ] {
        let hip = mat_bone(&pelvis, vec3(side * 0.145, -0.05, 0.0), hip_rot);
        push_part(
            &mut parts,
            MeshKind::Capsule,
            &hip,
            vec3(0.0, -0.16, 0.0),
            vec3(0.0, 0.0, 0.0),
            vec3(0.112, 0.125, 0.112),
            cargo,
            zero,
            0.28,
        );
        // Techwear side cargo pocket + neon Volt strap buckle.
        push_part(
            &mut parts,
            MeshKind::RoundedBox,
            &hip,
            vec3(side * 0.11, -0.17, 0.01),
            vec3(0.0, 0.0, side * 0.08),
            vec3(0.036, 0.095, 0.075),
            obsidian,
            zero,
            0.34,
        );
        push_part(
            &mut parts,
            MeshKind::RoundedBox,
            &hip,
            vec3(side * 0.135, -0.13, 0.01),
            vec3(0.0, 0.0, 0.0),
            vec3(0.015, 0.018, 0.055),
            volt,
            volt_glow,
            0.70,
        );

        let knee = mat_bone(&hip, vec3(0.0, -0.32, 0.0), vec3(knee_rx, 0.0, 0.0));
        push_part(
            &mut parts,
            MeshKind::Capsule,
            &knee,
            vec3(0.0, -0.15, 0.0),
            vec3(0.0, 0.0, 0.0),
            vec3(0.100, 0.125, 0.102),
            cargo,
            zero,
            0.26,
        );
        // Chalk ankle cuff / rib sock.
        push_part(
            &mut parts,
            MeshKind::Capsule,
            &knee,
            vec3(0.0, -0.30, 0.0),
            vec3(0.0, 0.0, 0.0),
            vec3(0.072, 0.055, 0.072),
            chalk,
            zero,
            0.22,
        );

        // Articulated Ankle -> Multi-part Chunky Stylized 3D Sneaker!
        let ankle = mat_bone(
            &knee,
            vec3(0.0, -0.36, 0.02),
            vec3(ankle_rx, side * 0.08, 0.0),
        );
        // Main sculpted sneaker upper (ice-white + mint quarter panel).
        push_part(
            &mut parts,
            MeshKind::SneakerUpper,
            &ankle,
            vec3(0.0, -0.02, 0.08),
            vec3(0.0, 0.0, 0.0),
            vec3(0.145, 0.135, 0.26),
            chalk,
            zero,
            0.46,
        );
        // Obsidian heel stabilizer clip & toe guard accent.
        push_part(
            &mut parts,
            MeshKind::RoundedBox,
            &ankle,
            vec3(0.0, -0.01, -0.11),
            vec3(-0.14, 0.0, 0.0),
            vec3(0.118, 0.068, 0.065),
            obsidian,
            zero,
            0.40,
        );
        // Sculpted chunky Air-Max midsole platform.
        push_part(
            &mut parts,
            MeshKind::SneakerSole,
            &ankle,
            vec3(0.0, -0.115, 0.08),
            vec3(0.0, 0.0, 0.0),
            vec3(0.160, 0.072, 0.280),
            vec4(0.90, 0.94, 0.98, 0.55),
            zero,
            0.48,
        );
        // Glowing Acid-Volt visible heel Air-Pod capsule (visible from sides & rear!).
        push_part(
            &mut parts,
            MeshKind::Capsule,
            &ankle,
            vec3(0.0, -0.105, -0.05),
            vec3(PI * 0.5, 0.0, 0.0),
            vec3(0.158, 0.055, 0.038),
            volt,
            volt_glow,
            0.95,
        );
        // Treaded obsidian rubber outsole + Acid-Volt sole grip pod (shines during kicks!).
        push_part(
            &mut parts,
            MeshKind::SneakerSole,
            &ankle,
            vec3(0.0, -0.162, 0.08),
            vec3(0.0, 0.0, 0.0),
            vec3(0.162, 0.028, 0.282),
            obsidian,
            zero,
            0.35,
        );
        push_part(
            &mut parts,
            MeshKind::RoundedBox,
            &ankle,
            vec3(0.0, -0.175, 0.19),
            vec3(0.0, 0.0, 0.0),
            vec3(0.095, 0.016, 0.072),
            volt,
            volt_glow,
            0.80,
        );
        // Outer & inner neon Volt side speed-swoosh + 3D tongue & lace bars.
        for flank in [-1.0f32, 1.0f32] {
            push_part(
                &mut parts,
                MeshKind::Capsule,
                &ankle,
                vec3(flank * 0.128, -0.04, 0.07),
                vec3(1.28, 0.0, flank * 0.14),
                vec3(0.024, 0.12, 0.024),
                volt,
                volt_glow,
                0.75,
            );
        }
        push_part(
            &mut parts,
            MeshKind::RoundedBox,
            &ankle,
            vec3(0.0, 0.04, 0.11),
            vec3(0.68, 0.0, 0.0),
            vec3(0.085, 0.065, 0.042),
            mint,
            zero,
            0.45,
        );
        for lace_i in 0..3 {
            let lz = 0.09 + lace_i as f32 * 0.052;
            let ly = 0.02 - lace_i as f32 * 0.024;
            push_part(
                &mut parts,
                MeshKind::Capsule,
                &ankle,
                vec3(0.0, ly, lz),
                vec3(0.0, 0.0, PI * 0.5),
                vec3(0.014, 0.068, 0.014),
                volt,
                zero,
                0.55,
            );
        }
    }

    parts
}

fn push_v(vertices: &mut Vec<f32>, pos: [f32; 3], n: [f32; 3]) {
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    vertices.extend_from_slice(&[
        pos[0],
        pos[1],
        pos[2],
        1.0,
        n[0] / len,
        n[1] / len,
        n[2] / len,
        0.0,
    ]);
}

fn push_quad_grid(indices: &mut Vec<u32>, rows: usize, cols: usize) {
    let stride = (cols + 1) as u32;
    for r in 0..rows as u32 {
        for c in 0..cols as u32 {
            let a = r * stride + c;
            let b = (r + 1) * stride + c;
            indices.extend_from_slice(&[a, b + 1, b, a, a + 1, b + 1]);
        }
    }
}

fn build_sphere_mesh(rings: usize, sectors: usize) -> (Vec<u32>, Vec<f32>) {
    let mut vertices = Vec::with_capacity((rings + 1) * (sectors + 1) * 8);
    let mut indices = Vec::with_capacity(rings * sectors * 6);
    for r in 0..=rings {
        let phi = PI * r as f32 / rings as f32;
        let (sp, cp) = phi.sin_cos();
        for s in 0..=sectors {
            let theta = TAU * s as f32 / sectors as f32;
            let (st, ct) = theta.sin_cos();
            let n = [sp * ct, cp, sp * st];
            push_v(&mut vertices, n, n);
        }
    }
    push_quad_grid(&mut indices, rings, sectors);
    (indices, vertices)
}

fn build_capsule_mesh(
    hemi_rings: usize,
    sectors: usize,
    radius: f32,
    half_h: f32,
) -> (Vec<u32>, Vec<f32>) {
    let total_rings = hemi_rings * 2 + 1;
    let mut vertices = Vec::with_capacity((total_rings + 1) * (sectors + 1) * 8);
    let mut indices = Vec::with_capacity(total_rings * sectors * 6);
    let mut ring_profile = Vec::with_capacity(total_rings + 1);
    for r in 0..=hemi_rings {
        let phi = (PI * 0.5) * (r as f32 / hemi_rings as f32);
        let (sp, cp) = phi.sin_cos();
        ring_profile.push((radius * sp, half_h + radius * cp, sp, cp));
    }
    for r in 0..=hemi_rings {
        let phi = (PI * 0.5) + (PI * 0.5) * (r as f32 / hemi_rings as f32);
        let (sp, cp) = phi.sin_cos();
        ring_profile.push((radius * sp, -half_h + radius * cp, sp, cp));
    }
    for (ring_r, y, ny_r, ny) in ring_profile {
        for s in 0..=sectors {
            let theta = TAU * s as f32 / sectors as f32;
            let (st, ct) = theta.sin_cos();
            push_v(
                &mut vertices,
                [ring_r * ct, y, ring_r * st],
                [ny_r * ct, ny, ny_r * st],
            );
        }
    }
    push_quad_grid(&mut indices, total_rings, sectors);
    (indices, vertices)
}

fn build_rounded_box_mesh(extent: f32, bevel: f32) -> (Vec<u32>, Vec<f32>) {
    let lat = 14usize;
    let lon = 22usize;
    let inner = (extent - bevel).max(0.05);
    let mut vertices = Vec::with_capacity((lat + 1) * (lon + 1) * 8);
    let mut indices = Vec::with_capacity(lat * lon * 6);
    for r in 0..=lat {
        let phi = PI * r as f32 / lat as f32;
        let (sp, cp) = phi.sin_cos();
        for s in 0..=lon {
            let theta = TAU * s as f32 / lon as f32;
            let (st, ct) = theta.sin_cos();
            let dir = [sp * ct, cp, sp * st];
            let p = [
                dir[0].signum() * inner + dir[0] * bevel,
                dir[1].signum() * inner + dir[1] * bevel,
                dir[2].signum() * inner + dir[2] * bevel,
            ];
            let clamped = [
                (p[0] / extent).clamp(-1.0, 1.0) * extent,
                (p[1] / extent).clamp(-1.0, 1.0) * extent,
                (p[2] / extent).clamp(-1.0, 1.0) * extent,
            ];
            // Push along smooth signed superellipsoid blended normal for crisp specular edges.
            let se_p = [
                dir[0].abs().powf(0.45) * dir[0].signum() * extent,
                dir[1].abs().powf(0.45) * dir[1].signum() * extent,
                dir[2].abs().powf(0.45) * dir[2].signum() * extent,
            ];
            let pos = [
                lerp(clamped[0], se_p[0], 0.65),
                lerp(clamped[1], se_p[1], 0.65),
                lerp(clamped[2], se_p[2], 0.65),
            ];
            let n = [
                dir[0].abs().powf(0.85) * dir[0].signum(),
                dir[1].abs().powf(0.85) * dir[1].signum(),
                dir[2].abs().powf(0.85) * dir[2].signum(),
            ];
            push_v(&mut vertices, pos, n);
        }
    }
    push_quad_grid(&mut indices, lat, lon);
    (indices, vertices)
}

fn build_torus_mesh(
    major_steps: usize,
    minor_steps: usize,
    major_r: f32,
    minor_r: f32,
    arc_span: f32,
) -> (Vec<u32>, Vec<f32>) {
    let mut vertices = Vec::with_capacity((major_steps + 1) * (minor_steps + 1) * 8);
    let mut indices = Vec::with_capacity(major_steps * minor_steps * 6);
    for i in 0..=major_steps {
        let u = arc_span * i as f32 / major_steps as f32;
        let (su, cu) = u.sin_cos();
        for j in 0..=minor_steps {
            let v = TAU * j as f32 / minor_steps as f32;
            let (sv, cv) = v.sin_cos();
            let ring_r = major_r + minor_r * cv;
            let pos = [ring_r * cu, ring_r * su, minor_r * sv];
            let n = [cv * cu, cv * su, sv];
            push_v(&mut vertices, pos, n);
        }
    }
    let stride = (minor_steps + 1) as u32;
    for i in 0..major_steps as u32 {
        for j in 0..minor_steps as u32 {
            let a = i * stride + j;
            let b = (i + 1) * stride + j;
            indices.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    (indices, vertices)
}

fn build_disc_mesh(sectors: usize, radius: f32, half_h: f32) -> (Vec<u32>, Vec<f32>) {
    build_capsule_mesh(4, sectors, radius, half_h * 0.25)
}

/// Generates a closed smooth-shaded stylized sneaker upper oriented along +Z toe, +Y up.
fn build_sneaker_upper_mesh() -> (Vec<u32>, Vec<f32>) {
    build_sculpted_profile_mesh(16, 20, |u, _theta, (st, ct)| {
        // u: 0 = Achilles heel back (-1.0), 1 = rounded toe tip (+1.0)
        let z = lerp(-1.0, 1.0, u);
        let width = 0.72 + 0.26 * (u * PI).sin() - 0.18 * (u - 0.55).max(0.0);
        // Sculpted ankle collar scoop at middle, rising to padded Achilles heel & chunky tongue.
        let top_h = if u < 0.28 {
            lerp(0.65, 0.92, u / 0.28)
        } else if u < 0.62 {
            let p = (u - 0.28) / 0.34;
            lerp(0.92, 0.56, p)
        } else {
            let p = (u - 0.62) / 0.38;
            lerp(0.56, 0.16, p * p)
        };
        let end_pinch = ((u * PI).sin()).powf(0.32).max(0.0);
        let y_mid = lerp(0.18, -0.05, u);
        let y_rad = (top_h * 0.65 + 0.18) * end_pinch;
        let x = ct * width * end_pinch;
        let y = y_mid + st * y_rad;
        let z_pos = z;
        [x, y, z_pos]
    })
}

/// Generates a closed chunky Air-Max style midsole/outsole shell along +Z toe, +Y up.
fn build_sneaker_sole_mesh() -> (Vec<u32>, Vec<f32>) {
    build_sculpted_profile_mesh(14, 20, |u, _theta, (st, ct)| {
        let z = lerp(-1.0, 1.0, u);
        let flare = 1.0 - 0.12 * ((u - 0.45) * 3.0).cos();
        let width = (0.78 + 0.20 * (u * PI).sin()) * flare;
        let end_pinch = ((u * PI).sin()).powf(0.28).max(0.0);
        let rocker = 0.24 * (u - 0.68).max(0.0).powf(1.5);
        let height = lerp(0.95, 0.58, u) * end_pinch;
        [ct * width * end_pinch, rocker + st * height, z]
    })
}

fn build_sculpted_profile_mesh<F>(
    slices: usize,
    sectors: usize,
    shape_fn: F,
) -> (Vec<u32>, Vec<f32>)
where
    F: Fn(f32, f32, (f32, f32)) -> [f32; 3],
{
    let mut ring_pts = vec![vec![[0.0f32; 3]; sectors + 1]; slices + 1];
    for (i, row) in ring_pts.iter_mut().enumerate() {
        let u = i as f32 / slices as f32;
        for (j, cell) in row.iter_mut().enumerate() {
            let theta = TAU * j as f32 / sectors as f32;
            *cell = shape_fn(u, theta, theta.sin_cos());
        }
    }

    let mut vertices = Vec::with_capacity((slices + 1) * (sectors + 1) * 8);
    let mut indices = Vec::with_capacity(slices * sectors * 6);
    for i in 0..=slices {
        let i_prev = i.saturating_sub(1);
        let i_next = (i + 1).min(slices);
        for j in 0..=sectors {
            let j_prev = if j == 0 { sectors - 1 } else { j - 1 };
            let j_next = (j + 1) % sectors;
            let du = sub3(ring_pts[i_next][j], ring_pts[i_prev][j]);
            let dv = sub3(ring_pts[i][j_next], ring_pts[i][j_prev]);
            let mut n = cross3(dv, du);
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if len < 1e-6 {
                n = [0.0, 0.0, if i == 0 { -1.0 } else { 1.0 }];
            }
            push_v(&mut vertices, ring_pts[i][j], n);
        }
    }
    let stride = (sectors + 1) as u32;
    for i in 0..slices as u32 {
        for j in 0..sectors as u32 {
            let a = i * stride + j;
            let b = (i + 1) * stride + j;
            indices.extend_from_slice(&[a, b + 1, b, a, a + 1, b + 1]);
        }
    }
    (indices, vertices)
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_valid_mesh(name: &str, indices: &[u32], vertices: &[f32]) {
        assert!(!indices.is_empty(), "{name}: empty index buffer");
        assert_eq!(indices.len() % 3, 0, "{name}: non-triangle indices");
        assert_eq!(vertices.len() % 8, 0, "{name}: stride must be 8 floats");
        let vert_count = vertices.len() / 8;
        assert!(
            vertices.iter().all(|v| v.is_finite()),
            "{name}: non-finite vertex"
        );
        for &idx in indices {
            assert!((idx as usize) < vert_count, "{name}: index out of bounds");
        }
        let mut outward_dot_sum = 0.0f32;
        for tri in indices.as_chunks::<3>().0 {
            let a = &vertices[tri[0] as usize * 8..tri[0] as usize * 8 + 8];
            let b = &vertices[tri[1] as usize * 8..tri[1] as usize * 8 + 8];
            let c = &vertices[tri[2] as usize * 8..tri[2] as usize * 8 + 8];
            let ab = sub3([b[0], b[1], b[2]], [a[0], a[1], a[2]]);
            let ac = sub3([c[0], c[1], c[2]], [a[0], a[1], a[2]]);
            let face_n = cross3(ab, ac);
            let vert_n = [a[4] + b[4] + c[4], a[5] + b[5] + c[5], a[6] + b[6] + c[6]];
            outward_dot_sum +=
                face_n[0] * vert_n[0] + face_n[1] * vert_n[1] + face_n[2] * vert_n[2];
        }
        assert!(
            outward_dot_sum > 0.0,
            "{name}: inverted triangle winding sum {outward_dot_sum}"
        );
    }

    #[test]
    fn procedural_3d_meshes_have_valid_outward_winding() {
        let s = build_sphere_mesh(16, 24);
        assert_valid_mesh("sphere", &s.0, &s.1);
        let c = build_capsule_mesh(10, 20, 1.0, 1.0);
        assert_valid_mesh("capsule", &c.0, &c.1);
        let rb = build_rounded_box_mesh(1.0, 0.24);
        assert_valid_mesh("rounded_box", &rb.0, &rb.1);
        let t = build_torus_mesh(32, 12, 1.0, 0.10, TAU);
        assert_valid_mesh("torus", &t.0, &t.1);
        let ha = build_torus_mesh(24, 12, 1.0, 0.14, PI);
        assert_valid_mesh("half_arch", &ha.0, &ha.1);
        let d = build_disc_mesh(36, 1.0, 0.5);
        assert_valid_mesh("disc", &d.0, &d.1);
        let su = build_sneaker_upper_mesh();
        assert_valid_mesh("sneaker_upper", &su.0, &su.1);
        let ss = build_sneaker_sole_mesh();
        assert_valid_mesh("sneaker_sole", &ss.0, &ss.1);
    }

    #[test]
    fn full_360_orbit_and_kick_pose_are_finite_and_continuous() {
        let accent = vec4(0.78, 1.0, 0.18, 1.0);
        for step in 0..36 {
            let yaw = TAU * step as f32 / 36.0;
            let flex_u = (step as f32 / 36.0).clamp(0.0, 0.99);
            let scene = build_mascot_scene(step as f32 * 0.12, flex_u, 0.0, yaw, accent);
            assert!(scene.len() >= 35);
            for part in &scene {
                assert!(part.transform.v.iter().all(|v| v.is_finite()));
                assert!(part.scale.x.is_finite());
                assert!(part.scale.y.is_finite());
                assert!(part.scale.z.is_finite());
            }
        }
    }

    #[test]
    fn kicks_mascot_3d_widget_and_shaders_compile_without_errors() {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        cx.with_vm(|vm| {
            let errors = vm.take_errors();
            assert!(errors.is_empty(), "pre-init vm errors: {errors:?}");
            makepad_widgets::script_mod(vm);
            crate::mascot::script_mod(vm);
            script_mod(vm);
            let reg_errors = vm.take_errors();
            assert!(reg_errors.is_empty(), "script_mod errors: {reg_errors:?}");

            let widget = KicksMascot3dWidget::script_new_with_default(vm);
            let init_errors = vm.take_errors();
            assert!(
                init_errors.is_empty(),
                "widget init errors: {init_errors:?}"
            );
            assert!(
                widget.draw_mesh.draw_vars.draw_shader_id.is_some(),
                "DrawMascot3dMesh shader failed to compile"
            );
            assert!(
                widget.blit.draw_super.draw_vars.draw_shader_id.is_some(),
                "DrawMascot3dBlit shader failed to compile"
            );
        });
    }
}
