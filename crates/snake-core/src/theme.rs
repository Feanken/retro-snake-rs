use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeId {
    NokiaLcd,
    AmberTerminal,
    CyberMint,
    PocketSlate,
    GameBoyPocket,
    VirtualRed,
}

impl ThemeId {
    pub const ALL: [ThemeId; 6] = [
        ThemeId::NokiaLcd,
        ThemeId::AmberTerminal,
        ThemeId::CyberMint,
        ThemeId::PocketSlate,
        ThemeId::GameBoyPocket,
        ThemeId::VirtualRed,
    ];

    pub fn next(self) -> Self {
        match self {
            ThemeId::NokiaLcd => ThemeId::AmberTerminal,
            ThemeId::AmberTerminal => ThemeId::CyberMint,
            ThemeId::CyberMint => ThemeId::PocketSlate,
            ThemeId::PocketSlate => ThemeId::GameBoyPocket,
            ThemeId::GameBoyPocket => ThemeId::VirtualRed,
            ThemeId::VirtualRed => ThemeId::NokiaLcd,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ThemeId::NokiaLcd => "Nokia 3310 LCD",
            ThemeId::AmberTerminal => "Amber CRT",
            ThemeId::CyberMint => "Cyber Mint",
            ThemeId::PocketSlate => "Pocket Slate",
            ThemeId::GameBoyPocket => "GameBoy Pocket",
            ThemeId::VirtualRed => "Virtual Red",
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
            ThemeId::GameBoyPocket => Self {
                id,
                shell_bg: [188, 188, 182],
                bezel_bg: [84, 88, 92],
                screen_bg: [198, 204, 184],
                grid_line: [176, 182, 162],
                snake_head: [26, 30, 26],
                snake_body: [78, 84, 72],
                food: [44, 48, 42],
                bonus_food: [108, 114, 98],
                text_primary: [26, 30, 26],
                text_muted: [92, 98, 86],
                accent: [122, 130, 112],
            },
            ThemeId::VirtualRed => Self {
                id,
                shell_bg: [28, 10, 14],
                bezel_bg: [16, 6, 8],
                screen_bg: [18, 2, 4],
                grid_line: [44, 8, 12],
                snake_head: [255, 52, 52],
                snake_body: [188, 24, 32],
                food: [255, 168, 72],
                bonus_food: [255, 224, 120],
                text_primary: [255, 68, 68],
                text_muted: [152, 28, 36],
                accent: [232, 42, 52],
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_cycle_visits_all_themes_and_returns_to_start() {
        let mut current = ThemeId::NokiaLcd;
        let mut visited = Vec::new();
        for _ in 0..ThemeId::ALL.len() {
            visited.push(current);
            let theme = RetroTheme::from_id(current);
            assert_eq!(theme.id, current);
            assert!(!current.name().is_empty());
            current = current.next();
        }
        assert_eq!(current, ThemeId::NokiaLcd);
        assert_eq!(visited.len(), ThemeId::ALL.len());
    }
}
