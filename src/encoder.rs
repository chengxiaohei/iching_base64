use crate::order::HexagramOrder;
use crate::padding;

/// 易经Base64编码器
#[derive(Debug, Clone)]
pub struct IchingEncoder {
    order: HexagramOrder,
}

impl IchingEncoder {
    /// 创建新的编码器（默认：文王卦序）
    pub fn new() -> Self {
        Self::king_wen()
    }

    /// 文王卦序编码器
    pub fn king_wen() -> Self {
        IchingEncoder {
            order: HexagramOrder::KingWen,
        }
    }

    /// 二进制顺序编码器
    pub fn binary() -> Self {
        IchingEncoder {
            order: HexagramOrder::Binary,
        }
    }

    /// 设置卦序
    pub fn with_order(mut self, order: HexagramOrder) -> Self {
        self.order = order;
        self
    }

    /// 编码字节数据
    pub fn encode(&self, data: &[u8]) -> String {
        if data.is_empty() {
            return String::new();
        }

        let mut result = String::new();
        let chunks = data.chunks(3);

        for chunk in chunks {
            let mut buffer = [0u8; 3];
            buffer[..chunk.len()].copy_from_slice(chunk);

            // 将3个字节转换为4个6位值
            let n = ((buffer[0] as u32) << 16)
                | ((buffer[1] as u32) << 8)
                | (buffer[2] as u32);

            let indices = [
                ((n >> 18) & 0x3F) as usize,
                ((n >> 12) & 0x3F) as usize,
                ((n >> 6) & 0x3F) as usize,
                (n & 0x3F) as usize,
            ];

            // 根据有效字节数决定输出字符数
            let output_count = match chunk.len() {
                1 => 2,
                2 => 3,
                _ => 4,
            };

            for &idx in indices.iter().take(output_count) {
                if let Some(c) = self.order.index_to_char(idx) {
                    result.push(c);
                }
            }

            // 添加四象填充
            let padding_count = 4 - output_count;
            for i in 0..padding_count {
                result.push(padding::FOUR_IMAGES_PAD[i]);
            }
        }

        result
    }
}

impl Default for IchingEncoder {
    fn default() -> Self {
        Self::new()
    }
}

/// 文王卦序编码器（四象填充）
pub const KING_WEN: IchingEncoder = IchingEncoder {
    order: HexagramOrder::KingWen,
};

/// 二进制顺序编码器（四象填充）
pub const BINARY: IchingEncoder = IchingEncoder {
    order: HexagramOrder::Binary,
};

/// 便捷函数：使用默认配置编码
pub fn encode(data: &[u8]) -> String {
    KING_WEN.encode(data)
}

/// 便捷函数：使用指定卦序编码
pub fn encode_with_order(data: &[u8], order: &HexagramOrder) -> String {
    IchingEncoder::new().with_order(order.clone()).encode(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_empty() {
        let encoder = IchingEncoder::new();
        assert_eq!(encoder.encode(&[]), "");
    }

    #[test]
    fn test_encode_single_byte() {
        let encoder = IchingEncoder::new();
        // 'A' = 0x41 = 01000001
        // 分组: 010000 01[0000] -> 16, 1
        let result = encoder.encode(&[0x41]);
        assert_eq!(result.chars().count(), 4); // 2字符 + 2填充
    }

    #[test]
    fn test_encode_two_bytes() {
        let encoder = IchingEncoder::new();
        let result = encoder.encode(&[0x41, 0x42]);
        assert_eq!(result.chars().count(), 4); // 3字符 + 1填充
    }

    #[test]
    fn test_encode_three_bytes() {
        let encoder = IchingEncoder::new();
        let result = encoder.encode(&[0x41, 0x42, 0x43]);
        assert_eq!(result.chars().count(), 4); // 4字符，无填充
    }

    #[test]
    fn test_encode_hello_world() {
        let data = b"Hello, World!";
        let result = encode(data);
        // "Hello, World!" 13字节 -> 需要 ceil(13/3)*4 = 20字符
        assert_eq!(result.chars().count(), 20);
    }

    #[test]
    fn test_encode_with_four_images_padding() {
        let data = b"A";

        let encoder = IchingEncoder::new();
        let result = encoder.encode(data);
        // FourImages padding uses ⚌⚍⚎⚏
        let last_two: String = result.chars().rev().take(2).collect();
        let last_two_rev: String = last_two.chars().rev().collect();
        assert!(last_two_rev == "⚌⚍");
    }
}
