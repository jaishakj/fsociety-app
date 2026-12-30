use crate::mascot::LiveMascotAction;
use makepad_gltf::{decode_mesh_primitive, load_gltf_from_bytes, LoadedGltf};
use makepad_widgets::image_cache::ImageBuffer;
use makepad_widgets::makepad_platform::event::TouchState;
use makepad_widgets::*;
use std::f32::consts::TAU;

const MOUSE_POINTER_ID: u64 = u64::MAX;
const ORBIT_SENSITIVITY: f32 = 0.0135;
const PITCH_SENSITIVITY: f32 = 0.0048;
const DIZZY_WINDOW_SECS: f64 = 1.8;
const DIZZY_AFTER_COUNT: u32 = 4;
const FLEX_DURATION_SECS: f64 = 1.05;
const DIZZY_DURATION_SECS: f64 = 1.38;
const PBR_FLOATS_PER_VERTEX: usize = 16;

const KAIYO_GLB_BYTES: &[u8] = include_bytes!("../resources/kaiyo_mascot.glb");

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
        geom: vertex_buffer(geom.PbrVertex, geom.PbrGeom)
        base_color_texture: texture_2d(float)
        u_light_dir: uniform(vec3(-0.34, 0.84, 0.56))
        u_fill_dir: uniform(vec3(0.62, 0.30, -0.58))
        u_anim_params: uniform(vec4(0.0, 0.0, 0.0, 0.0))
        u_look_params: uniform(vec4(0.0, 0.0, 0.0, 0.0))
        v_world_clip: varying(vec4f)
        v_world: varying(vec3f)
        v_normal: varying(vec3f)
        v_uv: varying(vec2f)
        v_color: varying(vec4f)
        v_local_pos: varying(vec3f)

        active_camera_world_pos: fn() -> vec3f {
            let camera_world = self.draw_pass.camera_inv * vec4(0.0, 0.0, 0.0, 1.0)
            return vec3(
                camera_world.x / max(camera_world.w, 0.00001),
                camera_world.y / max(camera_world.w, 0.00001),
                camera_world.z / max(camera_world.w, 0.00001)
            )
        }

        rotate_xy: fn(v: vec2f, angle: float) -> vec2f {
            let c = cos(angle)
            let s = sin(angle)
            return vec2(v.x * c - v.y * s, v.x * s + v.y * c)
        }

        animate_anime_pose: fn(p: vec3f) -> vec3f {
            if self.u_is_floor > 0.5 {
                let pulse = 1.0 + sin(self.u_anim_params.y * 3.14159265) * 0.055
                return vec3(p.x * pulse, p.y, p.z * pulse)
            }

            let t = self.u_anim_params.x
            let flex = self.u_anim_params.y
            let dizzy = self.u_anim_params.z
            let vel_lean = self.u_look_params.x

            // Smooth anatomical zone weights across canonical character height [0.0 .. 1.85]
            let foot_zone = 1.0 - smoothstep(0.22, 0.44, p.y)
            let left_foot = foot_zone * (1.0 - smoothstep(-0.04, 0.04, p.x))
            let right_foot = foot_zone * smoothstep(-0.04, 0.04, p.x)
            let body_sway_w = smoothstep(0.32, 0.92, p.y)
            let chest_w = smoothstep(0.68, 0.98, p.y) * (1.0 - smoothstep(1.22, 1.38, p.y))
            let head_w = smoothstep(1.18, 1.36, p.y)

            // Alternating sneaker bounce + toe pitch emphasizing footwear
            let step_wave = sin(t * 3.2)
            let left_lift = max(step_wave, 0.0) * 0.036
            let right_lift = max(-step_wave, 0.0) * 0.036
            let flex_arc = sin(flex * 3.14159265)
            let crouch = -sin(min(flex * 3.2, 1.0) * 3.14159265) * 0.055
            let jump_y = max(flex_arc, 0.0) * 0.22 + crouch

            // Toe-kick showcase during FLEX on right sneaker, soft bounce on left
            let left_kick_z = max(step_wave, 0.0) * 0.032
            let right_kick_z = max(-step_wave, 0.0) * 0.032 + flex_arc * 0.16

            // Chest breathing + groove hip sway
            let breath = sin(t * 2.5) * 0.015
            let groove_x = sin(t * 1.6) * 0.022
            let groove_y = abs(cos(t * 3.2)) * 0.018

            // Head beat nod + camera pitch gaze follow + swipe turn + dizzy wobble
            let head_pitch = clamp(-self.u_look_params.y * 0.42, -0.22, 0.22)
            let head_nod_x = sin(t * 3.2) * 0.05 + flex_arc * 0.14 + head_pitch
            let head_turn = clamp(vel_lean * 0.16, -0.35, 0.35) + sin(dizzy * 12.566) * 0.26
            let torso_twist = clamp(-vel_lean * 0.075, -0.18, 0.18)

            // Subtle head & torso kinematics around neck pivot (0, 1.28, 0) using immutable bindings.
            let qx0 = p.x * (1.0 + chest_w * breath) + body_sway_w * groove_x
            let qy0 = p.y
                + left_foot * left_lift
                + right_foot * right_lift
                + body_sway_w * groove_y
                + jump_y
            let qz0 = p.z
                + left_foot * left_kick_z
                + right_foot * right_kick_z
                + right_foot * (flex_arc * 0.08)

            let torso_xz = self.rotate_xy(vec2(qx0, qz0), chest_w * torso_twist)
            let head_rel_xz = self.rotate_xy(torso_xz, head_w * head_turn)
            let qx1 = head_rel_xz.x
            let qz1 = head_rel_xz.y
            let head_rel_yz = self.rotate_xy(vec2(qy0 - 1.28, qz1), head_w * head_nod_x)
            let qy1 = head_rel_yz.x + 1.28
            let qz2 = head_rel_yz.y

            return vec3(qx1, qy1, qz2)
        }

        vertex: fn() {
            let src_pos = vec3(self.geom.pos_nx.x, self.geom.pos_nx.y, self.geom.pos_nx.z)
            let anim_pos = self.animate_anime_pose(src_pos)
            let local_pos = vec3(
                anim_pos.x * self.scale.x,
                anim_pos.y * self.scale.y,
                anim_pos.z * self.scale.z
            )
            let local_normal = normalize(vec3(
                self.geom.pos_nx.w / max(self.scale.x, 0.00001),
                self.geom.ny_nz_uv.x / max(self.scale.y, 0.00001),
                self.geom.ny_nz_uv.y / max(self.scale.z, 0.00001)
            ))
            let model_view = self.draw_list.view_transform * self.transform
            let world = model_view * vec4(local_pos.x, local_pos.y, local_pos.z, 1.0)
            let world_normal = normalize((model_view * vec4(local_normal.x, local_normal.y, local_normal.z, 0.0)).xyz)
            self.v_world = world.xyz
            self.v_normal = world_normal
            self.v_uv = vec2(self.geom.ny_nz_uv.z, self.geom.ny_nz_uv.w)
            self.v_color = self.geom.color
            self.v_local_pos = src_pos
            self.v_world_clip = vec4(world.x, world.y, world.z, 1.0)
            let view_pos = self.draw_pass.camera_view * world
            self.vertex_pos = self.draw_pass.camera_projection * view_pos
        }

        pixel: fn() {
            let n = normalize(self.v_normal)
            let view_dir = normalize(self.active_camera_world_pos() - self.v_world)
            let key_dir = normalize(self.u_light_dir)
            let fill_dir = normalize(self.u_fill_dir)

            if self.u_is_floor > 0.5 {
                let rad = length(self.v_local_pos.xz)
                let ang = atan2(self.v_local_pos.z, self.v_local_pos.x)
                let tick = smoothstep(0.92, 0.985, cos(ang * 24.0))
                    * smoothstep(0.41, 0.44, rad)
                    * (1.0 - smoothstep(0.48, 0.50, rad))
                let arc_wave = pow(max(0.5 + 0.5 * cos(ang - self.u_anim_params.x * 1.45), 0.0001), 6.0)
                let ring_t = smoothstep(0.50, 0.56, rad) * (1.0 - smoothstep(0.58, 0.63, rad))
                let inner_ring = smoothstep(0.35, 0.37, rad) * (1.0 - smoothstep(0.38, 0.40, rad))
                let contact_ao = smoothstep(0.06, 0.32, rad)
                let inner_glow = (1.0 - smoothstep(0.16, 0.50, rad)) * 0.14
                let flex_boost =
                    1.0 + sin(self.u_anim_params.y * 3.14159265) * 0.9 + self.u_anim_params.w * 0.55
                let ndotl_p = clamp(dot(n, key_dir) * 0.4 + 0.6, 0.0, 1.0)
                let puck_base = vec3(0.055, 0.068, 0.085) * ndotl_p * (0.52 + 0.48 * contact_ao)
                let volt_ring = self.accent.xyz * (
                    ring_t * (0.72 + arc_wave * 0.55)
                    + inner_ring * 0.42
                    + tick * 0.68
                    + inner_glow
                ) * flex_boost
                return vec4(clamp(puck_base + volt_ring, vec3(0.0, 0.0, 0.0), vec3(1.2, 1.2, 1.2)), 1.0)
            }

            let tex = self.base_color_texture.sample(self.v_uv)
            let albedo = tex.xyz * self.v_color.xyz

            // Hybrid Anime Cel + Soft Studio Wrap Lighting
            let ndotl = dot(n, key_dir)
            let cel_band = smoothstep(-0.18, 0.28, ndotl)
            let wrap_diff = clamp(ndotl * 0.45 + 0.55, 0.0, 1.0)
            let diffuse = mix(wrap_diff, cel_band * 0.55 + 0.45, 0.42)
            let fill = max(dot(n, fill_dir), 0.0) * 0.22
            let hemi = 0.5 + 0.5 * n.y

            let half_vec = normalize(key_dir + view_dir)
            let spec = pow(max(dot(n, half_vec), 0.0001), 28.0) * 0.18

            // Crisp Acid-Volt silhouette rim + subtle Violet counter-rim for 3D depth
            let fresnel = pow(max(1.0 - max(dot(n, view_dir), 0.0), 0.0001), 2.7)
            let rim_boost = 1.0 + sin(self.u_anim_params.y * 3.14159265) * 0.85
            let volt_rim = self.accent.xyz * fresnel * self.rim_strength * rim_boost
            let counter_rim = vec3(0.55, 0.36, 0.96) * fresnel * max(dot(n, fill_dir), 0.0) * 0.28

            // Sneaker air-pod glow + upward podium bounce onto lower footwear
            let sole_band = 1.0 - smoothstep(0.08, 0.28, self.v_local_pos.y)
            let down_face = clamp(0.5 - n.y * 0.5, 0.0, 1.0)
            let sole_pulse = self.accent.xyz * sole_band * (
                0.08 + down_face * 0.12 + sin(self.u_anim_params.y * 3.14159265) * 0.30
            )

            let lit = albedo * (0.34 + diffuse * 0.58 + hemi * 0.12)
                + albedo * vec3(0.24, 0.90, 0.72) * fill
                + vec3(0.95, 0.98, 1.0) * spec
                + volt_rim
                + counter_rim
                + sole_pulse
            return vec4(clamp(lit, vec3(0.0, 0.0, 0.0), vec3(1.25, 1.25, 1.25)), 1.0)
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
    #[rust(vec3(-0.34, 0.84, 0.56))]
    light_dir: Vec3f,
    #[rust(vec3(0.62, 0.30, -0.58))]
    fill_dir: Vec3f,
    #[rust(vec4(0.0, 0.0, 0.0, 0.0))]
    anim_params: Vec4f,
    #[rust(vec4(0.0, 0.0, 0.0, 0.0))]
    look_params: Vec4f,
    #[deref]
    draw_vars: DrawVars,
    #[live]
    transform: Mat4f,
    #[live(vec3(1.0, 1.0, 1.0))]
    scale: Vec3f,
    #[live(vec4(0.78, 1.0, 0.18, 1.0))]
    accent: Vec4f,
    #[live(0.30)]
    rim_strength: f32,
    #[live(0.0)]
    u_is_floor: f32,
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
        self.draw_vars.set_uniform(
            cx.cx,
            live_id!(u_anim_params),
            &[
                self.anim_params.x,
                self.anim_params.y,
                self.anim_params.z,
                self.anim_params.w,
            ],
        );
        self.draw_vars.set_uniform(
            cx.cx,
            live_id!(u_look_params),
            &[
                self.look_params.x,
                self.look_params.y,
                self.look_params.z,
                self.look_params.w,
            ],
        );
    }

    fn draw_geometry(&mut self, cx: &mut CxDraw, geometry_id: GeometryId) {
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

struct LoadedAnimeGlb {
    indices: Vec<u32>,
    vertices: Vec<f32>,
    image_bytes: Vec<u8>,
}

fn extract_embedded_image_bytes(loaded: &LoadedGltf) -> Result<Vec<u8>, String> {
    let image = loaded
        .document
        .images_slice()
        .first()
        .ok_or_else(|| "kaiyo_mascot.glb is missing an embedded baseColor image".to_owned())?;
    let view_idx = image
        .buffer_view
        .ok_or_else(|| "kaiyo_mascot.glb image is missing bufferView".to_owned())?;
    let view = loaded
        .document
        .buffer_views_slice()
        .get(view_idx)
        .ok_or_else(|| format!("invalid glTF bufferView index {view_idx}"))?;
    let buffer = loaded
        .buffers
        .get(view.buffer)
        .ok_or_else(|| format!("invalid glTF buffer index {}", view.buffer))?;
    let start = view.byte_offset.unwrap_or(0);
    let end = start
        .checked_add(view.byte_length)
        .ok_or_else(|| "glTF image bufferView byte range overflow".to_owned())?;
    buffer
        .get(start..end)
        .map(|slice| slice.to_vec())
        .ok_or_else(|| "glTF image bufferView slice out of bounds".to_owned())
}

fn load_kaiyo_glb_assets() -> Result<LoadedAnimeGlb, String> {
    let loaded = load_gltf_from_bytes(KAIYO_GLB_BYTES, None)
        .map_err(|err| format!("failed parsing kaiyo_mascot.glb: {err}"))?;
    let primitive = decode_mesh_primitive(&loaded, 0, 0)
        .map_err(|err| format!("failed decoding kaiyo mesh primitive: {err}"))?;
    let image_bytes = extract_embedded_image_bytes(&loaded)?;

    let mut vertices = Vec::with_capacity(primitive.positions.len() * PBR_FLOATS_PER_VERTEX);
    for (i, pos) in primitive.positions.iter().enumerate() {
        let normal = primitive
            .normals
            .as_ref()
            .and_then(|all| all.get(i))
            .copied()
            .unwrap_or([0.0, 0.0, 1.0]);
        let uv = primitive
            .texcoords0
            .as_ref()
            .and_then(|all| all.get(i))
            .copied()
            .unwrap_or([0.25, 0.5]);
        let tangent = primitive
            .tangents
            .as_ref()
            .and_then(|all| all.get(i))
            .copied()
            .unwrap_or([1.0, 0.0, 0.0, 1.0]);
        vertices.extend_from_slice(&[
            pos[0], pos[1], pos[2], normal[0], //
            normal[1], normal[2], uv[0], uv[1], //
            1.0, 1.0, 1.0, 1.0, //
            tangent[0], tangent[1], tangent[2], tangent[3], //
        ]);
    }
    Ok(LoadedAnimeGlb {
        indices: primitive.indices,
        vertices,
        image_bytes,
    })
}

const MASCOT_FBO_MAX_DIM: f64 = 384.0;
const MASCOT_FBO_MIN_DIM: f64 = 64.0;

pub(crate) fn clamp_mascot_fbo_size(rect_size: DVec2) -> DVec2 {
    let w = if rect_size.x.is_finite() {
        rect_size.x.max(MASCOT_FBO_MIN_DIM)
    } else {
        MASCOT_FBO_MIN_DIM
    };
    let h = if rect_size.y.is_finite() {
        rect_size.y.max(MASCOT_FBO_MIN_DIM)
    } else {
        MASCOT_FBO_MIN_DIM
    };
    let max_side = w.max(h);
    let scale = if max_side > MASCOT_FBO_MAX_DIM {
        MASCOT_FBO_MAX_DIM / max_side
    } else {
        1.0
    };
    dvec2(
        (w * scale).clamp(MASCOT_FBO_MIN_DIM, MASCOT_FBO_MAX_DIM),
        (h * scale).clamp(MASCOT_FBO_MIN_DIM, MASCOT_FBO_MAX_DIM),
    )
}

fn build_podium_disc(segments: usize, radius: f32, height: f32) -> (Vec<u32>, Vec<f32>) {
    let segs = segments.max(12);
    let safe_radius = radius.max(0.01);
    let mut vertices = Vec::with_capacity((segs * 2 + 2) * PBR_FLOATS_PER_VERTEX);
    let mut indices = Vec::with_capacity(segs * 12);

    let mut push_vert = |p: [f32; 3], n: [f32; 3]| {
        vertices.extend_from_slice(&[
            p[0], p[1], p[2], n[0], //
            n[1], n[2], 0.25, 0.5, //
            1.0, 1.0, 1.0, 1.0, //
            1.0, 0.0, 0.0, 1.0, //
        ]);
    };

    // Top center (0) and bottom center (1)
    push_vert([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    push_vert([0.0, -height, 0.0], [0.0, -1.0, 0.0]);

    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let x = safe_radius * a.cos();
        let z = safe_radius * a.sin();
        push_vert([x, 0.0, z], [0.0, 1.0, 0.0]);
        push_vert([x, -height, z], [x / safe_radius, -0.25, z / safe_radius]);
    }

    for i in 0..segs {
        let next = (i + 1) % segs;
        let t0 = 2 + (i as u32) * 2;
        let t1 = 2 + (next as u32) * 2;
        let b0 = t0 + 1;
        let b1 = t1 + 1;
        indices.extend_from_slice(&[0, t1, t0]);
        indices.extend_from_slice(&[1, b0, b1]);
        indices.extend_from_slice(&[t0, t1, b0, t1, b1, b0]);
    }

    (indices, vertices)
}

fn decode_texture_or_fallback(cx: &mut Cx, image_bytes: &[u8]) -> Texture {
    let decoded =
        ImageBuffer::from_jpg(image_bytes).or_else(|_| ImageBuffer::from_png(image_bytes));
    match decoded {
        Ok(buf) => buf.into_new_texture(cx),
        Err(_) => Texture::new_with_format(
            cx,
            TextureFormat::VecBGRAu8_32 {
                width: 1,
                height: 1,
                data: Some(vec![0xFF_FF_FF_FF]),
                updated: TextureUpdated::Full,
            },
        ),
    }
}

struct RenderRig {
    pass: DrawPass,
    draw_list: DrawList,
    color_texture: Texture,
    depth_texture: Texture,
    mascot_geom: Geometry,
    podium_geom: Geometry,
    mascot_texture: Texture,
}

impl RenderRig {
    fn new(cx: &mut Cx) -> Result<Self, String> {
        let glb = load_kaiyo_glb_assets()?;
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

        let mascot_texture = decode_texture_or_fallback(cx, &glb.image_bytes);
        let mascot_geom = Geometry::new(cx);
        mascot_geom.update(cx, glb.indices, glb.vertices);

        let (podium_idx, podium_verts) = build_podium_disc(44, 0.64, 0.055);
        let podium_geom = Geometry::new(cx);
        podium_geom.update(cx, podium_idx, podium_verts);

        Ok(Self {
            pass,
            draw_list: DrawList::new(cx),
            color_texture,
            depth_texture,
            mascot_geom,
            podium_geom,
            mascot_texture,
        })
    }
}

/// Interactive 360-degree anime `.glb` sneakerhead mascot rendered via Makepad PBR geometry.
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
    gpu_failed: bool,
    #[rust(true)]
    gpu_dirty: bool,
    #[rust]
    last_fbo_size: DVec2,
    #[rust]
    area: Area,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    active: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    last_time: Option<f64>,
    #[rust]
    anim_time: f64,

    // Smooth 360-degree turntable camera with momentum inertia.
    #[rust(-0.22)]
    orbit_yaw: f32,
    #[rust(0.09)]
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

    // Tap / Flex sneaker-showcase jump state.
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
    /// Enables or pauses the 3D loop when visibility or reduced-motion changes.
    pub(crate) fn set_active_with_motion(
        &mut self,
        cx: &mut Cx,
        active: bool,
        reduced_motion: bool,
    ) {
        let motion_changed = self.reduced_motion != reduced_motion;
        self.reduced_motion = reduced_motion;
        if self.active == active && !motion_changed {
            return;
        }
        self.active = active;
        if active && !reduced_motion && !self.gpu_failed {
            self.last_time = None;
            self.gpu_dirty = true;
            crate::perf::set_loop_active(crate::perf::LOOP_KICKS_3D, true);
            self.next_frame = cx.new_next_frame();
            self.area.redraw(cx);
        } else {
            self.dragging_uid = None;
            self.orbit_vel = 0.0;
            self.last_time = None;
            self.next_frame = NextFrame::default();
            crate::perf::set_loop_active(crate::perf::LOOP_KICKS_3D, false);
            if active && motion_changed {
                self.gpu_dirty = true;
                self.area.redraw(cx);
            }
        }
    }

    pub(crate) fn resume_if_active(&mut self, cx: &mut Cx) {
        if self.active && !self.reduced_motion && !self.gpu_failed && self.next_frame.0 == 0 {
            self.last_time = None;
            self.next_frame = cx.new_next_frame();
        }
    }

    /// Triggers Kaiyo's sneaker-flex jump and updates rapid-tap spin count.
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
        self.gpu_dirty = true;
        self.area.redraw(cx);
        (self.boop_count, dizzy)
    }

    fn ensure_gpu_resources(&mut self, cx: &mut Cx) {
        if self.gpu.is_none() && !self.gpu_failed {
            match RenderRig::new(cx) {
                Ok(rig) => {
                    self.gpu = Some(rig);
                    self.gpu_dirty = true;
                }
                Err(error) => {
                    eprintln!("KicksMascot3d disabled safely: {error}");
                    self.gpu_failed = true;
                }
            }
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
            let idle_secs = now - self.last_orbit_input_at;
            if !self.reduced_motion && (self.last_orbit_input_at == 0.0 || idle_secs > 2.4) {
                let ramp = if self.last_orbit_input_at == 0.0 {
                    1.0
                } else {
                    smoothstep01(((idle_secs - 2.4) / 1.4) as f32)
                };
                self.orbit_yaw = wrap_tau(self.orbit_yaw + 0.36 * ramp * dt);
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
        self.orbit_pitch = (self.orbit_pitch + dy * PITCH_SENSITIVITY).clamp(-0.26, 0.38);
        let inst_vel = (yaw_delta * 60.0).clamp(-14.0, 14.0);
        self.orbit_vel = self.orbit_vel * 0.55 + inst_vel * 0.45;
        self.last_orbit_input_at = now;
        self.gpu_dirty = true;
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
    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::Button;
        makepad_widgets::makepad_platform::a11y::set_string(
            &mut node.name,
            "3D Kaiyo mascot, drag to rotate or tap to flex",
        );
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
            let interacting = self.dragging_uid.is_some()
                || self.orbit_vel.abs() > 0.02
                || self.boop_started.is_some()
                || now < self.dizzy_until;
            if self.active && visible && !self.gpu_failed && (!self.reduced_motion || interacting) {
                if !interacting && crate::kicks_fx::is_ambient_paused(now) {
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(crate::perf::LOOP_KICKS_3D, false);
                    return;
                }
                if !interacting
                    && self
                        .last_time
                        .is_some_and(|prev| now - prev < crate::kicks_fx::AMBIENT_MIN_FRAME_SECS)
                {
                    self.next_frame = cx.new_next_frame();
                    return;
                }
                crate::perf::set_loop_active(crate::perf::LOOP_KICKS_3D, true);
                self.step_motion(now);
                self.gpu_dirty = true;
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
                crate::perf::set_loop_active(crate::perf::LOOP_KICKS_3D, false);
            }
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

        let aspect = (rect.size.x / rect.size.y).max(0.4) as f32;
        let cam_dist = 3.72f32;
        let pitch = self.orbit_pitch;
        let eye = vec3(0.0, 0.96 + cam_dist * pitch.sin(), cam_dist * pitch.cos());
        let target = vec3(0.0, 0.91, 0.0);
        let view = Mat4f::look_at(eye, target, vec3(0.0, 1.0, 0.0));
        let proj = Mat4f::perspective(34.0, aspect, 0.2, 24.0);

        let total_yaw = self.orbit_yaw + dizzy_u * TAU * 2.0;
        let lean_z = (self.orbit_vel * 0.024).clamp(-0.14, 0.14);
        let model_xform = Mat4f::mul(&mat_rot_z(lean_z), &mat_rot_y(total_yaw));
        let (squash_xz, squash_y) = flex_squash_factors(flex_u);
        let rebound = landing_rebound(flex_u);
        let is_dragging = if self.dragging_uid.is_some() {
            1.0
        } else {
            0.0
        };

        let Self {
            gpu,
            gpu_dirty,
            last_fbo_size,
            draw_mesh,
            blit,
            accent,
            anim_time,
            orbit_vel,
            orbit_pitch,
            ..
        } = self;

        if let Some(gpu) = gpu.as_mut() {
            let fbo_size = clamp_mascot_fbo_size(rect.size);
            let size_changed = (last_fbo_size.x - fbo_size.x).abs() > 1.0
                || (last_fbo_size.y - fbo_size.y).abs() > 1.0;
            if *gpu_dirty || size_changed {
                *last_fbo_size = fbo_size;
                *gpu_dirty = false;
                gpu.pass.set_size(cx.cx.cx, fbo_size);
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

                draw_mesh.draw_vars.set_texture(0, &gpu.mascot_texture);
                draw_mesh.accent = *accent;
                draw_mesh.anim_params = vec4(*anim_time as f32, flex_u, dizzy_u, rebound);
                draw_mesh.look_params = vec4(*orbit_vel, *orbit_pitch, is_dragging, 0.0);
                draw_mesh.depth_clip = 0.0;

                // 1. Cyber sneaker showcase podium ring beneath Kaiyo's sneakers
                draw_mesh.u_is_floor = 1.0;
                draw_mesh.rim_strength = 0.18;
                draw_mesh.scale = vec3(1.0, 1.0, 1.0);
                draw_mesh.transform = mat_rot_y(total_yaw);
                draw_mesh.draw_geometry(cx.cx, gpu.podium_geom.geometry_id());

                // 2. Sculpted UV-textured 3D Anime Kaiyo GLB mesh with squash-stretch volume
                draw_mesh.u_is_floor = 0.0;
                draw_mesh.rim_strength = 0.30;
                draw_mesh.scale = vec3(squash_xz, squash_y, squash_xz);
                draw_mesh.transform = model_xform;
                draw_mesh.draw_geometry(cx.cx, gpu.mascot_geom.geometry_id());

                gpu.draw_list.end(cx);
                cx.end_pass(&gpu.pass);
            }

            blit.draw_super.draw_vars.set_texture(0, &gpu.color_texture);
            blit.draw_super.draw_abs(cx, rect);
            cx.set_pass_area(&gpu.pass, blit.draw_super.area());
        }

        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

pub(crate) fn resume_if_active(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut mascot) = widget.borrow_mut::<KicksMascot3dWidget>() {
        mascot.resume_if_active(cx);
    }
}

pub(crate) fn set_active_with_motion(
    cx: &mut Cx,
    widget: &WidgetRef,
    active: bool,
    reduced_motion: bool,
) {
    if let Some(mut mascot) = widget.borrow_mut::<KicksMascot3dWidget>() {
        mascot.set_active_with_motion(cx, active, reduced_motion);
    }
}

pub(crate) fn trigger_boop(cx: &mut Cx, widget: &WidgetRef) -> Option<(u32, bool)> {
    widget
        .borrow_mut::<KicksMascot3dWidget>()
        .map(|mut mascot| mascot.trigger_boop(cx))
}

fn mat_rot_y(angle: f32) -> Mat4f {
    let (s, c) = angle.sin_cos();
    Mat4f {
        v: [
            c, 0.0, -s, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            s, 0.0, c, 0.0, //
            0.0, 0.0, 0.0, 1.0, //
        ],
    }
}

fn mat_rot_z(angle: f32) -> Mat4f {
    let (s, c) = angle.sin_cos();
    Mat4f {
        v: [
            c, s, 0.0, 0.0, //
            -s, c, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0, //
        ],
    }
}

fn wrap_tau(a: f32) -> f32 {
    let r = a % TAU;
    if r < 0.0 {
        r + TAU
    } else {
        r
    }
}

fn smoothstep01(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn flex_squash_factors(flex_u: f32) -> (f32, f32) {
    let u = flex_u.clamp(0.0, 1.0);
    if u <= 0.0 || u >= 1.0 {
        return (1.0, 1.0);
    }
    let dy = if u < 0.22 {
        -0.065 * (u / 0.22 * std::f32::consts::PI).sin()
    } else if u < 0.72 {
        let air = (u - 0.22) / 0.50;
        0.068 * (air * std::f32::consts::PI).sin()
    } else {
        let land = (u - 0.72) / 0.28;
        -0.048 * (land * std::f32::consts::PI).sin()
    };
    let y_scale = 1.0 + dy;
    let xz_scale = (1.0 - dy * 0.52).clamp(0.92, 1.08);
    (xz_scale, y_scale)
}

fn landing_rebound(flex_u: f32) -> f32 {
    let u = flex_u.clamp(0.0, 1.0);
    if !(0.68..1.0).contains(&u) {
        return 0.0;
    }
    let phase = (u - 0.68) / 0.32;
    (phase * std::f32::consts::PI).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_anime_glb_decodes_mesh_and_texture() {
        let glb = load_kaiyo_glb_assets().expect("kaiyo_mascot.glb should decode");
        assert!(!glb.indices.is_empty());
        assert_eq!(glb.indices.len() % 3, 0);
        assert!(glb.vertices.len() >= 1000 * PBR_FLOATS_PER_VERTEX);
        assert_eq!(glb.vertices.len() % PBR_FLOATS_PER_VERTEX, 0);
        assert!(glb.image_bytes.len() > 10_000);
        let decoded =
            ImageBuffer::from_jpg(&glb.image_bytes).expect("embedded JPEG texture decodes");
        assert!(decoded.width >= 512 && decoded.height >= 256);
    }

    #[test]
    fn podium_disc_packs_valid_pbr_vertices() {
        let (indices, vertices) = build_podium_disc(32, 0.64, 0.055);
        assert_eq!(indices.len() % 3, 0);
        assert_eq!(vertices.len() % PBR_FLOATS_PER_VERTEX, 0);
        let vertex_count = (vertices.len() / PBR_FLOATS_PER_VERTEX) as u32;
        assert!(indices.iter().all(|&idx| idx < vertex_count));
    }

    #[test]
    fn flex_squash_preserves_rest_and_rebounds() {
        assert_eq!(flex_squash_factors(0.0), (1.0, 1.0));
        assert_eq!(flex_squash_factors(1.0), (1.0, 1.0));
        let (crouch_xz, crouch_y) = flex_squash_factors(0.11);
        assert!(crouch_xz > 1.0 && crouch_y < 1.0);
        let (air_xz, air_y) = flex_squash_factors(0.47);
        assert!(air_xz < 1.0 && air_y > 1.0);
        assert!(landing_rebound(0.84) > 0.8);
        assert_eq!(landing_rebound(0.2), 0.0);
    }

    #[test]
    fn clamp_mascot_fbo_size_bounds_huge_tiny_and_non_finite_rects() {
        let huge = clamp_mascot_fbo_size(dvec2(1080.0, 2160.0));
        assert!((huge.y - MASCOT_FBO_MAX_DIM).abs() < 0.01);
        assert!((huge.x - 192.0).abs() < 0.01);

        let tiny = clamp_mascot_fbo_size(dvec2(4.0, 0.0));
        assert_eq!(tiny.x, MASCOT_FBO_MIN_DIM);
        assert_eq!(tiny.y, MASCOT_FBO_MIN_DIM);

        let nan = clamp_mascot_fbo_size(dvec2(f64::NAN, f64::INFINITY));
        assert_eq!(nan.x, MASCOT_FBO_MIN_DIM);
        assert_eq!(nan.y, MASCOT_FBO_MIN_DIM);
    }
}
