
// 文王卦序 (传统周易顺序)
// 这里使用Unicode顺序作为默认，实际文王卦序需要按历史顺序排列
const KING_WEN_ORDER: [char; 64] = [
    '䷀', '䷁', '䷂', '䷃', '䷄', '䷅', '䷆', '䷇', // 1-8
    '䷈', '䷉', '䷊', '䷋', '䷌', '䷍', '䷎', '䷏', // 9-16
    '䷐', '䷑', '䷒', '䷓', '䷔', '䷕', '䷖', '䷗', // 17-24
    '䷘', '䷙', '䷚', '䷛', '䷜', '䷝', '䷞', '䷟', // 25-32
    '䷠', '䷡', '䷢', '䷣', '䷤', '䷥', '䷦', '䷧', // 33-40
    '䷨', '䷩', '䷪', '䷫', '䷬', '䷭', '䷮', '䷯', // 41-48
    '䷰', '䷱', '䷲', '䷳', '䷴', '䷵', '䷶', '䷷', // 49-56
    '䷸', '䷹', '䷺', '䷻', '䷼', '䷽', '䷾', '䷿', // 57-64
];

// 生成二进制顺序的卦象字符集
const fn binary_order() -> [char; 64] {
    let mut order = ['\0'; 64];
    let mut i = 0;
    while i < 64 {
        // 将索引转换为Unicode字符
        order[i] = unsafe { char::from_u32_unchecked(0x4DC0 + i as u32) };
        i += 1;
    }
    order
}

const BINARY_ORDER: [char; 64] = binary_order();

/// 卦象字符集顺序
#[derive(Debug, Clone, Default)]
pub enum HexagramOrder {
    /// 文王卦序（传统周易顺序）
    #[default]
    KingWen,
    /// 二进制顺序（Unicode顺序）
    Binary,
    /// 用户自定义顺序
    Custom(Vec<char>),
}

impl HexagramOrder {
    /// 字符 → 索引 (用于解码)
    pub fn char_to_index(&self, c: char) -> Option<usize> {
        match self {
            HexagramOrder::KingWen => KING_WEN_ORDER.iter().position(|&x| x == c),
            HexagramOrder::Binary => {
                // 对于二进制顺序，直接计算Unicode偏移
                if ('\u{4DC0}'..='\u{4DFF}').contains(&c) {
                    Some((c as u32 - 0x4DC0) as usize)
                } else {
                    None
                }
            }
            HexagramOrder::Custom(custom) => custom.iter().position(|&x| x == c),
        }
    }

    /// 索引 → 字符 (用于编码)
    pub fn index_to_char(&self, idx: usize) -> Option<char> {
        match self {
            HexagramOrder::KingWen => KING_WEN_ORDER.get(idx).copied(),
            HexagramOrder::Binary => BINARY_ORDER.get(idx).copied(),
            HexagramOrder::Custom(custom) => custom.get(idx).copied(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_order() {
        let order = HexagramOrder::Binary;
        assert_eq!(order.index_to_char(0), Some('䷀'));
        assert_eq!(order.index_to_char(63), Some('䷿'));
        assert_eq!(order.index_to_char(64), None);
    }

    #[test]
    fn test_char_to_index() {
        let order = HexagramOrder::Binary;
        assert_eq!(order.char_to_index('䷀'), Some(0));
        assert_eq!(order.char_to_index('䷿'), Some(63));
        assert_eq!(order.char_to_index('A'), None);
    }

    #[test]
    fn test_custom_order() {
        // Build a full custom charset
        let mut custom = Vec::new();
        for i in (0..64).rev() {
            custom.push(char::from_u32(0x4DC0 + i).unwrap());
        }
        let order = HexagramOrder::Custom(custom);
        assert_eq!(order.index_to_char(0), Some('䷿'));
        assert_eq!(order.index_to_char(1), Some('䷾'));
        assert_eq!(order.index_to_char(63), Some('䷀'));
        assert_eq!(order.index_to_char(64), None);
    }
}
