// Рівень 2: анотація часу життя
pub fn pick_longer_coordinate<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

// Рівень 1/3: декодування без зайвих клонувань
pub fn decode_fragment(log: String) -> String {
    let decoded = process(&log);
    format!("{} / оригінал: {}", decoded, log)
}

fn process(s: &str) -> String {
    s.to_uppercase()
}

// Рівень 3: рефакторинг — без зайвих .clone()
pub fn decode_all(fragments: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    for f in fragments {
        result.push(f.to_uppercase());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_fragment_smoke() {
        let out = decode_fragment(String::from("b7-coords"));
        assert!(out.contains("B7-COORDS"));
        assert!(out.contains("b7-coords"));
    }

    #[test]
    fn picks_the_longer_one() {
        assert_eq!(pick_longer_coordinate("50.45N", "30.5234E"), "30.5234E");
    }

    #[test]
    fn decode_all_keeps_order_and_case() {
        let out = decode_all(vec![String::from("a1"), String::from("b2")]);
        assert_eq!(out, vec![String::from("A1"), String::from("B2")]);
    }
}
