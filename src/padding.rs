// 四象填充字符（易经中的四种象：太阳、少阴、少阳、太阴）

/// 太阳/老阳
pub const PAD_1: char = '\u{268C}'; // ⚌

/// 少阴
pub const PAD_2: char = '\u{268D}'; // ⚍

/// 少阳
pub const PAD_3: char = '\u{268E}'; // ⚎

/// 太阴/老阴
pub const PAD_4: char = '\u{268F}'; // ⚏

/// 四象填充字符数组（按顺序使用）
pub const FOUR_IMAGES_PAD: [char; 4] = [PAD_1, PAD_2, PAD_3, PAD_4];

/// 检查字符是否为四象填充字符
pub const fn is_four_images_padding(c: char) -> bool {
    matches!(c, PAD_1 | PAD_2 | PAD_3 | PAD_4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_padding_constants() {
        assert_eq!(PAD_1, '\u{268C}');
        assert_eq!(PAD_2, '\u{268D}');
        assert_eq!(PAD_3, '\u{268E}');
        assert_eq!(PAD_4, '\u{268F}');
    }

    #[test]
    fn test_four_images_pad() {
        assert_eq!(FOUR_IMAGES_PAD[0], '⚌');
        assert_eq!(FOUR_IMAGES_PAD[1], '⚍');
        assert_eq!(FOUR_IMAGES_PAD[2], '⚎');
        assert_eq!(FOUR_IMAGES_PAD[3], '⚏');
    }

    #[test]
    fn test_is_four_images_padding() {
        assert!(is_four_images_padding(PAD_1));
        assert!(is_four_images_padding(PAD_2));
        assert!(is_four_images_padding(PAD_3));
        assert!(is_four_images_padding(PAD_4));
        assert!(!is_four_images_padding('䷀'));
        assert!(!is_four_images_padding('='));
    }
}
