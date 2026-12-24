// src/design/tokens.rs

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ColorTokens {
    pub bg_default: String, // #0A0B0F
    pub bg_panel: String,   // #11131A
    pub bg_elevated: String, // #171A23
    pub border_default: String, // #232735
    pub border_active: String, // #7C5CFF
    pub text_primary: String, // #EEF0F6
    pub text_secondary: String, // #8A91A5
    pub text_chord: String, // #58A6FF
    pub accent_primary: String, // #7C5CFF
    pub accent_secondary: String, // #00D4FF
    pub accent_soft: String, // rgba(124,92,255,0.15)
    pub accent_on_text: String, // #C9BCFF
}

#[derive(Debug, Clone)]
pub struct RadiusTokens {
    pub sm: u32, // 10px
    pub md: u32, // 14px
    pub pill: u32, // 999px
    pub logo: u32, // 10px
}

#[derive(Debug, Clone)]
pub struct SpacingTokens {
    pub zero: f32,
    pub one: f32, // 4px
    pub two: f32, // 8px
    pub three: f32, // 12px
    pub four: f32, // 16px
    pub five: f32, // 20px
    pub six: f32, // 24px
    pub seven: f32, // 28px
    pub eight: f32, // 32px
    pub ten: f32, // 40px
    pub fourteen: f32, // 56px
    pub twenty: f32, // 80px
}

#[derive(Debug, Clone)]
pub struct TypographyTokens {
    pub display_h1: (String, u32, f32, f32, f32, f32), // Font, Weight, Size, LineHeight, Tracking
    pub display_logo: (String, u32, f32, f32, f32, f32),
    pub body_lg: (String, u32, f32, f32, f32, f32),
    pub body_md: (String, u32, f32, f32, f32, f32),
    pub body_sm: (String, u32, f32, f32, f32, f32),
    pub label_tag: (String, u32, f32, f32, f32, f32),
    pub label_section: (String, u32, f32, f32, f32, f32),
    pub label_eyebrow: (String, u32, f32, f32, f32, f32),
}

#[derive(Debug, Clone)]
pub struct ElevationTokens {
    pub header: String, // backdrop-blur(12px) + bg/panel @ 90%
    pub panel: String, // none (flat, uses border)
}

#[derive(Debug, Clone)]
pub struct IconTokens {
    pub size: u32,
    pub stroke: f32,
    pub cap: String, // round · Join: round
}

#[derive(Debug, Clone)]
pub struct DesignTokens {
    pub colors: ColorTokens,
    pub radii: RadiusTokens,
    pub spacing: SpacingTokens,
    pub typography: TypographyTokens,
    pub elevation: ElevationTokens,
    pub icon: IconTokens,
}

// Global instance for easy access
pub fn get_tokens() -> DesignTokens {
    DesignTokens {
        colors: ColorTokens {
            bg_default: "#0A0B0F".to_string(),
            bg_panel: "#11131A".to_string(),
            bg_elevated: "#171A23".to_string(),
            border_default: "#232735".to_string(),
            border_active: "#7C5CFF".to_string(),
            text_primary: "#EEF0F6".to_string(),
            text_secondary: "#8A91A5".to_string(),
            text_chord: "#58A6FF".to_string(),
            accent_primary: "#7C5CFF".to_string(),
            accent_secondary: "#00D4FF".to_string(),
            accent_soft: "rgba(124,92,255,0.15)".to_string(),
            accent_on_text: "#C9BCFF".to_string(),
        },
        radii: RadiusTokens {
            sm: 10,
            md: 14,
            pill: 999,
            logo: 10,
        },
        spacing: SpacingTokens {
            zero: 0.0,
            one: 4.0,
            two: 8.0,
            three: 12.0,
            four: 16.0,
            five: 20.0,
            six: 24.0,
            seven: 28.0,
            eight: 32.0,
            ten: 40.0,
            fourteen: 56.0,
            twenty: 80.0,
        },
        typography: TypographyTokens {
            display_h1: ("Inter".to_string(), 700, 25.6, 1.2, -0.03, "-0.02em".to_string()),
            display_logo: ("Inter".to_string(), 700, 19.2, 1.0, -0.02, "-0.02em".to_string()),
            body_lg: ("Inter".to_string(), 400, 16.0, 1.6, 0.0, "0".to_string()),
            body_md: ("Inter".to_string(), 400, 14.4, 1.5, 0.0, "0".to_string()),
            body_sm: ("Inter".to_string(), 400, 13.1, 1.4, 0.0, "0".to_string()),
            label_tag: ("Inter".to_string(), 700, 11.5, 1.3, 0.02, "0.02em".to_string()),
            label_section: ("Inter".to_string(), 700, 12.5, 1.2, 0.06, "0.06em".to_string()),
            label_eyebrow: ("Inter".to_string(), 700, 12.0, 1.2, 0.08, "0.08em".to_string()),
        },
        elevation: ElevationTokens {
            header: "backdrop-blur(12px) + bg/panel @ 90%".to_string(),
            panel: "none (flat, uses border)".to_string(),
        },
        icon: IconTokens {
            size: 24,
            stroke: 1.8,
            cap: "round · Join: round".to_string(),
        },
    }
}