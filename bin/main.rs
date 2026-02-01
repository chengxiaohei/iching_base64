mod common;

use clap::Parser;
use common::{Config, read_input, write_output, write_text_output, parse_order, parse_padding};
use iching_base64::{IchingEncoder, IchingDecoder, HexagramOrder, DecodeError};
use std::path::PathBuf;

/// 易经Base64编解码工具
///
/// 使用易经64卦符号（䷀-䷿）进行base64编码和解码
#[derive(Parser, Debug)]
#[command(name = "iching-base64")]
#[command(author = "I Ching Base64 Contributors")]
#[command(version = "0.1.0")]
#[command(about = "易经Base64编解码工具", long_about = "使用易经64卦符号进行base64风格的编码和解码。\
卦象范围：䷀-䷿ (U+4DC0-U+4DFF)

必须指定 -e (编码) 或 -d (解码) 选项之一。")]
struct Args {
    /// 执行编码操作
    #[arg(short, long, conflicts_with = "decode")]
    encode: bool,

    /// 执行解码操作
    #[arg(short, long, conflicts_with = "encode")]
    decode: bool,

    /// 直接输入的文本内容（与 -i 互斥，必须指定其中一个）
    #[arg(short, long, value_name = "TEXT", conflicts_with = "input")]
    text: Option<String>,

    /// 输入文件路径（与 -t 互斥，必须指定其中一个）
    #[arg(short, long, value_name = "FILE")]
    input: Option<PathBuf>,

    /// 输出文件路径（不指定则输出到终端）
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// 卦序类型: kingwen(文王卦序), binary(二进制顺序)
    #[arg(long, value_name = "ORDER", default_value = "kingwen")]
    order: String,

    /// 填充样式: standard(标准=), four(四象⚌⚍⚎⚏)
    #[arg(long, value_name = "STYLE", default_value = "four")]
    padding: String,

    /// 安静模式，不输出编码/解码信息
    #[arg(short, long)]
    quiet: bool,
}

fn run_encode(config: &Config, quiet: bool) {
    let input_data = read_input(&config.input, &config.text).expect("无法读取输入");

    if input_data.is_empty() {
        if !quiet {
            eprintln!("警告: 输入为空");
        }
        let _ = write_text_output(&config.output, "");
        return;
    }

    let encoder = IchingEncoder::new()
        .with_order(config.order.clone())
        .with_padding(config.padding);

    let encoded = encoder.encode(&input_data);

    write_text_output(&config.output, &encoded).expect("无法写入输出");

    if !quiet && config.output.is_none() {
        eprintln!("\n[编码信息]");
        eprintln!("  原始字节: {}", input_data.len());
        eprintln!("  编码字符: {}", encoded.chars().count());
        eprintln!("  卦序: {}", match config.order {
            HexagramOrder::KingWen => "文王卦序",
            HexagramOrder::Binary => "二进制顺序",
            HexagramOrder::Custom(_) => "自定义",
        });
    }
}

fn run_decode(config: &Config, quiet: bool) {
    let input_data = read_input(&config.input, &config.text).expect("无法读取输入");

    if input_data.is_empty() {
        if !quiet {
            eprintln!("警告: 输入为空");
        }
        let _ = write_output(&config.output, &[]);
        return;
    }

    let input_str = String::from_utf8_lossy(&input_data);

    let decoder = IchingDecoder::new()
        .with_order(config.order.clone())
        .with_padding(config.padding);

    let decoded = decoder.decode(&input_str).unwrap_or_else(|e| {
        match e {
            DecodeError::InvalidHexagram { pos, char } => {
                eprintln!("解码错误: 位置 {} 处有无效字符 '{}'", pos, char);
                eprintln!("提示: 请确保输入只包含易经卦象字符（䷀-䷿）和填充字符");
                std::process::exit(1);
            }
            DecodeError::InvalidLength => {
                eprintln!("解码错误: 输入长度无效");
                eprintln!("提示: 易经Base64编码的字符数必须是4的倍数");
                std::process::exit(1);
            }
            DecodeError::InvalidPadding => {
                eprintln!("解码错误: 填充无效");
                std::process::exit(1);
            }
        }
    });

    write_output(&config.output, &decoded).expect("无法写入输出");

    if !quiet && config.output.is_none() {
        eprintln!("\n[解码信息]");
        eprintln!("  编码字符: {}", input_str.chars().count());
        eprintln!("  解码字节: {}", decoded.len());
        eprintln!("  卦序: {}", match config.order {
            HexagramOrder::KingWen => "文王卦序",
            HexagramOrder::Binary => "二进制顺序",
            HexagramOrder::Custom(_) => "自定义",
        });
    }
}

fn main() {
    let args = Args::parse();

    // 验证：必须指定 -e 或 -d 之一
    if !args.encode && !args.decode {
        eprintln!("错误: 必须指定 -e (编码) 或 -d (解码) 选项之一");
        eprintln!("使用 --help 查看帮助信息");
        std::process::exit(1);
    }

    // 验证：必须指定 -i 或 -t 之一
    if args.input.is_none() && args.text.is_none() {
        eprintln!("错误: 必须指定 -i <文件> 或 -t <文本> 选项之一");
        eprintln!("使用 --help 查看帮助信息");
        std::process::exit(1);
    }

    // 构建配置
    let config = Config::new()
        .with_input(args.input)
        .with_text(args.text)
        .with_output(args.output)
        .with_order(parse_order(&args.order))
        .with_padding(parse_padding(&args.padding));

    // 根据选项决定执行编码还是解码
    if args.decode {
        run_decode(&config, args.quiet);
    } else {
        run_encode(&config, args.quiet);
    }
}
