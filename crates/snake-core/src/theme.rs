use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeId {
    NokiaLcd,
    AmberTerminal,
    CyberMint,
    PocketSlate,
}

impl ThemeId {
    pub const ALL: [ThemeId; 4] = [
        ThemeId::NokiaLcd,
        ThemeId::AmberTerminal,
        ThemeId::CyberMint,
        ThemeId::PocketSlate,
    ];

    pub fn next(self) -> Self {
        match self {
            ThemeId::NokiaLcd => ThemeId::AmberTerminal,
            ThemeId::AmberTerminal => ThemeId::CyberMint,
            ThemeId::CyberMint => ThemeId::PocketSlate,
            ThemeId::PocketSlate => ThemeId::NokiaLcd,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ThemeId::NokiaLcd => "Nokia 3310 LCD",
            ThemeId::AmberTerminal => "Amber CRT",
            ThemeId::CyberMint => "Cyber Mint",
            ThemeId::PocketSlate => "Pocket Slate",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetroTheme {
    pub id: ThemeId,
    pub shell_bg: [u8; 3],
    pub bezel_bg: [u8; 3],
    pub screen_bg: [u8; 3],
    pub grid_line: [u8; 3],
    pub snake_head: [u8; 3],
    pub snake_body: [u8; 3],
    pub food: [u8; 3],
    pub bonus_food: [u8; 3],
    pub text_primary: [u8; 3],
    pub text_muted: [u8; 3],
    pub accent: [u8; 3],
}

impl RetroTheme {
    pub fn from_id(id: ThemeId) -> Self {
        match id {
            ThemeId::NokiaLcd => Self {
                id,
                shell_bg: [34, 41, 56],
                bezel_bg: [22, 27, 38],
                screen_bg: [155, 188, 15],
                grid_line: [139, 172, 15],
                snake_head: [15, 56, 15],
                snake_body: [48, 98, 48],
                food: [15, 56, 15],
                bonus_food: [25, 72, 25],
                text_primary: [15, 56, 15],
                text_muted: [48, 98, 48],
                accent: [120, 165, 25],
            },
            ThemeId::AmberTerminal => Self {
                id,
                shell_bg: [36, 28, 22],
                bezel_bg: [20, 14, 10],
                screen_bg: [26, 16, 4],
                grid_line: [46, 28, 8],
                snake_head: [255, 196, 48],
                snake_body: [214, 132, 18],
                food: [255, 92, 56],
                bonus_food: [255, 232, 128],
                text_primary: [255, 184, 36],
                text_muted: [168, 108, 24],
                accent: [255, 156, 24],
            },
            ThemeId::CyberMint => Self {
                id,
                shell_bg: [18, 24, 34],
                bezel_bg: [12, 16, 24],
                screen_bg: [10, 22, 20],
                grid_line: [18, 40, 36],
                snake_head: [110, 255, 200],
                snake_body: [42, 204, 148],
                food: [255, 88, 132],
                bonus_food: [255, 214, 72],
                text_primary: [190, 255, 230],
                text_muted: [88, 164, 140],
                accent: [64, 236, 176],
            },
            ThemeId::PocketSlate => Self {
                id,
                shell_bg: [48, 54, 66],
                bezel_bg: [30, 35, 44],
                screen_bg: [216, 222, 212],
                grid_line: [194, 202, 190],
                snake_head: [24, 28, 36],
                snake_body: [64, 72, 86],
                food: [184, 48, 56],
                bonus_food: [42, 104, 176],
                text_primary: [24, 28, 36],
                text_muted: [88, 96, 110],
                accent: [92, 108, 134],
            },
        }
    }
}
