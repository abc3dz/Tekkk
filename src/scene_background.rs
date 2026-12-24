use crate::scene_cpn::*;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

// ==== จูนตรงนี้ ====
const TEX_W: u32 = 2048;
const TEX_H: u32 = 1024;
const SEED: u32 = 0x0B10B; // เปลี่ยนเลข = ลายดวงใหม่ทั้งชุด
const CLUSTER_COUNT: u32 = 14;
const LONE_DOT_COUNT: u32 = 140;
const BLOB_COLOR: [f32; 3] = [10.0, 6.0, 16.0];

const ALL_SCENES: [GameScene; 10] = [
    GameScene::LoadingHub,
    GameScene::Hub,
    GameScene::LoadingDesert,
    GameScene::Desert,
    GameScene::LoadingFloatingIsland,
    GameScene::FloatingIsland,
    GameScene::LoadingLagoon,
    GameScene::Lagoon,
    GameScene::LoadingVolcano,
    GameScene::Volcano,
];

// Loading* ใช้สีเดียวกับฉากปลายทาง → วาร์ปแล้วสีไม่กระตุกตอนจอโหลด
fn scene_background_color(scene: GameScene) -> Color {
    match scene {
        GameScene::LoadingHub | GameScene::Hub => Color::srgb(0.47, 0.68, 0.90),
        GameScene::LoadingDesert | GameScene::Desert => Color::srgb(0.82, 0.47, 0.20),
        GameScene::LoadingFloatingIsland | GameScene::FloatingIsland => {
            Color::srgb(0.46, 0.38, 0.82)
        }
        GameScene::LoadingLagoon | GameScene::Lagoon => Color::srgb(0.04, 0.33, 0.38),
        GameScene::LoadingVolcano | GameScene::Volcano => Color::srgb(0.16, 0.04, 0.03),
    }
}

// ทุกฉากที่ไม่ใช่ Hub = มิติลี้ลับ → โดมม่วงโชว์
fn is_mystic(scene: GameScene) -> bool {
    !matches!(scene, GameScene::Hub | GameScene::LoadingHub)
}

fn apply_background(scene: Res<State<GameScene>>, mut clear: ResMut<ClearColor>) {
    clear.0 = scene_background_color(*scene.get());
}

// ==== ตัวเจน texture (เหมือนคำตอบก่อน ยกมาทั้งก้อน) ====

struct Rng(u32);
impl Rng {
    fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let mut z = self.0;
        z = (z ^ (z >> 15)).wrapping_mul(z | 1);
        z ^= z.wrapping_add((z ^ (z >> 7)).wrapping_mul(z | 61));
        ((z ^ (z >> 14)) as f32) / 4_294_967_296.0
    }
    fn gauss(&mut self) -> f32 {
        (self.next_f32() + self.next_f32() + self.next_f32() - 1.5) * 1.6
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn draw_blob(pixels: &mut [u8], cx: f32, cy: f32, r: f32) {
    let soft = (r * 0.3).max(1.5);
    let x0 = (cx - r - soft).floor() as i32;
    let x1 = (cx + r + soft).ceil() as i32;
    let y0 = ((cy - r - soft).floor() as i32).max(0);
    let y1 = ((cy + r + soft).ceil() as i32).min(TEX_H as i32 - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            let a = 1.0 - smoothstep(r - soft, r + soft, d);
            if a <= 0.0 {
                continue;
            }
            let wx = x.rem_euclid(TEX_W as i32) as u32; // wrap ซ้าย-ขวา ไร้รอยต่อ
            let i = ((y as u32 * TEX_W + wx) * 4) as usize;
            for c in 0..3 {
                let dst = pixels[i + c] as f32;
                pixels[i + c] = (dst + (BLOB_COLOR[c] - dst) * a).round() as u8;
            }
        }
    }
}

fn generate_mystic_texture() -> Image {
    let mut pixels = vec![0u8; (TEX_W * TEX_H * 4) as usize];

    for y in 0..TEX_H {
        let t = y as f32 / TEX_H as f32;
        let r = (86.0 + (26.0 - 86.0) * t) as u8;
        let g = (40.0 + (10.0 - 40.0) * t) as u8;
        let b = (140.0 + (46.0 - 140.0) * t) as u8;
        for x in 0..TEX_W {
            let i = ((y * TEX_W + x) * 4) as usize;
            pixels[i] = r;
            pixels[i + 1] = g;
            pixels[i + 2] = b;
            pixels[i + 3] = 255;
        }
    }

    let mut rng = Rng(SEED);

    for _ in 0..CLUSTER_COUNT {
        let cx = rng.next_f32() * TEX_W as f32;
        let cy = TEX_H as f32 * (0.12 + 0.76 * rng.next_f32()); // เลี่ยงขั้วโดม
        let spread = 30.0 + rng.next_f32() * 120.0;
        let count = 6 + (rng.next_f32() * 18.0) as u32;
        for _ in 0..count {
            let x = cx + rng.gauss() * spread;
            let y = cy + rng.gauss() * spread * 0.6;
            let radius = 2.0 + rng.next_f32().powi(3) * 60.0; // เล็กเยอะ ใหญ่บ้าง
            draw_blob(&mut pixels, x, y, radius);
        }
    }

    for _ in 0..LONE_DOT_COUNT {
        let x = rng.next_f32() * TEX_W as f32;
        let y = rng.next_f32() * TEX_H as f32;
        let radius = 1.0 + rng.next_f32().powi(2) * 7.0;
        draw_blob(&mut pixels, x, y, radius);
    }

    let mut image = Image::new(
        Extent3d {
            width: TEX_W,
            height: TEX_H,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

const BG_OVERSCAN: f32 = 1.5; // ขยายเผื่อหมุน แล้วมุมจอไม่โหว่ (√2 ≈ 1.414)

fn spawn_background_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,                              // วาดก่อนกล้องหลักเสมอ
            clear_color: ClearColorConfig::Default, // กิน ClearColor รายฉากที่ตั้งไว้
            ..default()
        },
        RenderLayers::layer(1), // เห็นเฉพาะเลเยอร์ 1 → ไม่เผลอวาดอย่างอื่นในฉาก
        BackgroundCamera,
    ));
}

fn spawn_background_sprite(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let texture = images.add(generate_mystic_texture());
    commands.spawn((
        Sprite::from_image(texture),
        RenderLayers::layer(1),
        MysticBackground,
        Visibility::Hidden, // เริ่มที่ LoadingHub
    ));
}

// ยืด sprite ให้เต็มจอ (ตามขนาดหน้าต่าง) + หมุนช้าๆ ให้มิติลี้ลับเหมือนกำลังหายใจ
fn background_fit_and_drift(
    time: Res<Time>,
    windows: Query<&Window>,
    images: Res<Assets<Image>>,
    mut q: Query<(&mut Transform, &Sprite), With<MysticBackground>>,
) {
    let Ok(window) = windows.single() else { return };
    let (w, h) = (window.width(), window.height());
    for (mut tf, sprite) in &mut q {
        let Some(img) = images.get(&sprite.image) else {
            continue;
        };
        let size = img.size_f32();
        tf.scale = Vec3::new(w / size.x * BG_OVERSCAN, h / size.y * BG_OVERSCAN, 1.0);
        tf.rotate_z(0.008 * time.delta_secs());
    }
}

// กล้องหลักห้ามทาสีพื้นหลังตัวเองทับกล้อง bg
fn disable_main_camera_clear(mut q: Query<&mut Camera, Added<Camera3d>>) {
    for mut cam in &mut q {
        cam.clear_color = ClearColorConfig::None;
    }
}

fn update_background_visibility(
    scene: Res<State<GameScene>>,
    mut q: Query<&mut Visibility, With<MysticBackground>>,
) {
    let show = is_mystic(*scene.get());
    for mut v in &mut q {
        *v = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub struct SceneBackgroundPlugin;

impl Plugin for SceneBackgroundPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(scene_background_color(GameScene::LoadingHub)))
            .add_systems(Startup, (spawn_background_camera, spawn_background_sprite))
            .add_systems(
                Update,
                (background_fit_and_drift, disable_main_camera_clear),
            );

        for scene in ALL_SCENES {
            app.add_systems(
                OnEnter(scene),
                (apply_background, update_background_visibility),
            );
        }
    }
}
