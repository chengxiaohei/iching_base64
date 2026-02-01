// 64卦Unicode字符定义 (U+4DC0 到 U+4DFF)

// 四象填充字符
pub const PAD_1: char = '\u{268C}'; // ⚌ - 太阳/老阳
pub const PAD_2: char = '\u{268D}'; // ⸍ - 少阴
pub const PAD_3: char = '\u{268E}'; // ⸎ - 少阳
pub const PAD_4: char = '\u{268F}'; // ⸏ - 太阴/老阴

// 64卦字符范围
pub const FIRST_HEXAGRAM: char = '\u{4DC0}'; // ䷀
pub const LAST_HEXAGRAM: char = '\u{4DFF}';  // ䷿

// 卦象结构
#[derive(Debug, Clone, Copy)]
pub struct Hexagram {
    pub symbol: char,           // Unicode符号 (䷀-䷿)
    pub name: &'static str,     // 中文名称
    pub pinyin: &'static str,   // 拼音
    pub lines: [bool; 6],       // 六爻 (true=阳, false=阴)，从下到上
}

// 64卦完整定义（按Unicode顺序）
pub const HEXAGRAMS: [Hexagram; 64] = [
    // ䷀ - 乾
    Hexagram { symbol: '䷀', name: "乾", pinyin: "qian", lines: [true, true, true, true, true, true] },
    // ䷁ - 坤
    Hexagram { symbol: '䷁', name: "坤", pinyin: "kun", lines: [false, false, false, false, false, false] },
    // ䷂ - 屯
    Hexagram { symbol: '䷂', name: "屯", pinyin: "tun", lines: [true, false, false, true, false, false] },
    // ䷃ - 蒙
    Hexagram { symbol: '䷃', name: "蒙", pinyin: "meng", lines: [false, false, true, false, false, true] },
    // ䷄ - 需
    Hexagram { symbol: '䷄', name: "需", pinyin: "xu", lines: [true, true, true, false, false, true] },
    // ䷅ - 讼
    Hexagram { symbol: '䷅', name: "讼", pinyin: "song", lines: [true, false, false, true, true, true] },
    // ䷆ - 师
    Hexagram { symbol: '䷆', name: "师", pinyin: "shi", lines: [false, false, false, true, false, false] },
    // ䷇ - 比
    Hexagram { symbol: '䷇', name: "比", pinyin: "bi", lines: [false, false, true, false, false, false] },
    // ䷈ - 小畜
    Hexagram { symbol: '䷈', name: "小畜", pinyin: "xiao_chu", lines: [true, true, false, true, true, true] },
    // ䷉ - 履
    Hexagram { symbol: '䷉', name: "履", pinyin: "lv", lines: [true, true, true, false, true, true] },
    // ䷊ - 泰
    Hexagram { symbol: '䷊', name: "泰", pinyin: "tai", lines: [false, false, false, true, true, true] },
    // ䷋ - 否
    Hexagram { symbol: '䷋', name: "否", pinyin: "pi", lines: [true, true, true, false, false, false] },
    // ䷌ - 同人
    Hexagram { symbol: '䷌', name: "同人", pinyin: "tong_ren", lines: [true, true, true, true, false, true] },
    // ䷍ - 大有
    Hexagram { symbol: '䷍', name: "大有", pinyin: "da_you", lines: [true, false, true, true, true, true] },
    // ䷎ - 谦
    Hexagram { symbol: '䷎', name: "谦", pinyin: "qian", lines: [false, false, false, false, true, false] },
    // ䷏ - 豫
    Hexagram { symbol: '䷏', name: "豫", pinyin: "yu", lines: [false, true, false, false, false, false] },
    // ䷐ - 随
    Hexagram { symbol: '䷐', name: "随", pinyin: "sui", lines: [false, true, true, false, true, true] },
    // ䷑ - 蛊
    Hexagram { symbol: '䷑', name: "蛊", pinyin: "gu", lines: [true, true, false, true, true, false] },
    // ䷒ - 临
    Hexagram { symbol: '䷒', name: "临", pinyin: "lin", lines: [false, false, false, true, true, false] },
    // ䷓ - 观
    Hexagram { symbol: '䷓', name: "观", pinyin: "guan", lines: [false, true, true, false, false, false] },
    // ䷔ - 噬嗑
    Hexagram { symbol: '䷔', name: "噬嗑", pinyin: "shi_ke", lines: [true, false, true, false, false, true] },
    // ䷕ - 贲
    Hexagram { symbol: '䷕', name: "贲", pinyin: "bi", lines: [true, false, false, true, false, true] },
    // ䷖ - 剥
    Hexagram { symbol: '䷖', name: "剥", pinyin: "bo", lines: [false, false, false, false, false, true] },
    // ䷗ - 复
    Hexagram { symbol: '䷗', name: "复", pinyin: "fu", lines: [true, false, false, false, false, false] },
    // ䷘ - 无妄
    Hexagram { symbol: '䷘', name: "无妄", pinyin: "wu_wang", lines: [true, false, true, true, true, true] },
    // ䷙ - 大畜
    Hexagram { symbol: '䷙', name: "大畜", pinyin: "da_chu", lines: [true, true, true, true, false, true] },
    // ䷚ - 颐
    Hexagram { symbol: '䷚', name: "颐", pinyin: "yi", lines: [false, true, false, false, false, true] },
    // ䷛ - 大过
    Hexagram { symbol: '䷛', name: "大过", pinyin: "da_guo", lines: [true, false, false, false, false, true] },
    // ䷜ - 坎
    Hexagram { symbol: '䷜', name: "坎", pinyin: "kan", lines: [false, true, false, false, true, false] },
    // ䷝ - 离
    Hexagram { symbol: '䷝', name: "离", pinyin: "li", lines: [true, false, true, true, false, true] },
    // ䷞ - 咸
    Hexagram { symbol: '䷞', name: "咸", pinyin: "xian", lines: [false, true, true, false, true, true] },
    // ䷟ - 恒
    Hexagram { symbol: '䷟', name: "恒", pinyin: "heng", lines: [true, true, false, true, true, false] },
    // ䷠ - 遯
    Hexagram { symbol: '䷠', name: "遯", pinyin: "dun", lines: [true, true, true, false, false, true] },
    // ䷡ - 大壮
    Hexagram { symbol: '䷡', name: "大壮", pinyin: "da_zhuang", lines: [true, false, false, true, true, true] },
    // ䷢ - 晋
    Hexagram { symbol: '䷢', name: "晋", pinyin: "jin", lines: [false, true, false, false, false, true] },
    // ䷣ - 明夷
    Hexagram { symbol: '䷣', name: "明夷", pinyin: "ming_yi", lines: [true, false, false, false, false, true] },
    // ䷤ - 家人
    Hexagram { symbol: '䷤', name: "家人", pinyin: "jia_ren", lines: [true, false, true, false, true, true] },
    // ䷥ - 睽
    Hexagram { symbol: '䷥', name: "睽", pinyin: "kui", lines: [true, true, false, true, false, true] },
    // ䷦ - 蹇
    Hexagram { symbol: '䷦', name: "蹇", pinyin: "jian", lines: [false, true, false, false, true, false] },
    // ䷧ - 解
    Hexagram { symbol: '䷧', name: "解", pinyin: "jie", lines: [false, true, false, true, false, false] },
    // ䷨ - 损
    Hexagram { symbol: '䷨', name: "损", pinyin: "sun", lines: [false, true, true, false, false, true] },
    // ䷩ - 益
    Hexagram { symbol: '䷩', name: "益", pinyin: "yi", lines: [true, false, false, true, true, false] },
    // ䷪ - 夬
    Hexagram { symbol: '䷪', name: "夬", pinyin: "guai", lines: [true, true, true, true, false, false] },
    // ䷫ - 姤
    Hexagram { symbol: '䷫', name: "姤", pinyin: "gou", lines: [false, false, true, true, true, true] },
    // ䷬ - 萃
    Hexagram { symbol: '䷬', name: "萃", pinyin: "cui", lines: [false, false, false, true, true, false] },
    // ䷭ - 升
    Hexagram { symbol: '䷭', name: "升", pinyin: "sheng", lines: [false, true, true, false, false, false] },
    // ䷮ - 困
    Hexagram { symbol: '䷮', name: "困", pinyin: "kun", lines: [true, false, false, false, true, false] },
    // ䷯ - 井
    Hexagram { symbol: '䷯', name: "井", pinyin: "jing", lines: [false, true, false, false, false, true] },
    // ䷰ - 革
    Hexagram { symbol: '䷰', name: "革", pinyin: "ge", lines: [true, false, true, true, false, false] },
    // ䷱ - 鼎
    Hexagram { symbol: '䷱', name: "鼎", pinyin: "ding", lines: [false, false, true, true, false, true] },
    // ䷲ - 震
    Hexagram { symbol: '䷲', name: "震", pinyin: "zhen", lines: [false, true, false, false, true, false] },
    // ䷳ - 艮
    Hexagram { symbol: '䷳', name: "艮", pinyin: "gen", lines: [true, false, false, false, true, false] },
    // ䷴ - 渐
    Hexagram { symbol: '䷴', name: "渐", pinyin: "jian", lines: [false, true, false, true, false, false] },
    // ䷵ - 归妹
    Hexagram { symbol: '䷵', name: "归妹", pinyin: "gui_mei", lines: [true, false, false, true, false, true] },
    // ䷶ - 丰
    Hexagram { symbol: '䷶', name: "丰", pinyin: "feng", lines: [false, true, false, true, false, true] },
    // ䷷ - 旅
    Hexagram { symbol: '䷷', name: "旅", pinyin: "lv", lines: [true, false, true, false, false, true] },
    // ䷸ - 巽
    Hexagram { symbol: '䷸', name: "巽", pinyin: "xun", lines: [false, true, true, false, true, true] },
    // ䷹ - 兑
    Hexagram { symbol: '䷹', name: "兑", pinyin: "dui", lines: [true, true, false, true, true, false] },
    // ䷺ - 涣
    Hexagram { symbol: '䷺', name: "涣", pinyin: "huan", lines: [true, false, true, false, true, false] },
    // ䷻ - 节
    Hexagram { symbol: '䷻', name: "节", pinyin: "jie", lines: [false, true, true, false, true, false] },
    // ䷼ - 中孚
    Hexagram { symbol: '䷼', name: "中孚", pinyin: "zhong_fu", lines: [true, false, false, true, true, false] },
    // ䷽ - 小过
    Hexagram { symbol: '䷽', name: "小过", pinyin: "xiao_guo", lines: [false, true, true, false, false, true] },
    // ䷾ - 既济
    Hexagram { symbol: '䷾', name: "既济", pinyin: "ji_ji", lines: [true, false, true, false, true, false] },
    // ䷿ - 未济
    Hexagram { symbol: '䷿', name: "未济", pinyin: "wei_ji", lines: [false, true, false, true, false, true] },
];

// 检查字符是否为有效的卦象符号
pub fn is_hexagram(c: char) -> bool {
    c >= FIRST_HEXAGRAM && c <= LAST_HEXAGRAM
}

// 检查字符是否为有效的填充字符
pub fn is_padding_char(c: char) -> bool {
    matches!(c, PAD_1 | PAD_2 | PAD_3 | PAD_4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hexagram_range() {
        assert_eq!(FIRST_HEXAGRAM as u32, 0x4DC0);
        assert_eq!(LAST_HEXAGRAM as u32, 0x4DFF);
    }

    #[test]
    fn test_is_hexagram() {
        assert!(is_hexagram('䷀'));
        assert!(is_hexagram('䷿'));
        assert!(!is_hexagram('A'));
        assert!(!is_hexagram('⚌'));
    }

    #[test]
    fn test_is_padding_char() {
        assert!(is_padding_char(PAD_1));
        assert!(is_padding_char(PAD_2));
        assert!(is_padding_char(PAD_3));
        assert!(is_padding_char(PAD_4));
        assert!(!is_padding_char('䷀'));
    }
}
