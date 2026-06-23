use clap::{Parser, Subcommand};
use devhub_core::{base64_tool, hash_tool, json_tool, port_tool, timestamp_tool, url_tool};

#[derive(Parser)]
#[command(name = "devhub", version, about = "开发者本地工具箱")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Base64 编码
    B64Encode { text: String },
    /// Base64 解码
    B64Decode { text: String },
    /// 时间戳 → 可读日期
    Ts { timestamp: i64 },
    /// 日期 → 时间戳
    Dt { datetime: String },
    /// JSON 格式化 (无参数时从 stdin 读取)
    JsonFmt { json: Option<String> },
    /// JSON 压缩 (无参数时从 stdin 读取)
    JsonMin { json: Option<String> },
    /// 计算哈希 (md5/sha1/sha256)
    Hash {
        #[arg(short, long, default_value = "md5")]
        algo: String,
        text: String,
    },
    /// URL 编码
    UrlEncode { text: String },
    /// URL 解码
    UrlDecode { text: String },
    /// 扫描常用端口
    PortScan {
        #[arg(default_value = "127.0.0.1")]
        host: String,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::B64Encode { text } => {
            println!("{}", base64_tool::encode(&text));
        }
        Commands::B64Decode { text } => {
            match base64_tool::decode(&text) {
                Ok(s) => println!("{}", s),
                Err(e) => eprintln!("错误: {}", e),
            }
        }
        Commands::Ts { timestamp } => {
            println!("{}", timestamp_tool::ts_to_readable(timestamp));
        }
        Commands::Dt { datetime } => {
            match timestamp_tool::readable_to_ts(&datetime) {
                Ok(ts) => println!("{}", ts),
                Err(e) => eprintln!("错误: {}", e),
            }
        }
        Commands::JsonFmt { json } => {
            let input = get_input(json);
            match json_tool::format(&input) {
                Ok(s) => println!("{}", s),
                Err(e) => eprintln!("错误: {}", e),
            }
        }
        Commands::JsonMin { json } => {
            let input = get_input(json);
            match json_tool::compress(&input) {
                Ok(s) => println!("{}", s),
                Err(e) => eprintln!("错误: {}", e),
            }
        }
        Commands::Hash { algo, text } => {
            match algo.as_str() {
                "md5" => println!("{}", hash_tool::md5_hash(&text)),
                "sha1" => println!("{}", hash_tool::sha1_hash(&text)),
                "sha256" => println!("{}", hash_tool::sha256_hash(&text)),
                _ => eprintln!("不支持的算法: {}. 支持: md5, sha1, sha256", algo),
            }
        }
        Commands::UrlEncode { text } => {
            println!("{}", url_tool::url_encode(&text));
        }
        Commands::UrlDecode { text } => {
            match url_tool::url_decode(&text) {
                Ok(s) => println!("{}", s),
                Err(e) => eprintln!("错误: {}", e),
            }
        }
        Commands::PortScan { host } => {
            println!("扫描 {} 常用端口...", host);
            let open = port_tool::scan_common(&host);
            if open.is_empty() {
                println!("没有发现开放端口");
            } else {
                for port in &open {
                    println!("端口 {}: 开放", port);
                }
                println!("共 {} 个端口开放", open.len());
            }
        }
    }
}

fn get_input(arg: Option<String>) -> String {
    match arg {
        Some(s) if !s.is_empty() => s,
        _ => {
            use std::io::Read;
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .expect("读取 stdin 失败");
            buf
        }
    }
}
