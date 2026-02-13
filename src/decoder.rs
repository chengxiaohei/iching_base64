use crate::error::DecodeError;
use crate::order::HexagramOrder;
use crate::padding;

/// 易经Base64解码器
#[derive(Debug, Clone)]
pub struct IchingDecoder {
    order: HexagramOrder,
}

impl IchingDecoder {
    /// 创建新的解码器（默认：文王卦序）
    pub fn new() -> Self {
        Self::king_wen()
    }

    /// 文王卦序解码器
    pub fn king_wen() -> Self {
        IchingDecoder {
            order: HexagramOrder::KingWen,
        }
    }

    /// 二进制顺序解码器
    pub fn binary() -> Self {
        IchingDecoder {
            order: HexagramOrder::Binary,
        }
    }

    /// 设置卦序
    pub fn with_order(mut self, order: HexagramOrder) -> Self {
        self.order = order;
        self
    }

    /// 解码易经Base64字符串
    pub fn decode(&self, input: &str) -> Result<Vec<u8>, DecodeError> {
        if input.is_empty() {
            return Ok(Vec::new());
        }

        // 检查长度是否为4的倍数
        if !input.chars().count().is_multiple_of(4) {
            return Err(DecodeError::InvalidLength);
        }

        let mut result = Vec::new();
        let chars: Vec<char> = input.chars().collect();

        for chunk in chars.chunks(4) {
            // 解码4个字符
            let mut indices = [0u8; 4];
            let mut valid_count = 0;

            for (i, &c) in chunk.iter().enumerate() {
                // 检查是否为四象填充字符
                if padding::is_four_images_padding(c) {
                    // 遇到填充字符，后面的字符也应该是填充
                    break;
                }

                match self.order.char_to_index(c) {
                    Some(idx) => {
                        indices[i] = idx as u8;
                        valid_count += 1;
                    }
                    None => {
                        return Err(DecodeError::InvalidHexagram {
                            pos: i + chunk.len() * (result.len() / 3),
                            char: c,
                        });
                    }
                }
            }

            // 根据有效字符数决定输出字节数
            let output_bytes = match valid_count {
                2 => 1,
                3 => 2,
                4 => 3,
                _ => return Err(DecodeError::InvalidLength),
            };

            // 将4个6位值重新组合为字节
            let n = ((indices[0] as u32) << 18)
                | ((indices[1] as u32) << 12)
                | ((indices[2] as u32) << 6)
                | (indices[3] as u32);

            match output_bytes {
                1 => {
                    result.push(((n >> 16) & 0xFF) as u8);
                }
                2 => {
                    result.push(((n >> 16) & 0xFF) as u8);
                    result.push(((n >> 8) & 0xFF) as u8);
                }
                3 => {
                    result.push(((n >> 16) & 0xFF) as u8);
                    result.push(((n >> 8) & 0xFF) as u8);
                    result.push((n & 0xFF) as u8);
                }
                _ => unreachable!(),
            }
        }

        Ok(result)
    }
}

impl Default for IchingDecoder {
    fn default() -> Self {
        Self::new()
    }
}

/// 文王卦序解码器（四象填充）
pub const KING_WEN: IchingDecoder = IchingDecoder {
    order: HexagramOrder::KingWen,
};

/// 二进制顺序解码器（四象填充）
pub const BINARY: IchingDecoder = IchingDecoder {
    order: HexagramOrder::Binary,
};

/// 便捷函数：使用默认配置解码
pub fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    KING_WEN.decode(input)
}

/// 便捷函数：使用指定卦序解码
pub fn decode_with_order(input: &str, order: &HexagramOrder) -> Result<Vec<u8>, DecodeError> {
    IchingDecoder::new().with_order(order.clone()).decode(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_empty() {
        let decoder = IchingDecoder::new();
        assert_eq!(decoder.decode("").unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn test_decode_invalid_length() {
        let decoder = IchingDecoder::new();
        assert!(decoder.decode("䷀").is_err());
        assert!(decoder.decode("䷀䷁䷁").is_err());
    }

    #[test]
    fn test_decode_invalid_char() {
        let decoder = IchingDecoder::new();
        let result = decoder.decode("䷀䷁A=");
        assert!(matches!(result, Err(DecodeError::InvalidHexagram { .. })));
    }
}
