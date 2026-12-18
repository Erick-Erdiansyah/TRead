pub fn wrap_text(text: &str, width: usize) -> String {
    let mut result = Vec::new();

    for line in text.lines() {
        if line.trim().is_empty() {
            result.push(String::new());
            continue;
        }

        let mut current_line = String::new();

        for word in line.split_whitespace() {
            let current_len = current_line.chars().count();
            let word_len = word.chars().count();

            if current_len == 0 {
                current_line.push_str(word);
            } else if current_len + 1 + word_len <= width {
                current_line.push(' ');
                current_line.push_str(word);
            } else {
                result.push(current_line);
                current_line = word.to_string();
            }
        }

        if !current_line.is_empty() {
            result.push(current_line);
        }
    }

    result.join("\n")
}

pub fn paginate(text: &str, lines_per_page: usize) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();

    lines
        .chunks(lines_per_page)
        .map(|chunk| chunk.join("\n"))
        .collect()
}
