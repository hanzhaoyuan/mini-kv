use std::collections::HashMap;
use std::io::{self, Write};

// 1. 用 struct 封装存储引擎
struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    // &mut self：需要修改内部数据，所以必须是可变借用
    // key 和 val 用 String：Store 需要接管它们的所有权并存进 HashMap
    fn set(&mut self, key: String, val: String) {
        self.map.insert(key, val);
    }

    // &self：只读不改，使用不可变借用
    // key 用 &str：查询只需要“借来看一眼”，不需要接管所有权
    fn get(&self, key: &str) -> Option<&String> {
        self.map.get(key)
    }

    fn del(&mut self, key: &str) -> Option<String> {
        self.map.remove(key)
    }
}

// 2. 用 enum 定义合法命令
enum Command {
    Set(String, String),
    Get(String),
    Del(String),
    Exit,
}

// 3. 解析用户输入，返回 Result 处理非法命令
fn parse_command(input: &str) -> Result<Command, String> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    match parts.as_slice() {
        ["SET", k, v] => Ok(Command::Set(k.to_string(), v.to_string())),
        ["GET", k] => Ok(Command::Get(k.to_string())),
        ["DEL", k] => Ok(Command::Del(k.to_string())),
        ["EXIT"] | ["QUIT"] => Ok(Command::Exit),
        _ => Err("无效命令。用法: SET <k> <v> | GET <k> | DEL <k> | EXIT".to_string()),
    }
}

fn main() {
    let mut store = KvStore::new();
    println!("Mini-KV v0.1 已启动（输入 EXIT 退出）");

    loop {
        print!("> ");
        io::stdout().flush().expect("刷新输出缓冲区失败");

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("读取输入失败");
            continue;
        }

        if input.trim().is_empty() {
            continue;
        }

        // 用 match 处理 Result 和 Command（编译器会强制检查是否漏掉分支）
        match parse_command(&input) {
            Ok(Command::Set(k, v)) => {
                store.set(k, v);
                println!("OK");
            }
            Ok(Command::Get(k)) => match store.get(&k) {
                Some(v) => println!("{v}"),
                None => println!("(nil)"),
            },
            Ok(Command::Del(k)) => match store.del(&k) {
                Some(_) => println!("OK"),
                None => println!("(nil)"),
            },
            Ok(Command::Exit) => break,
            Err(e) => println!("Error: {e}"),
        }
    }
}

// 4. 单元测试（v0.1 的安全网）
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_get_del() {
        let mut store = KvStore::new();
        store.set("lang".to_string(), "rust".to_string());
        assert_eq!(store.get("lang"), Some(&"rust".to_string()));

        assert_eq!(store.del("lang"), Some("rust".to_string()));
        assert_eq!(store.get("lang"), None);
    }
}