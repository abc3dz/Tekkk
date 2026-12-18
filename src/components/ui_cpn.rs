use bevy::prelude::*;

#[derive(Resource)]
pub struct GameFonts {
    pub abc3dz: Handle<Font>,
}

pub fn load_fonts(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(GameFonts {
        abc3dz: asset_server.load("fonts/abc3dz.ttf"),
    });
}

// Resource สำหรับเก็บภาษาก่อนหน้า เพื่อเช็คว่ามีการเปลี่ยนภาษาหรือไม่
#[derive(Resource, Default)]
pub struct PreviousLanguage(pub Language);

// ==========================================
// LANGUAGE — เหลือ 2 ภาษา: อังกฤษ / ไทย
// ==========================================
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English,
    Thai,
}

impl Language {
    /// สลับภาษา — มีแค่ 2 ภาษา ปุ่มซ้าย/ขวา/confirm เลยใช้ตัวเดียวกันหมด
    pub fn next(self) -> Self {
        match self {
            Language::English => Language::Thai,
            Language::Thai => Language::English,
        }
    }
}

#[derive(Resource, Default)]
pub struct Localization {
    pub current: Language,
}

impl Localization {
    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        for &(k, en, th) in TEXTS {
            if k == key {
                return match self.current {
                    Language::English => en,
                    Language::Thai => th,
                };
            }
        }
        key // หา key ไม่เจอ → คืน key เดิม กลับมาเห็นบนจอปุ๊บรู้ว่าลืมเพิ่มคำแปล
    }
}

// ตารางคำแปล (key, English, ไทย) — เพิ่มคำใหม่ = เพิ่ม 1 บรรทัด จบ
// ข้อความ *_label มีช่องว่างท้ายตั้งใจ เพราะมี TextSpan ค่าตัวเลขต่อท้ายทันที
const TEXTS: &[(&str, &str, &str)] = &[
    // --- หน้าสถานะผู้เล่น ---
    ("player_status_title", "PLAYER STATUS", "สถานะผู้เล่น"),
    ("hp_label", "HP: ", "เลือด: "),
    ("mp_label", "MP: ", "มานา: "),
    ("atk_label", "ATK: ", "โจมตี: "),
    ("def_label", "DEF: ", "ป้องกัน: "),
    ("crit_rate_label", "Critical Rate: ", "ความถี่คริ: "),
    ("crit_dmg_label", "Critical Damage: ", "ความแรงคริ: "),
    ("element_label", "Element: ", "ธาตุ: "),
    ("element_exp_title", "ELEMENT EXP", "ประสบการณ์ธาตุ"),
    ("water_label", "Water: ", "น้ำ: "),
    ("fire_label", "Fire: ", "ไฟ: "),
    ("wind_label", "Wind: ", "ลม: "),
    ("earth_label", "Earth: ", "ดิน: "),
    ("inw_label", "Inw: ", "เทพ: "),
    // --- หน้า Controls ---
    (
        "controls_title",
        "CONTROLS\nKeyboard / Gamepad",
        "การควบคุม\nคีย์บอร์ด / เกมแพด",
    ),
    ("move_label", "Move", "เคลื่อนที่"),
    ("jump_label", "Jump", "กระโดด"),
    ("attack_label", "Attack", "โจมตี"),
    ("dash_label", "Dash", "พุ่งหลบ"),
    ("power_label", "Power", "พลังพิเศษ"),
    ("status_label", "Status", "สถานะ"),
    ("controls_label", "Controls", "การควบคุม"),
    // --- เมนู Guardian / ฝึกซ้อม ---
    ("basic_practice", "Basic Practice", "ฝึกพื้นฐาน"),
    ("advanced_practice", "Advanced Practice", "ฝึกขั้นสูง"),
    ("full_hp_mana", "Full HP / Mana", "เติมเลือด / มานา"),
    ("stop_practice", "Stop Practice", "หยุดการฝึก"),
    (
        "redistribute_elements",
        "Redistribute Elements (via Neutral Pool)",
        "จัดสรรธาตุใหม่ (ผ่านค่ากลาง)",
    ),
    ("neutral_pool", "Neutral Pool", "ค่ากลาง"),
    // --- ชื่อธาตุ ---
    ("water", "Water", "น้ำ"),
    ("fire", "Fire", "ไฟ"),
    ("wind", "Wind", "ลม"),
    ("earth", "Earth", "ดิน"),
    ("inw", "Inw", "เทพ"),
    ("neutral", "-", "-"),
    // --- Pause Menu ---
    ("paused", "PAUSED", "พักเกม"),
    ("save", "SAVE", "บันทึก"),
    ("load", "LOAD", "โหลดเกม"),
    ("settings", "SETTINGS", "ตั้งค่า"),
    ("resume", "RESUME", "เล่นต่อ"),
    // --- Settings ---
    ("settings_title", "SETTINGS", "ตั้งค่า"),
    ("resolution", "RESOLUTION", "ความละเอียด"),
    ("display_mode", "DISPLAY MODE", "โหมดการแสดงผล"),
    ("master_volume", "MASTER VOLUME", "ระดับเสียง"),
    ("language", "LANGUAGE", "ภาษา"),
    ("apply", "APPLY", "นำไปใช้"),
    ("back", "BACK", "กลับ"),
    ("attack_element", "Attack Element", "ธาตุโจมตี"),
    ("fullscreen", "Fullscreen", "เต็มหน้าจอ"),
    ("borderless", "Borderless", "ไร้ขอบเขต"),
    ("windowed", "Windowed", "หน้าต่าง"),
    ("lang_en", "English", "ภาษาอังกฤษ"),
    ("lang_th", "Thai", "ภาษาไทย"),
    // --- Guardian: Controls ---
    ("guardian_controls_title", "CONTROLS", "การควบคุม"),
    ("guardian_controls_menu_title", "Left Menu", "เมนูซ้าย"),
    (
        "guardian_controls_menu_up",
        "W / ArrowUp / DPadUp = Up",
        "W / ArrowUp / DPadUp = ขึ้น",
    ),
    (
        "guardian_controls_menu_down",
        "S / ArrowDown / DPadDown = Down",
        "S / ArrowDown / DPadDown = ลง",
    ),
    (
        "guardian_controls_menu_confirm",
        "Space / South = Confirm",
        "Space / South = ยืนยัน",
    ),
    (
        "guardian_controls_menu_switch_alloc",
        "Tab / Select = Switch to Allocation Panel",
        "Tab / Select = สลับไปแผงจัดสรรธาตุ",
    ),
    (
        "guardian_controls_menu_close",
        "Esc / Start = Close dialog",
        "Esc / Start = ปิดหน้าต่าง",
    ),
    // --- Guardian: แผงจัดสรรธาตุ ---
    (
        "guardian_controls_alloc_title",
        "Element Allocation Panel",
        "แผงจัดสรรธาตุ",
    ),
    (
        "guardian_controls_alloc_up",
        "W / ArrowUp / DPadUp = Select element (Up)",
        "W / ArrowUp / DPadUp = เลือกธาตุ (ขึ้น)",
    ),
    (
        "guardian_controls_alloc_down",
        "S / ArrowDown / DPadDown = Select element (Down)",
        "S / ArrowDown / DPadDown = เลือกธาตุ (ลง)",
    ),
    (
        "guardian_controls_alloc_increase",
        "U / RightTrigger = Increase element value",
        "U / RightTrigger = เพิ่มค่าธาตุ",
    ),
    (
        "guardian_controls_alloc_decrease",
        "E / LeftTrigger = Decrease element value",
        "E / LeftTrigger = ลดค่าธาตุ",
    ),
    (
        "guardian_controls_alloc_atk_left",
        "A / ArrowLeft / DPadLeft = Select left attack element",
        "A / ArrowLeft / DPadLeft = เลือกธาตุโจมตีซ้าย",
    ),
    (
        "guardian_controls_alloc_atk_right",
        "D / ArrowRight / DPadRight = Select right attack element",
        "D / ArrowRight / DPadRight = เลือกธาตุโจมตีขวา",
    ),
    (
        "guardian_controls_alloc_confirm",
        "Enter / East = Confirm attack element",
        "Enter / East = ยืนยันธาตุโจมตี",
    ),
    (
        "guardian_controls_alloc_switch_menu",
        "Tab / Select = Switch back to menu",
        "Tab / Select = สลับกลับเมนู",
    ),
    ("element_allocation", "Element Allocation", "จัดสรรธาตุ"),
    (
        "alloc_window_title",
        "Element Allocation Window",
        "หน้าต่างจัดสรรธาตุ",
    ),
    (
        "element_bonus_title",
        "Bonus per 10 Element Points",
        "โบนัสที่ได้รับต่อธาตุ 10 แต้ม",
    ),
    ("elemental_per_10", "Elemental", "ธาตุ"),
    (
        "guardian_controls_alloc_close",
        "Close Allocation Window: Esc / Start",
        "ปิดหน้าต่างจัดสรร: Esc / Start",
    ),
    // --- Exit Game ---
    ("exit_game_title", "EXIT GAME", "ออกจากเกม"),
    (
        "exit_game_question",
        "Do you want to quit the game?",
        "คุณต้องการออกจากเกมหรือไม่?",
    ),
    ("yes", "YES", "ใช่"),
    ("no", "NO", "ไม่"),
    (
        "see_u",
        "Thanks for playing! See you again in the next update.",
        "ขอบคุณที่ทดลองเล่น แล้วเจอกันใหม่ในอัปเดตครั้งหน้า",
    ),
];

pub fn setup_localization(mut commands: Commands) {
    commands.insert_resource(Localization::default());
}
