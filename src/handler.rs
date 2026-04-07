use std::{
    error::Error,
    io::{self, Write},
};

use crate::{
    models::{Movie, Role},
    services::*,
};

pub fn handle_login(username: &str) -> Result<(), Box<dyn Error>> {
    println!("{}", username);
    if let Some(user) = get_users()
        .iter()
        .find(|u| u.username.eq_ignore_ascii_case(username))
    {
        println!("Please enter the password:");
        // let mut pw = String::new();
        // if io::stdin().read_line(& mut pw).is_ok() {
        //     println!("Log in successfully");
        // }else {
        //     println!("Failed to read password");
        // }
        match rpassword::read_password() {
            Ok(password) => {
                if user.password == password {
                    //println!("password={}", password);
                    login_success(&user.role)?;
                    println!("Log in successfully");
                } else {
                    println!("Incorrect password");
                }
            }
            Err(_) => {
                println!("Failed to read password");
            }
        }
    } else {
        println!("User not found.");
    }
    Ok(())
}

pub fn handle_logout() {
    logout();
    println!("logged out successfully.")
}

pub fn handle_list() -> Result<(), Box<dyn Error>> {
    match get_logined_in_role()? {
        Some(_) => {
            let movies = read_from_json()?;
            list_movies(&movies);
        }
        None => println!("You need to log in to view the movies."),
    }

    Ok(())
}

pub fn handle_add(
    disc: usize,
    year: &str,
    title: &str,
    remark: &Option<String>,
) -> Result<(), Box<dyn Error>> {
    match get_logined_in_role()? {
        Some(Role::Admin) => {
            let mut movies = read_from_json()?;
            let new_movie = Movie {
                disc,
                year: year.to_string(),
                title: title.to_string(),
                remark: remark.clone(),
            };
            movies.push(new_movie);
            write_to_json(&movies)?;
            println!("movie added.");
        }

        _ => println!("You need to log in as Admin to add a movies."),
    }

    Ok(())
}

pub fn handle_delete(disc: &usize, index: &usize) -> Result<(), Box<dyn Error>> {
    if let Some(Role::Admin) = get_logined_in_role()? {
        let movies = read_from_json()?;
        if let Some(movie) = movies
            .iter()
            .filter(|m| m.disc == *disc)
            .enumerate()
            .find(|(i, _)| i == index)
            .map(|(_, m)| m.clone())
        {
            let left_movies = movies
                .into_iter()
                .filter(|m| *m != movie)
                .collect::<Vec<Movie>>();

            write_to_json(&left_movies)?;
            println!("Movie deleted.");
        } else {
            println!("The movie cannot found.");
        }
    } else {
        println!("You need to log in as Admin to add a movies.");
    }
    Ok(())
}

pub fn handle_edit(disc: &usize, index: &usize) -> Result<(), Box<dyn Error>> {
    if let Some(Role::Admin) = get_logined_in_role()? {
        let mut movies = read_from_json()?;
        if let Some(movie) = movies
            .iter_mut()
            .filter(|m| m.disc == *disc)
            .enumerate()
            .find(|(i, _)| i == index)
            .map(|(_, m)| m)
        {
            print!("Enter the new disc no.: ");
            io::stdout().flush()?; // 强制将缓冲区内容全部显示出来
            let mut disc = String::new();
            io::stdin().read_line(&mut disc)?;
            let disc = disc.trim();
            if let Ok(disc) = disc.parse::<usize>() {
                movie.disc = disc;
            } else {
                println!("Invalid disc number.");
                return Ok(());
            }

            print!("Enter the new year: ");
            io::stdout().flush()?;
            let mut year = String::new();
            io::stdin().read_line(&mut year)?;
            let year = year.trim();
            if let Ok(year) = year.parse::<usize>() {
                movie.year = year.to_string();
            } else {
                println!("Invalid year number.");
                return Ok(());
            }

            print!("Enter the new title: ");
            io::stdout().flush()?;
            let mut title = String::new();
            io::stdin().read_line(&mut title)?;
            let title = title.trim();
            if !title.is_empty() {
                movie.title = title.to_string();
            } else {
                println!("Title cannot be empty.");
                return Ok(());
            }

            print!("Enter the remark (optional): ");
            io::stdout().flush()?;
            let mut remark = String::new();
            io::stdin().read_line(&mut remark)?;
            let remark = remark.trim();
            if !remark.is_empty() {
                movie.remark = Some(remark.to_string());
            } else {
                movie.remark = None;
            }
            write_to_json(&movies)?;
            println!("Movie modified.");
        } else {
            println!("The movie cannot found.");
        }
    } else {
        println!("You need to log in as Admin to add a movies.");
    }
    Ok(())
}

pub fn handle_import(path: &str, append: bool) -> Result<(), Box<dyn Error>> {
    if let Some(Role::Admin) = get_logined_in_role()? {
        let mut movies = if append {
            read_from_json()?
        } else {
            Vec::new()
        };
        let new_movies = read_to_json_from_text_file(path)?;
        movies.extend(new_movies);
        write_to_json(&movies)?;
        println!("Movies imported.");
    } else {
        println!("You need to log in as Admin to import movies.");
    }
    Ok(())
}
