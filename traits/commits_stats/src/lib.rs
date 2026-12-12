use std::collections::HashMap;
use chrono::{DateTime, Datelike};

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut res = HashMap::new();

    for commit in data.members() {
        if let Some(name) = commit["author"]["login"].as_str() {
            *res.entry(name.to_string()).or_insert(0) += 1;
        }
    }

    res
}

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut res = HashMap::new();

    for commit in data.members() {
        if let Some(date) = commit["commit"]["author"]["date"].as_str() {
            let date = DateTime::parse_from_rfc3339(date).unwrap();

            let week = date.iso_week();
            let key = format!("{}-W{}", week.year(), week.week());

            *res.entry(key).or_insert(0) += 1;
        }
    }

    res
}