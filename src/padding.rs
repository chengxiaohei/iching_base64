// 填充字符样式

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaddingStyle {
    Standard,   // 使用 '='
    #[default]
    FourImages, // 使用 ⚌⚍⚎⚏
}

impl PaddingStyle {
    /// 获取单个填充字符
    pub fn pad_char(&self) -> char {
        match self {
            PaddingStyle::Standard => '=',
            PaddingStyle::FourImages => '=',
        }
    }

    /// 获取四象填充字符
    pub fn four_images_pad(&self, index: usize) -> char {
        match self {
            PaddingStyle::Standard => '=',
            PaddingStyle::FourImages => match index % 4 {
                0 => crate::hexagrams::PAD_1, // ⚌
                1 => crate::hexagrams::PAD_2, // ⸍
                2 => crate::hexagrams::PAD_3, // ⸎
                _ => crate::hexagrams::PAD_4, // ⸏
            },
        }
    }

    /// 检查字符是否为填充字符
    pub fn is_padding(&self, c: char) -> bool {
        match self {
            PaddingStyle::Standard => c == '=',
            PaddingStyle::FourImages => {
                c == '=' || crate::hexagrams::is_padding_char(c)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pad_char() {
        assert_eq!(PaddingStyle::Standard.pad_char(), '=');
        assert_eq!(PaddingStyle::FourImages.pad_char(), '=');
    }

    #[test]
    fn test_four_images_pad() {
        assert_eq!(PaddingStyle::FourImages.four_images_pad(0), '\u{268C}'); // ⚌
        assert_eq!(PaddingStyle::FourImages.four_images_pad(1), '\u{268D}'); // ⚍
        assert_eq!(PaddingStyle::FourImages.four_images_pad(2), '\u{268E}'); // ⚎
        assert_eq!(PaddingStyle::FourImages.four_images_pad(3), '\u{268F}'); // ⚏
        assert_eq!(PaddingStyle::FourImages.four_images_pad(4), '\u{268C}'); // 循环
    }

    #[test]
    fn test_is_padding() {
        assert!(PaddingStyle::Standard.is_padding('='));
        assert!(!PaddingStyle::Standard.is_padding('\u{268C}'));

        assert!(PaddingStyle::FourImages.is_padding('='));
        assert!(PaddingStyle::FourImages.is_padding('\u{268C}')); // ⚌
        assert!(PaddingStyle::FourImages.is_padding('\u{268D}')); // ⚍
        assert!(PaddingStyle::FourImages.is_padding('\u{268E}')); // ⚎
        assert!(PaddingStyle::FourImages.is_padding('\u{268F}')); // ⚏
    }
}
