pub fn kind(value: &str, enabled: bool) -> String {
    let code = match value {
        "directory" if enabled => "94",
        "file" if enabled => "92",
        _ => return value.to_string(),
    };
    format!("\x1b[{code}m{value}\x1b[0m")
}

pub fn complete(value: bool, enabled: bool) -> String {
    let text = value.to_string();
    if enabled {
        let code = if value { "92" } else { "91" };
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text
    }
}

pub fn description(value: &str, enabled: bool) -> String {
    if enabled {
        format!("\x1b[90m{value}\x1b[0m")
    } else {
        value.to_string()
    }
}
