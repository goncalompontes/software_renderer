use glam::{Vec3, Vec3A};
use rand::random;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

// =============================================================================
// FLOATING POINT COLOR (Primary type for calculations)
// =============================================================================

/// Color in floating-point [0.0, 1.0] range (can exceed for HDR)
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub(crate) fn to_u32(&self) -> u32 {
        let [r, g, b, a] = self.to_u8();
        (r as u32) << 24 | (g as u32) << 16 | (b as u32) << 8 | (a as u32)
    }
}

impl Color {
    // =========================================================================
    // BASIC COLORS
    // =========================================================================
    pub const BLACK: Self = Self::rgb_const(0.0, 0.0, 0.0);
    pub const WHITE: Self = Self::rgb_const(1.0, 1.0, 1.0);
    pub const TRANSPARENT: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

    // =========================================================================
    // PRIMARY COLORS
    // =========================================================================
    pub const RED: Self = Self::rgb_const(1.0, 0.0, 0.0);
    pub const GREEN: Self = Self::rgb_const(0.0, 1.0, 0.0);
    pub const BLUE: Self = Self::rgb_const(0.0, 0.0, 1.0);

    // =========================================================================
    // SECONDARY COLORS
    // =========================================================================
    pub const YELLOW: Self = Self::rgb_const(1.0, 1.0, 0.0);
    pub const CYAN: Self = Self::rgb_const(0.0, 1.0, 1.0);
    pub const MAGENTA: Self = Self::rgb_const(1.0, 0.0, 1.0);

    // =========================================================================
    // TERTIARY COLORS
    // =========================================================================
    pub const ORANGE: Self = Self::rgb_const(1.0, 0.5, 0.0);
    pub const CHARTREUSE: Self = Self::rgb_const(0.5, 1.0, 0.0);
    pub const SPRING_GREEN: Self = Self::rgb_const(0.0, 1.0, 0.5);
    pub const AZURE: Self = Self::rgb_const(0.0, 0.5, 1.0);
    pub const VIOLET: Self = Self::rgb_const(0.5, 0.0, 1.0);
    pub const ROSE: Self = Self::rgb_const(1.0, 0.0, 0.5);

    // =========================================================================
    // GRAYS
    // =========================================================================
    pub const GRAY: Self = Self::rgb_const(0.5, 0.5, 0.5);
    pub const DARK_GRAY: Self = Self::rgb_const(0.25, 0.25, 0.25);
    pub const LIGHT_GRAY: Self = Self::rgb_const(0.75, 0.75, 0.75);
    pub const DIM_GRAY: Self = Self::rgb_const(0.4, 0.4, 0.4);
    pub const SILVER: Self = Self::rgb_const(0.75, 0.75, 0.75);
    pub const GAINSBORO: Self = Self::rgb_const(0.86, 0.86, 0.86);

    // =========================================================================
    // REDS
    // =========================================================================
    pub const DARK_RED: Self = Self::rgb_const(0.545, 0.0, 0.0);
    pub const LIGHT_RED: Self = Self::rgb_const(1.0, 0.6, 0.6);
    pub const CRIMSON: Self = Self::rgb_const(0.863, 0.078, 0.235);
    pub const FIREBRICK: Self = Self::rgb_const(0.698, 0.133, 0.133);
    pub const INDIAN_RED: Self = Self::rgb_const(0.804, 0.361, 0.361);
    pub const SALMON: Self = Self::rgb_const(0.980, 0.502, 0.447);
    pub const LIGHT_SALMON: Self = Self::rgb_const(1.0, 0.627, 0.478);
    pub const DARK_SALMON: Self = Self::rgb_const(0.914, 0.588, 0.478);
    pub const CORAL: Self = Self::rgb_const(1.0, 0.498, 0.314);
    pub const TOMATO: Self = Self::rgb_const(1.0, 0.388, 0.278);
    pub const MAROON: Self = Self::rgb_const(0.502, 0.0, 0.0);

    // =========================================================================
    // ORANGES
    // =========================================================================
    pub const DARK_ORANGE: Self = Self::rgb_const(1.0, 0.549, 0.0);
    pub const LIGHT_ORANGE: Self = Self::rgb_const(1.0, 0.8, 0.6);
    pub const ORANGE_RED: Self = Self::rgb_const(1.0, 0.271, 0.0);
    pub const PEACH: Self = Self::rgb_const(1.0, 0.855, 0.725);
    pub const PAPAYA_WHIP: Self = Self::rgb_const(1.0, 0.937, 0.835);
    pub const MOCCASIN: Self = Self::rgb_const(1.0, 0.894, 0.710);

    // =========================================================================
    // YELLOWS
    // =========================================================================
    pub const DARK_YELLOW: Self = Self::rgb_const(0.8, 0.8, 0.0);
    pub const LIGHT_YELLOW: Self = Self::rgb_const(1.0, 1.0, 0.878);
    pub const GOLD: Self = Self::rgb_const(1.0, 0.843, 0.0);
    pub const KHAKI: Self = Self::rgb_const(0.941, 0.902, 0.549);
    pub const DARK_KHAKI: Self = Self::rgb_const(0.741, 0.718, 0.420);
    pub const LEMON_CHIFFON: Self = Self::rgb_const(1.0, 0.980, 0.804);
    pub const PALE_GOLDENROD: Self = Self::rgb_const(0.933, 0.910, 0.667);
    pub const GOLDENROD: Self = Self::rgb_const(0.855, 0.647, 0.125);
    pub const DARK_GOLDENROD: Self = Self::rgb_const(0.722, 0.525, 0.043);

    // =========================================================================
    // GREENS
    // =========================================================================
    pub const DARK_GREEN: Self = Self::rgb_const(0.0, 0.392, 0.0);
    pub const LIGHT_GREEN: Self = Self::rgb_const(0.565, 0.933, 0.565);
    pub const LIME: Self = Self::rgb_const(0.0, 1.0, 0.0);
    pub const LIME_GREEN: Self = Self::rgb_const(0.196, 0.804, 0.196);
    pub const FOREST_GREEN: Self = Self::rgb_const(0.133, 0.545, 0.133);
    pub const SEA_GREEN: Self = Self::rgb_const(0.180, 0.545, 0.341);
    pub const MEDIUM_SEA_GREEN: Self = Self::rgb_const(0.235, 0.702, 0.443);
    pub const PALE_GREEN: Self = Self::rgb_const(0.596, 0.984, 0.596);
    pub const MINT_CREAM: Self = Self::rgb_const(0.961, 1.0, 0.980);
    pub const HONEYDEW: Self = Self::rgb_const(0.941, 1.0, 0.941);
    pub const OLIVE: Self = Self::rgb_const(0.502, 0.502, 0.0);
    pub const OLIVE_DRAB: Self = Self::rgb_const(0.420, 0.557, 0.137);
    pub const YELLOW_GREEN: Self = Self::rgb_const(0.604, 0.804, 0.196);
    pub const LAWN_GREEN: Self = Self::rgb_const(0.486, 0.988, 0.0);

    // =========================================================================
    // CYANS
    // =========================================================================
    pub const DARK_CYAN: Self = Self::rgb_const(0.0, 0.545, 0.545);
    pub const LIGHT_CYAN: Self = Self::rgb_const(0.878, 1.0, 1.0);
    pub const AQUA: Self = Self::rgb_const(0.0, 1.0, 1.0);
    pub const AQUAMARINE: Self = Self::rgb_const(0.498, 1.0, 0.831);
    pub const MEDIUM_AQUAMARINE: Self = Self::rgb_const(0.400, 0.804, 0.667);
    pub const TURQUOISE: Self = Self::rgb_const(0.251, 0.878, 0.816);
    pub const MEDIUM_TURQUOISE: Self = Self::rgb_const(0.282, 0.820, 0.800);
    pub const DARK_TURQUOISE: Self = Self::rgb_const(0.0, 0.808, 0.820);
    pub const PALE_TURQUOISE: Self = Self::rgb_const(0.686, 0.933, 0.933);
    pub const TEAL: Self = Self::rgb_const(0.0, 0.502, 0.502);

    // =========================================================================
    // BLUES
    // =========================================================================
    pub const DARK_BLUE: Self = Self::rgb_const(0.0, 0.0, 0.545);
    pub const LIGHT_BLUE: Self = Self::rgb_const(0.678, 0.847, 0.902);
    pub const NAVY: Self = Self::rgb_const(0.0, 0.0, 0.502);
    pub const MIDNIGHT_BLUE: Self = Self::rgb_const(0.098, 0.098, 0.439);
    pub const MEDIUM_BLUE: Self = Self::rgb_const(0.0, 0.0, 0.804);
    pub const ROYAL_BLUE: Self = Self::rgb_const(0.255, 0.412, 0.882);
    pub const STEEL_BLUE: Self = Self::rgb_const(0.275, 0.510, 0.706);
    pub const DODGER_BLUE: Self = Self::rgb_const(0.118, 0.565, 1.0);
    pub const DEEP_SKY_BLUE: Self = Self::rgb_const(0.0, 0.749, 1.0);
    pub const CORNFLOWER_BLUE: Self = Self::rgb_const(0.392, 0.584, 0.929);
    pub const SKY_BLUE: Self = Self::rgb_const(0.529, 0.808, 0.922);
    pub const LIGHT_SKY_BLUE: Self = Self::rgb_const(0.529, 0.808, 0.980);
    pub const POWDER_BLUE: Self = Self::rgb_const(0.690, 0.878, 0.902);
    pub const ALICE_BLUE: Self = Self::rgb_const(0.941, 0.973, 1.0);
    pub const CADET_BLUE: Self = Self::rgb_const(0.373, 0.620, 0.627);
    pub const SLATE_BLUE: Self = Self::rgb_const(0.416, 0.353, 0.804);
    pub const MEDIUM_SLATE_BLUE: Self = Self::rgb_const(0.482, 0.408, 0.933);
    pub const DARK_SLATE_BLUE: Self = Self::rgb_const(0.282, 0.239, 0.545);

    // =========================================================================
    // PURPLES / VIOLETS
    // =========================================================================
    pub const PURPLE: Self = Self::rgb_const(0.502, 0.0, 0.502);
    pub const DARK_PURPLE: Self = Self::rgb_const(0.3, 0.0, 0.3);
    pub const LIGHT_PURPLE: Self = Self::rgb_const(0.8, 0.6, 0.8);
    pub const DARK_VIOLET: Self = Self::rgb_const(0.580, 0.0, 0.827);
    pub const DARK_ORCHID: Self = Self::rgb_const(0.600, 0.196, 0.800);
    pub const DARK_MAGENTA: Self = Self::rgb_const(0.545, 0.0, 0.545);
    pub const MEDIUM_PURPLE: Self = Self::rgb_const(0.576, 0.439, 0.859);
    pub const MEDIUM_ORCHID: Self = Self::rgb_const(0.729, 0.333, 0.827);
    pub const ORCHID: Self = Self::rgb_const(0.855, 0.439, 0.839);
    pub const PLUM: Self = Self::rgb_const(0.867, 0.627, 0.867);
    pub const THISTLE: Self = Self::rgb_const(0.847, 0.749, 0.847);
    pub const LAVENDER: Self = Self::rgb_const(0.902, 0.902, 0.980);
    pub const INDIGO: Self = Self::rgb_const(0.294, 0.0, 0.510);
    pub const BLUE_VIOLET: Self = Self::rgb_const(0.541, 0.169, 0.886);
    pub const REBECCA_PURPLE: Self = Self::rgb_const(0.400, 0.200, 0.600);

    // =========================================================================
    // PINKS
    // =========================================================================
    pub const PINK: Self = Self::rgb_const(1.0, 0.753, 0.796);
    pub const LIGHT_PINK: Self = Self::rgb_const(1.0, 0.714, 0.757);
    pub const HOT_PINK: Self = Self::rgb_const(1.0, 0.412, 0.706);
    pub const DEEP_PINK: Self = Self::rgb_const(1.0, 0.078, 0.576);
    pub const MEDIUM_VIOLET_RED: Self = Self::rgb_const(0.780, 0.082, 0.522);
    pub const PALE_VIOLET_RED: Self = Self::rgb_const(0.859, 0.439, 0.576);
    pub const FUCHSIA: Self = Self::rgb_const(1.0, 0.0, 1.0);

    // =========================================================================
    // BROWNS
    // =========================================================================
    pub const BROWN: Self = Self::rgb_const(0.647, 0.165, 0.165);
    pub const DARK_BROWN: Self = Self::rgb_const(0.4, 0.2, 0.1);
    pub const LIGHT_BROWN: Self = Self::rgb_const(0.71, 0.396, 0.114);
    pub const SADDLE_BROWN: Self = Self::rgb_const(0.545, 0.271, 0.075);
    pub const SIENNA: Self = Self::rgb_const(0.627, 0.322, 0.176);
    pub const CHOCOLATE: Self = Self::rgb_const(0.824, 0.412, 0.118);
    pub const PERU: Self = Self::rgb_const(0.804, 0.522, 0.247);
    pub const SANDY_BROWN: Self = Self::rgb_const(0.957, 0.643, 0.376);
    pub const BURLYWOOD: Self = Self::rgb_const(0.871, 0.722, 0.529);
    pub const TAN: Self = Self::rgb_const(0.824, 0.706, 0.549);
    pub const ROSY_BROWN: Self = Self::rgb_const(0.737, 0.561, 0.561);
    pub const WHEAT: Self = Self::rgb_const(0.961, 0.871, 0.702);
    pub const NAVAJO_WHITE: Self = Self::rgb_const(1.0, 0.871, 0.678);
    pub const BISQUE: Self = Self::rgb_const(1.0, 0.894, 0.769);
    pub const BLANCHED_ALMOND: Self = Self::rgb_const(1.0, 0.922, 0.804);
    pub const CORNSILK: Self = Self::rgb_const(1.0, 0.973, 0.863);

    // =========================================================================
    // WHITES / CREAMS
    // =========================================================================
    pub const SNOW: Self = Self::rgb_const(1.0, 0.980, 0.980);
    pub const IVORY: Self = Self::rgb_const(1.0, 1.0, 0.941);
    pub const LINEN: Self = Self::rgb_const(0.980, 0.941, 0.902);
    pub const ANTIQUE_WHITE: Self = Self::rgb_const(0.980, 0.922, 0.843);
    pub const BEIGE: Self = Self::rgb_const(0.961, 0.961, 0.863);
    pub const OLD_LACE: Self = Self::rgb_const(0.992, 0.961, 0.902);
    pub const FLORAL_WHITE: Self = Self::rgb_const(1.0, 0.980, 0.941);
    pub const WHITE_SMOKE: Self = Self::rgb_const(0.961, 0.961, 0.961);
    pub const SEASHELL: Self = Self::rgb_const(1.0, 0.961, 0.933);
    pub const GHOST_WHITE: Self = Self::rgb_const(0.973, 0.973, 1.0);
    pub const AZURE_WHITE: Self = Self::rgb_const(0.941, 1.0, 1.0);
    pub const LAVENDER_BLUSH: Self = Self::rgb_const(1.0, 0.941, 0.961);
    pub const MISTY_ROSE: Self = Self::rgb_const(1.0, 0.894, 0.882);

    // =========================================================================
    // CONSTRUCTORS
    // =========================================================================

    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb_const(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::new(r, g, b, 1.0)
    }
    pub fn rgb_u8(r: u8, g: u8, b: u8) -> Self {
        Self::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
    }

    pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self::new(r, g, b, a)
    }
    pub fn rgba_u8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0)
    }

    pub fn gray(value: f32) -> Self {
        Self::rgb(value, value, value)
    }

    pub fn gray_alpha(value: f32, alpha: f32) -> Self {
        Self::new(value, value, value, alpha)
    }

    pub fn random() -> Self {
        Self::rgb(random::<f32>(), random::<f32>(), random::<f32>())
    }

    pub fn random_with_alpha() -> Self {
        Self::new(random::<f32>(), random::<f32>(), random::<f32>(), random::<f32>())
    }

    pub fn random_hue(saturation: f32, value: f32) -> Self {
        Self::from_hsv(random::<f32>() * 360.0, saturation, value)
    }

    // =========================================================================
    // COLOR MODIFICATIONS
    // =========================================================================

    /// Returns a lighter version of the color
    pub fn lighter(&self, amount: f32) -> Self {
        self.lerp(&Self::WHITE, amount.clamp(0.0, 1.0))
    }

    /// Returns a darker version of the color
    pub fn darker(&self, amount: f32) -> Self {
        self.lerp(&Self::BLACK, amount.clamp(0.0, 1.0))
    }

    /// Returns a more saturated version of the color
    pub fn saturate_color(&self, amount: f32) -> Self {
        let gray = self.luminance();
        let gray_color = Self::gray(gray);
        gray_color.lerp(self, 1.0 + amount)
    }

    /// Returns a less saturated version of the color
    pub fn desaturate(&self, amount: f32) -> Self {
        let gray = self.luminance();
        let gray_color = Self::gray(gray);
        self.lerp(&gray_color, amount.clamp(0.0, 1.0))
    }

    /// Returns the grayscale version of the color
    pub fn grayscale(&self) -> Self {
        let gray = self.luminance();
        Self::new(gray, gray, gray, self.a)
    }

    /// Returns the inverted color
    pub fn invert(&self) -> Self {
        Self::new(1.0 - self.r, 1.0 - self.g, 1.0 - self.b, self.a)
    }

    /// Returns the complementary color (opposite on color wheel)
    pub fn complement(&self) -> Self {
        let (h, s, v) = self.to_hsv();
        Self::from_hsv((h + 180.0) % 360.0, s, v).with_alpha(self.a)
    }

    /// Adjust hue by degrees
    pub fn rotate_hue(&self, degrees: f32) -> Self {
        let (h, s, v) = self.to_hsv();
        Self::from_hsv((h + degrees) % 360.0, s, v).with_alpha(self.a)
    }

    /// Returns color with adjusted alpha
    pub fn with_alpha(&self, alpha: f32) -> Self {
        Self::new(self.r, self.g, self.b, alpha)
    }

    /// Multiply alpha by factor
    pub fn fade(&self, factor: f32) -> Self {
        Self::new(self.r, self.g, self.b, self.a * factor)
    }

    // =========================================================================
    // CONVERSIONS
    // =========================================================================

    pub fn from_vec3(v: Vec3, alpha: f32) -> Self {
        Self::new(v.x, v.y, v.z, alpha)
    }

    pub fn to_vec3(&self) -> Vec3 {
        Vec3::new(self.r, self.g, self.b)
    }

    pub fn from_hex(hex: u32) -> Self {
        let r = ((hex >> 16) & 0xff) as f32 / 255.0;
        let g = ((hex >> 8) & 0xff) as f32 / 255.0;
        let b = (hex & 0xff) as f32 / 255.0;
        Self::rgb(r, g, b)
    }

    pub fn from_hex_alpha(hex: u32) -> Self {
        let r = ((hex >> 24) & 0xff) as f32 / 255.0;
        let g = ((hex >> 16) & 0xff) as f32 / 255.0;
        let b = ((hex >> 8) & 0xff) as f32 / 255.0;
        let a = (hex & 0xff) as f32 / 255.0;
        Self::new(r, g, b, a)
    }

    pub fn to_hex(&self) -> u32 {
        let r = (self.r.clamp(0.0, 1.0) * 255.0) as u32;
        let g = (self.g.clamp(0.0, 1.0) * 255.0) as u32;
        let b = (self.b.clamp(0.0, 1.0) * 255.0) as u32;
        (r << 16) | (g << 8) | b
    }

    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = ((h % 360.0) + 360.0) % 360.0;
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
        } else if h < 120.0 {
        (x, c, 0.0)
        } else if h < 180.0 {
        (0.0, c, x)
        } else if h < 240.0 {
        (0.0, x, c)
        } else if h < 300.0 {
        (x, 0.0, c)
        } else {
        (c, 0.0, x)
        };

        Self::rgb(r + m, g + m, b + m)
    }

    pub fn to_hsv(&self) -> (f32, f32, f32) {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let delta = max - min;

        let v = max;
        let s = if max == 0.0 { 0.0 } else { delta / max };

        let h = if delta == 0.0 {
            0.0
        } else if max == self.r {
            60.0 * (((self.g - self.b) / delta) % 6.0)
        } else if max == self.g {
            60.0 * (((self.b - self.r) / delta) + 2.0)
        } else {
            60.0 * (((self.r - self.g) / delta) + 4.0)
        };

        let h = if h < 0.0 { h + 360.0 } else { h };
        (h, s, v)
    }

    pub fn from_hsl(h: f32, s: f32, l: f32) -> Self {
        let h = ((h % 360.0) + 360.0) % 360.0;
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;

        let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
        } else if h < 120.0 {
        (x, c, 0.0)
        } else if h < 180.0 {
        (0.0, c, x)
        } else if h < 240.0 {
        (0.0, x, c)
        } else if h < 300.0 {
        (x, 0.0, c)
        } else {
        (c, 0.0, x)
        };

        Self::rgb(r + m, g + m, b + m)
    }

    pub fn to_hsl(&self) -> (f32, f32, f32) {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let l = (max + min) / 2.0;
        let delta = max - min;

        let s = if delta == 0.0 {
            0.0
        } else {
            delta / (1.0 - (2.0 * l - 1.0).abs())
        };

        let h = if delta == 0.0 {
            0.0
        } else if max == self.r {
            60.0 * (((self.g - self.b) / delta) % 6.0)
        } else if max == self.g {
            60.0 * (((self.b - self.r) / delta) + 2.0)
        } else {
            60.0 * (((self.r - self.g) / delta) + 4.0)
        };

        let h = if h < 0.0 { h + 360.0 } else { h };
        (h, s, l)
    }

    // =========================================================================
    // OPERATIONS
    // =========================================================================

    pub fn clamp(&self) -> Self {
        Self {
            r: self.r.clamp(0.0, 1.0),
            g: self.g.clamp(0.0, 1.0),
            b: self.b.clamp(0.0, 1.0),
            a: self.a.clamp(0.0, 1.0),
        }
    }

    pub fn saturate(&self) -> Self {
        self.clamp()
    }

    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        *self * (1.0 - t) + *other * t
    }

    pub fn luminance(&self) -> f32 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }

    pub fn brightness(&self) -> f32 {
        (self.r + self.g + self.b) / 3.0
    }

    pub fn is_black(&self) -> bool {
        self.r == 0.0 && self.g == 0.0 && self.b == 0.0
    }

    pub fn is_white(&self) -> bool {
        self.r == 1.0 && self.g == 1.0 && self.b == 1.0
    }

    pub fn is_transparent(&self) -> bool {
        self.a == 0.0
    }

    pub fn is_opaque(&self) -> bool {
        self.a == 1.0
    }

    /// Mix two colors
    pub fn mix(&self, other: &Self, t: f32) -> Self {
        self.lerp(other, t)
    }

    /// Screen blend mode
    pub fn screen(&self, other: &Self) -> Self {
        Self::new(
            1.0 - (1.0 - self.r) * (1.0 - other.r),
        1.0 - (1.0 - self.g) * (1.0 - other.g),
        1.0 - (1.0 - self.b) * (1.0 - other.b),
        self.a,
        )
    }

    /// Overlay blend mode
    pub fn overlay(&self, other: &Self) -> Self {
        let blend = |a: f32, b: f32| {
            if a < 0.5 {
                2.0 * a * b
            } else {
                1.0 - 2.0 * (1.0 - a) * (1.0 - b)
            }
        };
        Self::new(
            blend(self.r, other.r),
            blend(self.g, other.g),
            blend(self.b, other.b),
            self.a,
        )
    }

    /// Soft light blend mode
    pub fn soft_light(&self, other: &Self) -> Self {
        let blend = |a: f32, b: f32| {
            if b < 0.5 {
                2.0 * a * b + a * a * (1.0 - 2.0 * b)
            } else {
                2.0 * a * (1.0 - b) + a.sqrt() * (2.0 * b - 1.0)
            }
        };
        Self::new(
            blend(self.r, other.r),
            blend(self.g, other.g),
            blend(self.b, other.b),
            self.a,
        )
    }

    // =========================================================================
    // HDR OPERATIONS
    // =========================================================================

    pub fn tone_map_reinhard(&self) -> Self {
        Self {
            r: self.r / (1.0 + self.r),
            g: self.g / (1.0 + self.g),
            b: self.b / (1.0 + self.b),
            a: self.a,
        }
    }

    pub fn tone_map_reinhard_extended(&self, max_white: f32) -> Self {
        let max_white_sq = max_white * max_white;
        Self {
            r: self.r * (1.0 + self.r / max_white_sq) / (1.0 + self.r),
            g: self.g * (1.0 + self.g / max_white_sq) / (1.0 + self.g),
            b: self.b * (1.0 + self.b / max_white_sq) / (1.0 + self.b),
            a: self.a,
        }
    }

    pub fn tone_map_filmic(&self) -> Self {
        let x = (self.r * 2.51 + 0.03) / (self.r * 2.43 + 0.59);
        let y = (self.g * 2.51 + 0.03) / (self.g * 2.43 + 0.59);
        let z = (self.b * 2.51 + 0.03) / (self.b * 2.43 + 0.59);
        Self::new(
            x.clamp(0.0, 1.0),
            y.clamp(0.0, 1.0),
            z.clamp(0.0, 1.0),
            self.a,
        )
    }

    pub fn tone_map_aces(&self) -> Self {
        let a = 2.51;
        let b = 0.03;
        let c = 2.43;
        let d = 0.59;
        let e = 0.14;

        let map = |x: f32| ((x * (a * x + b)) / (x * (c * x + d) + e)).clamp(0.0, 1.0);

        Self::new(map(self.r), map(self.g), map(self.b), self.a)
    }

    pub fn exposure(&self, exposure: f32) -> Self {
        Self {
            r: self.r * exposure,
            g: self.g * exposure,
            b: self.b * exposure,
            a: self.a,
        }
    }

    // =========================================================================
    // GAMMA CORRECTION
    // =========================================================================

    pub fn to_linear(&self) -> Self {
        Self {
            r: self.r.powf(2.2),
            g: self.g.powf(2.2),
            b: self.b.powf(2.2),
            a: self.a,
        }
    }

    pub fn to_srgb(&self) -> Self {
        Self {
            r: self.r.powf(1.0 / 2.2),
            g: self.g.powf(1.0 / 2.2),
            b: self.b.powf(1.0 / 2.2),
            a: self.a,
        }
    }

    pub fn to_linear_precise(&self) -> Self {
        let convert = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        Self::new(convert(self.r), convert(self.g), convert(self.b), self.a)
    }

    pub fn to_srgb_precise(&self) -> Self {
        let convert = |c: f32| {
            if c <= 0.0031308 {
                c * 12.92
            } else {
                1.055 * c.powf(1.0 / 2.4) - 0.055
            }
        };
        Self::new(convert(self.r), convert(self.g), convert(self.b), self.a)
    }

    // =========================================================================
    // U8 CONVERSIONS
    // =========================================================================

    pub fn to_u8(&self) -> [u8; 4] {
        let clamped = self.clamp();
        [
            (clamped.r * 255.0) as u8,
            (clamped.g * 255.0) as u8,
            (clamped.b * 255.0) as u8,
            (clamped.a * 255.0) as u8,
        ]
    }

    pub fn to_u8_rgb(&self) -> [u8; 3] {
        let clamped = self.clamp();
        [
            (clamped.r * 255.0) as u8,
            (clamped.g * 255.0) as u8,
            (clamped.b * 255.0) as u8,
        ]
    }

    pub fn from_u8(arr: [u8; 4]) -> Self {
        Self::new(
            arr[0] as f32 / 255.0,
            arr[1] as f32 / 255.0,
            arr[2] as f32 / 255.0,
            arr[3] as f32 / 255.0,
        )
    }

    pub fn from_u8_rgb(arr: [u8; 3]) -> Self {
        Self::rgb(
            arr[0] as f32 / 255.0,
            arr[1] as f32 / 255.0,
            arr[2] as f32 / 255.0,
        )
    }
}

// =============================================================================
// ARITHMETIC OPERATIONS
// =============================================================================

impl Add for Color {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            r: self.r + other.r,
            g: self.g + other.g,
            b: self.b + other.b,
            a: self.a + other.a,
        }
    }
}

impl AddAssign for Color {
    fn add_assign(&mut self, other: Self) {
        self.r += other.r;
        self.g += other.g;
        self.b += other.b;
        self.a += other.a;
    }
}

impl Sub for Color {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            r: self.r - other.r,
            g: self.g - other.g,
            b: self.b - other.b,
            a: self.a - other.a,
        }
    }
}

impl SubAssign for Color {
    fn sub_assign(&mut self, other: Self) {
        self.r -= other.r;
        self.g -= other.g;
        self.b -= other.b;
        self.a -= other.a;
    }
}

impl Mul<f32> for Color {
    type Output = Self;
    fn mul(self, scalar: f32) -> Self {
        Self {
            r: self.r * scalar,
            g: self.g * scalar,
            b: self.b * scalar,
            a: self.a * scalar,
        }
    }
}

impl Mul<Color> for f32 {
    type Output = Color;
    fn mul(self, color: Color) -> Color {
        color * self
    }
}

impl MulAssign<f32> for Color {
    fn mul_assign(&mut self, scalar: f32) {
        self.r *= scalar;
        self.g *= scalar;
        self.b *= scalar;
        self.a *= scalar;
    }
}

impl Mul for Color {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self {
            r: self.r * other.r,
            g: self.g * other.g,
            b: self.b * other.b,
            a: self.a * other.a,
        }
    }
}

impl MulAssign for Color {
    fn mul_assign(&mut self, other: Self) {
        self.r *= other.r;
        self.g *= other.g;
        self.b *= other.b;
        self.a *= other.a;
    }
}

impl Div<f32> for Color {
    type Output = Self;
    fn div(self, scalar: f32) -> Self {
        Self {
            r: self.r / scalar,
            g: self.g / scalar,
            b: self.b / scalar,
            a: self.a / scalar,
        }
    }
}

impl DivAssign<f32> for Color {
    fn div_assign(&mut self, scalar: f32) {
        self.r /= scalar;
        self.g /= scalar;
        self.b /= scalar;
        self.a /= scalar;
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::BLACK
    }
}

// =============================================================================
// CONVERSIONS
// =============================================================================

impl From<[f32; 4]> for Color {
    fn from(arr: [f32; 4]) -> Self {
        Self::new(arr[0], arr[1], arr[2], arr[3])
    }
}

impl From<[f32; 3]> for Color {
    fn from(arr: [f32; 3]) -> Self {
        Self::rgb(arr[0], arr[1], arr[2])
    }
}

impl From<Color> for [f32; 4] {
    fn from(c: Color) -> Self {
        [c.r, c.g, c.b, c.a]
    }
}

impl From<Color> for [f32; 3] {
    fn from(c: Color) -> Self {
        [c.r, c.g, c.b]
    }
}

impl From<Vec3> for Color {
    fn from(v: Vec3) -> Self {
        Self::rgb(v.x, v.y, v.z)
    }
}

impl From<Vec3A> for Color {
    fn from(v: Vec3A) -> Self {
        Self::rgb(v.x, v.y, v.z)
    }
}

impl From<Color> for Vec3 {
    fn from(c: Color) -> Self {
        Vec3::new(c.r, c.g, c.b)
    }
}

impl From<[u8; 4]> for Color {
    fn from(arr: [u8; 4]) -> Self {
        Self::from_u8(arr)
    }
}

impl From<[u8; 3]> for Color {
    fn from(arr: [u8; 3]) -> Self {
        Self::from_u8_rgb(arr)
    }
}

impl From<Color> for [u8; 4] {
    fn from(c: Color) -> Self {
        c.to_u8()
    }
}

impl From<Color> for [u8; 3] {
    fn from(c: Color) -> Self {
        c.to_u8_rgb()
    }
}

impl From<u32> for Color {
    fn from(hex: u32) -> Self {
        Self::from_hex(hex)
    }
}

// =============================================================================
// COLOR PALETTES
// =============================================================================

impl Color {
    /// Material Design color palette

        // Reds
        pub const RED_50: Color = Color::rgb_const(1.0, 0.922, 0.933);
        pub const RED_100: Color = Color::rgb_const(1.0, 0.804, 0.824);
        pub const RED_200: Color = Color::rgb_const(0.937, 0.604, 0.604);
        pub const RED_300: Color = Color::rgb_const(0.898, 0.451, 0.451);
        pub const RED_400: Color = Color::rgb_const(0.937, 0.325, 0.314);
        pub const RED_500: Color = Color::rgb_const(0.957, 0.263, 0.212);
        pub const RED_600: Color = Color::rgb_const(0.898, 0.224, 0.208);
        pub const RED_700: Color = Color::rgb_const(0.827, 0.184, 0.184);
        pub const RED_800: Color = Color::rgb_const(0.776, 0.157, 0.157);
        pub const RED_900: Color = Color::rgb_const(0.718, 0.110, 0.110);

        // Blues
        pub const BLUE_50: Color = Color::rgb_const(0.890, 0.949, 0.992);
        pub const BLUE_100: Color = Color::rgb_const(0.733, 0.871, 0.984);
        pub const BLUE_200: Color = Color::rgb_const(0.565, 0.792, 0.976);
        pub const BLUE_300: Color = Color::rgb_const(0.392, 0.710, 0.965);
        pub const BLUE_400: Color = Color::rgb_const(0.259, 0.647, 0.961);
        pub const BLUE_500: Color = Color::rgb_const(0.129, 0.588, 0.953);
        pub const BLUE_600: Color = Color::rgb_const(0.118, 0.533, 0.898);
        pub const BLUE_700: Color = Color::rgb_const(0.098, 0.463, 0.824);
        pub const BLUE_800: Color = Color::rgb_const(0.082, 0.396, 0.753);
        pub const BLUE_900: Color = Color::rgb_const(0.051, 0.278, 0.631);

        // Greens
        pub const GREEN_50: Color = Color::rgb_const(0.910, 0.961, 0.914);
        pub const GREEN_100: Color = Color::rgb_const(0.784, 0.902, 0.788);
        pub const GREEN_200: Color = Color::rgb_const(0.647, 0.839, 0.655);
        pub const GREEN_300: Color = Color::rgb_const(0.506, 0.780, 0.518);
        pub const GREEN_400: Color = Color::rgb_const(0.400, 0.733, 0.416);
        pub const GREEN_500: Color = Color::rgb_const(0.298, 0.686, 0.314);
        pub const GREEN_600: Color = Color::rgb_const(0.263, 0.627, 0.278);
        pub const GREEN_700: Color = Color::rgb_const(0.220, 0.557, 0.235);
        pub const GREEN_800: Color = Color::rgb_const(0.180, 0.490, 0.196);
        pub const GREEN_900: Color = Color::rgb_const(0.106, 0.369, 0.125);

        // Grays
        pub const GRAY_50: Color = Color::rgb_const(0.980, 0.980, 0.980);
        pub const GRAY_100: Color = Color::rgb_const(0.961, 0.961, 0.961);
        pub const GRAY_200: Color = Color::rgb_const(0.933, 0.933, 0.933);
        pub const GRAY_300: Color = Color::rgb_const(0.878, 0.878, 0.878);
        pub const GRAY_400: Color = Color::rgb_const(0.741, 0.741, 0.741);
        pub const GRAY_500: Color = Color::rgb_const(0.620, 0.620, 0.620);
        pub const GRAY_600: Color = Color::rgb_const(0.459, 0.459, 0.459);
        pub const GRAY_700: Color = Color::rgb_const(0.380, 0.380, 0.380);
        pub const GRAY_800: Color = Color::rgb_const(0.259, 0.259, 0.259);
        pub const GRAY_900: Color = Color::rgb_const(0.129, 0.129, 0.129);


    /// Tailwind CSS color palette

        // Slate
        pub const SLATE_50: Color = Color::rgb_const(0.973, 0.980, 0.988);
        pub const SLATE_100: Color = Color::rgb_const(0.945, 0.961, 0.976);
        pub const SLATE_200: Color = Color::rgb_const(0.886, 0.910, 0.941);
        pub const SLATE_300: Color = Color::rgb_const(0.796, 0.835, 0.882);
        pub const SLATE_400: Color = Color::rgb_const(0.580, 0.639, 0.722);
        pub const SLATE_500: Color = Color::rgb_const(0.392, 0.455, 0.545);
        pub const SLATE_600: Color = Color::rgb_const(0.278, 0.333, 0.412);
        pub const SLATE_700: Color = Color::rgb_const(0.200, 0.255, 0.333);
        pub const SLATE_800: Color = Color::rgb_const(0.118, 0.161, 0.231);
        pub const SLATE_900: Color = Color::rgb_const(0.059, 0.090, 0.165);

        // Sky
        pub const SKY_50: Color = Color::rgb_const(0.941, 0.976, 1.0);
        pub const SKY_100: Color = Color::rgb_const(0.878, 0.949, 0.996);
        pub const SKY_200: Color = Color::rgb_const(0.729, 0.902, 0.992);
        pub const SKY_300: Color = Color::rgb_const(0.494, 0.831, 0.980);
        pub const SKY_400: Color = Color::rgb_const(0.220, 0.745, 0.957);
        pub const SKY_500: Color = Color::rgb_const(0.055, 0.647, 0.914);
        pub const SKY_600: Color = Color::rgb_const(0.008, 0.518, 0.780);
        pub const SKY_700: Color = Color::rgb_const(0.012, 0.412, 0.631);
        pub const SKY_800: Color = Color::rgb_const(0.027, 0.349, 0.522);
        pub const SKY_900: Color = Color::rgb_const(0.047, 0.290, 0.431);

        // Emerald
        pub const EMERALD_50: Color = Color::rgb_const(0.925, 0.992, 0.961);
        pub const EMERALD_100: Color = Color::rgb_const(0.820, 0.980, 0.898);
        pub const EMERALD_200: Color = Color::rgb_const(0.655, 0.953, 0.816);
        pub const EMERALD_300: Color = Color::rgb_const(0.435, 0.906, 0.718);
        pub const EMERALD_400: Color = Color::rgb_const(0.204, 0.827, 0.600);
        pub const EMERALD_500: Color = Color::rgb_const(0.063, 0.725, 0.506);
        pub const EMERALD_600: Color = Color::rgb_const(0.020, 0.588, 0.412);
        pub const EMERALD_700: Color = Color::rgb_const(0.016, 0.471, 0.341);
        pub const EMERALD_800: Color = Color::rgb_const(0.024, 0.373, 0.278);
        pub const EMERALD_900: Color = Color::rgb_const(0.024, 0.306, 0.235);

        // Amber
        pub const AMBER_50: Color = Color::rgb_const(1.0, 0.984, 0.922);
        pub const AMBER_100: Color = Color::rgb_const(0.996, 0.953, 0.780);
        pub const AMBER_200: Color = Color::rgb_const(0.992, 0.902, 0.541);
        pub const AMBER_300: Color = Color::rgb_const(0.988, 0.827, 0.302);
        pub const AMBER_400: Color = Color::rgb_const(0.984, 0.749, 0.141);
        pub const AMBER_500: Color = Color::rgb_const(0.961, 0.620, 0.043);
        pub const AMBER_600: Color = Color::rgb_const(0.851, 0.463, 0.024);
        pub const AMBER_700: Color = Color::rgb_const(0.706, 0.325, 0.035);
        pub const AMBER_800: Color = Color::rgb_const(0.573, 0.251, 0.055);
        pub const AMBER_900: Color = Color::rgb_const(0.471, 0.208, 0.059);

        // Rose
        pub const ROSE_50: Color = Color::rgb_const(1.0, 0.945, 0.949);
        pub const ROSE_100: Color = Color::rgb_const(1.0, 0.882, 0.890);
        pub const ROSE_200: Color = Color::rgb_const(0.996, 0.804, 0.827);
        pub const ROSE_300: Color = Color::rgb_const(0.992, 0.643, 0.686);
        pub const ROSE_400: Color = Color::rgb_const(0.984, 0.443, 0.522);
        pub const ROSE_500: Color = Color::rgb_const(0.957, 0.247, 0.369);
        pub const ROSE_600: Color = Color::rgb_const(0.882, 0.114, 0.282);
        pub const ROSE_700: Color = Color::rgb_const(0.745, 0.082, 0.235);
        pub const ROSE_800: Color = Color::rgb_const(0.624, 0.071, 0.220);
        pub const ROSE_900: Color = Color::rgb_const(0.533, 0.075, 0.216);

}