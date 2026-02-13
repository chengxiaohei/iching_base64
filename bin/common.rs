use iching_base64::HexagramOrder;
use std::fs::File;
use std::io::{self, Read, Write, BufWriter};
use std::path::PathBuf;

/// CLI配置选项
#[derive(Debug, Clone)]
pub struct Config {
    /// 输入源：None表示stdin
    pub input: Option<PathBuf>,
    /// 直接输入的字符串（优先级高于input文件）
    pub text: Option<String>,
    /// 输出目标：None表示stdout
    pub output: Option<PathBuf>,
    /// 卦序
    pub order: HexagramOrder,
}

impl Config {
    pub fn new() -> Self {
        Config {
            input: None,
            text: None,
            output: None,
            order: HexagramOrder::default(),
        }
    }

    pub fn with_input(mut self, input: Option<PathBuf>) -> Self {
        self.input = input;
        self
    }

    pub fn with_text(mut self, text: Option<String>) -> Self {
        self.text = text;
        self
    }

    pub fn with_output(mut self, output: Option<PathBuf>) -> Self {
        self.output = output;
        self
    }

    pub fn with_order(mut self, order: HexagramOrder) -> Self {
        self.order = order;
        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

/// 读取输入数据
pub fn read_input(input: &Option<PathBuf>, text: &Option<String>) -> io::Result<Vec<u8>> {
    // 优先使用直接输入的文本
    if let Some(ref text_content) = text {
        return Ok(text_content.as_bytes().to_vec());
    }

    match input {
        Some(path) => {
            let mut file = File::open(path)?;
            let mut buffer = Vec::new();
            file.read_to_end(&mut buffer)?;
            Ok(buffer)
        }
        None => {
            let mut buffer = Vec::new();
            io::stdin().read_to_end(&mut buffer)?;
            Ok(buffer)
        }
    }
}

/// 写入输出数据
pub fn write_output(output: &Option<PathBuf>, data: &[u8]) -> io::Result<()> {
    match output {
        Some(path) => {
            let file = File::create(path)?;
            let mut writer = BufWriter::new(file);
            writer.write_all(data)?;
            writer.flush()?;
        }
        None => {
            let stdout = io::stdout();
            let mut writer = BufWriter::new(stdout.lock());
            writer.write_all(data)?;
            writer.flush()?;
        }
    }
    Ok(())
}

/// 写入文本输出
pub fn write_text_output(output: &Option<PathBuf>, text: &str) -> io::Result<()> {
    write_output(output, text.as_bytes())
}

/// 解析卦序字符串
pub fn parse_order(order_str: &str) -> HexagramOrder {
    match order_str.to_lowercase().as_str() {
        "kingwen" | "king-wen" | "kw" => HexagramOrder::KingWen,
        "binary" | "bin" => HexagramOrder::Binary,
        _ => {
            eprintln!("警告: 未知的卦序 '{}', 使用默认的文王卦序", order_str);
            HexagramOrder::KingWen
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_order() {
        assert!(matches!(parse_order("kingwen"), HexagramOrder::KingWen));
        assert!(matches!(parse_order("binary"), HexagramOrder::Binary));
        assert!(matches!(parse_order("kw"), HexagramOrder::KingWen));
        assert!(matches!(parse_order("bin"), HexagramOrder::Binary));
    }
}
