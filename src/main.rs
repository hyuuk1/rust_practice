use std::{collections::HashMap, io};

use regex::Regex;

use crate::funcs::{use_num, use_str, use_string};

mod funcs;

fn main() {
/*     let x = 5;
    let mut y = 10;

//    immutable_x += 1; // letはイミュータブルなのでコンパイルエラー
    y += 5; // mutを使うとミュータブルにできる

    if x > y {
        println!("yちゃんって意外と小さい..");
    } else {
        println!("いざとなったらボクを守ってね！yちゃん");
    }

    for n in 1..=3 {
        fun_name(&mut y, n);
    }
*/
    println!("Hello, world!");

    let s1 = String::from("hello");
    use_string(s1);
    //println!("{}",s1);// ここでs1はムーブされているのでコンパイルエラー

    let z = 1;
    use_num(z);
    println!("{}",z);//i32は軽いのでコピーされる

    let s2 = "hello";//文字列リテラルはstr型、&str型とも呼ばれる
    use_str(s2);
    println!("{}",s2);

    let email_pattern = Regex::new(r"^.+@.+\..+$").unwrap();

    println!("メールアドレスを入力してください:");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let text = input.trim();

    if email_pattern.is_match(text) {
        println!("有効なメールアドレスです: {}", text);
    } else {
        println!("無効なメールアドレスです: {}", text);
    }

    let mut input2 = String::new();
    let mut id = 0;
    io::stdin()
        .read_line(&mut input2)
        .expect("Failed to read line");
    id = input2.trim().parse().expect("Please type a number!");
    let map = greet_map(&id, &text.to_string());
    println!("{:?}", map);
    let str = "hai";
}

fn greet_map(id: &i32, name: &String) -> HashMap<i32, String>  {
    let mut map = HashMap::new();
    //所有責任がmessageに発生
    let message = format!("Hello, {}!", *name);
    //所有責任がmapに移動
    map.insert(*id, message);
    //所有責任が呼び出し元に移動
    map
}

fn fun_name(y: &mut i32, n: i32) {
    *y += n;
    println!("nのあたいは{}でyの値は{}", n, y);
}
