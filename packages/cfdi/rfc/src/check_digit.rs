fn score_char(c: char) -> u32 {
    match c {
        '0'..='9' => c as u32 - b'0' as u32,
        'A'..='Z' => c as u32 - b'A' as u32 + 10,
        '&' => 24,
        'Ñ' => 38,
        ' ' => 37,
        _ => 0,
    }
}

fn get_score(s: &str) -> u32 {
    s.chars()
        .rev()
        .enumerate()
        .map(|(i, ch)| score_char(ch) * (i as u32 + 2))
        .sum()
}

/// Calcula el dígito verificador esperado para la base del RFC (12 o 13 caracteres).
pub fn check_digit(input: &str) -> char {
    let rfc = if input.len() == 12 {
        format!(" {}", input)
    } else {
        input.to_string()
    };
    let base = &rfc[..rfc.len() - 1];
    let score = get_score(base);
    let m = (11_000 - score) % 11;
    match m {
        11 => '0',
        10 => 'A',
        _ => std::char::from_digit(m, 10).unwrap_or('0'),
    }
}
