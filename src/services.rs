use std::{
    error::Error,
    fs::{self},
    io::{self},
};

use regex::Regex;
use unicode_width::UnicodeWidthStr;

use crate::models::{Movie, Role, User};

pub fn get_users() -> Vec<User> {
    vec![
        User {
            username: "Admin".to_string(),
            password: "admin".to_string(),
            role: Role::Admin,
        },
        User {
            username: "Dave".to_string(),
            password: "Mustaine".to_string(),
            role: Role::User,
        },
        User {
            username: "Nick".to_string(),
            password: "111".to_string(),
            role: Role::User,
        },
    ]
}

pub fn login_success(role: &Role) -> Result<(), Box<dyn Error>> {
    fs::write(".session", role.to_string())?;
    Ok(())
}

pub fn get_logined_in_role() -> Result<Option<Role>, Box<dyn Error>> {
    match fs::read_to_string(".session") {
        Ok(role) => match role.as_str() {
            "Administrator" => Ok(Some(Role::Admin)),
            "User" => Ok(Some(Role::User)),
            _ => Ok(None),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Box::new(e)),
    }
}

pub fn logout() {
    fs::remove_file(".session").unwrap_or_else(|_| {
        println!("No user is logged.");
    })
}

///从json文件读取电影列表
pub fn read_from_json() -> Result<Vec<Movie>, Box<dyn Error>> {
    let file = fs::File::open("movies.json")?;
    let reader = io::BufReader::new(file);
    let movies: Vec<Movie> = serde_json::from_reader(reader)?;
    Ok(movies)
}

///显示电影列表
pub fn list_movies(movies: &[Movie]) {
    println!("{:<5}{:<7}{:<80}{:<15}", "Disc", "Year", "Title", "Remark");
    println!("{:-<110}", "");
    movies.iter().for_each(|m| {
        let remark = m.remark.as_deref().unwrap_or("");
        //println!("{:<5}{:<7}{:<80}{:<15}", m.disc, m.year, m.title, ramark);
        let title = pad_display_width(&m.title, 80);
        let remark = pad_display_width(&remark, 15);
        println!("{:<5}{:<7}{}{}", m.disc, m.year, title, remark);
    });
}

///设置字符串目标宽度
fn pad_display_width(s: &str, target_width: usize) -> String {
    //实际占有宽度，中文2，英文1
    let width = UnicodeWidthStr::width(s);
    //目标宽度-实际宽度，大于0
    format!("{}{}", s, " ".repeat(target_width.saturating_sub(width)))
}

///将电影列表写入json文件,覆盖原有内容
pub fn write_to_json(movies: &[Movie]) -> Result<(), Box<dyn Error>> {
    let file = fs::File::create("./movies.json")?;
    let w = io::BufWriter::new(file);
    serde_json::to_writer(w, movies)?;
    Ok(())
}

///从文本文件读取电影信息，转换为Movie结构体的列表
pub fn read_to_json_from_text_file(path: &str) -> Result<Vec<Movie>, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    //println!("{}",text);
    let mut disc_no = 0usize;

    //r""不转义，r#"She said: "Hello""# 井号可以定界r##" 里面不会转义  "##
    //以数字开头，以.结尾 文件里的光盘号 ()取出来
    let disc_regex = Regex::new(r"^(\d+)\.$")?;

    // 任意字符 .*? 可选?
    let movie_regex = Regex::new(r"^(\d{4})(.*?)(（儿童）)?$")?;

    let mut movies = vec![];

    //filter选非空的
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(no) = disc_number(line, &disc_regex) {
            disc_no = no;
        } else {
            if let Some(movie) = pase_movie(disc_no, line, &movie_regex) {
                movies.push(movie);
            }
        }
    }

    Ok(movies)
}

///将获取的行转换为Movie
fn pase_movie(disc_no: usize, line: &str, re: &Regex) -> Option<Movie> {
    re.captures(line).map(|caps| {
        //println!("{caps:#?}");
        Movie {
            disc: disc_no,
            year: caps.get(1).unwrap().as_str().trim().to_string(),
            title: caps.get(2).unwrap().as_str().trim().to_string(),
            remark: caps.get(3).map(|m| m.as_str().trim().to_string()),
        }
    })
}

///获取光盘号，传入一行，如果是光盘号的行，就返回数字
fn disc_number(line: &str, re: &Regex) -> Option<usize> {
    re.captures(line)
        .map(|caps| caps.get(1).unwrap().as_str().parse::<usize>().unwrap())
}
