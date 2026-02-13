//! # 易经Base64编解码库
//!
//! 这个库使用易经64卦的Unicode符号（䷀-䷿）替代传统base64字符集实现编解码功能。
//!
//! ## 示例
//!
//! ```
//! use iching_base64::{encode, decode, KING_WEN, BINARY};
//!
//! // 使用默认（文王卦序）
//! let original = b"Hello, World!";
//! let encoded = encode(original);
//! let decoded = decode(&encoded).unwrap();
//! assert_eq!(original, decoded.as_slice());
//!
//! // 使用预定义编码器
//! let encoded = KING_WEN.encode(original);
//! let encoded = BINARY.encode(original);
//! ```
//!
//! ## 特性
//!
//! - 使用64卦Unicode字符（U+4DC0 到 U+4DFF）
//! - 支持文王卦序、二进制顺序和自定义顺序
//! - 使用四象填充（⚌⚍⚎⚏）

pub mod hexagrams;
pub mod error;
pub mod padding;
pub mod order;
pub mod encoder;
pub mod decoder;

// 公共API导出
pub use error::DecodeError;
pub use order::HexagramOrder;
pub use encoder::{IchingEncoder, encode, encode_with_order, KING_WEN, BINARY};
pub use decoder::{IchingDecoder, decode, decode_with_order};
pub use hexagrams::{Hexagram, HEXAGRAMS, PAD_1, PAD_2, PAD_3, PAD_4};
pub use padding::{FOUR_IMAGES_PAD, is_four_images_padding};

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_encode_decode_roundtrip() {
        let original = b"Hello, World!";
        let encoded = encode(original);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(original, decoded.as_slice());
    }

    #[test]
    fn test_encode_empty() {
        let encoded = encode(&[]);
        assert_eq!(encoded, "");
    }

    #[test]
    fn test_decode_empty() {
        let decoded = decode("").unwrap();
        assert_eq!(decoded, Vec::<u8>::new());
    }

    #[test]
    fn test_encode_single_byte() {
        let data = b"A";
        let encoded = encode(data);
        assert_eq!(encoded.chars().count(), 4);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(data.to_vec(), decoded);
    }

    #[test]
    fn test_encode_two_bytes() {
        let data = b"AB";
        let encoded = encode(data);
        assert_eq!(encoded.chars().count(), 4);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(data.to_vec(), decoded);
    }

    #[test]
    fn test_encode_three_bytes() {
        let data = b"ABC";
        let encoded = encode(data);
        assert_eq!(encoded.chars().count(), 4);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(data.to_vec(), decoded);
    }

    #[test]
    fn test_all_byte_values() {
        let mut data = Vec::new();
        for i in 0..=255 {
            data.push(i);
        }
        let encoded = encode(&data);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(data, decoded);
    }

    #[test]
    fn test_chinese_characters() {
        let original = "易经六十四卦";
        let encoded = encode(original.as_bytes());
        let decoded = decode(&encoded).unwrap();
        assert_eq!(original.as_bytes(), decoded.as_slice());
    }

    #[test]
    fn test_with_binary_order() {
        let order = HexagramOrder::Binary;
        let data = b"Test";
        let encoded = encode_with_order(data, &order);
        let decoded = decode_with_order(&encoded, &order).unwrap();
        assert_eq!(data.to_vec(), decoded);
    }

    #[test]
    fn test_with_custom_order() {
        let mut custom = Vec::new();
        for i in (0..64).rev() {
            custom.push(char::from_u32(0x4DC0 + i).unwrap());
        }
        let order = HexagramOrder::Custom(custom);
        let data = b"Hi";
        let encoded = encode_with_order(data, &order);
        let decoded = decode_with_order(&encoded, &order).unwrap();
        assert_eq!(data.to_vec(), decoded);
    }

    #[test]
    fn test_encoder_decoder_builder() {
        let data = b"Builder pattern test";

        let encoder = IchingEncoder::new()
            .with_order(HexagramOrder::Binary);

        let decoder = IchingDecoder::new()
            .with_order(HexagramOrder::Binary);

        let encoded = encoder.encode(data);
        let decoded = decoder.decode(&encoded).unwrap();

        assert_eq!(data.to_vec(), decoded);
    }

    #[test]
    fn test_decode_invalid_hexagram() {
        let result = decode("ABABC===");
        assert!(matches!(result, Err(DecodeError::InvalidHexagram { .. })));
    }

    #[test]
    fn test_decode_invalid_length() {
        let result = decode("䷀䷁");
        assert!(matches!(result, Err(DecodeError::InvalidLength)));
    }

    #[test]
    fn test_hexagram_constants() {
        assert_eq!(PAD_1, '\u{268C}');
        assert_eq!(PAD_2, '\u{268D}');
        assert_eq!(PAD_3, '\u{268E}');
        assert_eq!(PAD_4, '\u{268F}');
    }

    #[test]
    fn test_hexagrams_array() {
        assert_eq!(HEXAGRAMS.len(), 64);
        assert_eq!(HEXAGRAMS[0].symbol, '䷀');
        assert_eq!(HEXAGRAMS[0].name, "乾");
        assert_eq!(HEXAGRAMS[1].symbol, '䷁');
        assert_eq!(HEXAGRAMS[1].name, "坤");
    }

    #[test]
    fn test_encoding_output_format() {
        let data = b"ABC";
        let encoded = encode(data);
        for c in encoded.chars() {
            assert!(
                (c >= '\u{4DC0}' && c <= '\u{4DFF}') ||
                c == PAD_1 || c == PAD_2 || c == PAD_3 || c == PAD_4
            );
        }
    }

    #[test]
    fn test_long_text() {
        let text = "The quick brown fox jumps over the lazy dog. \
                    易经六十四卦是《周易》中的基本符号系统。";
        let encoded = encode(text.as_bytes());
        let decoded = decode(&encoded).unwrap();
        assert_eq!(text.as_bytes(), decoded.as_slice());
    }

    #[test]
    fn test_predefined_encoders() {
        let data = b"test";

        let king_wen_encoded = KING_WEN.encode(data);
        let binary_encoded = BINARY.encode(data);

        assert!(king_wen_encoded.chars().count() > 0);
        assert!(binary_encoded.chars().count() > 0);
    }
}
