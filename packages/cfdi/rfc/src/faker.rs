use crate::check_digit;
use crate::constants::FORBIDDEN_WORD;
use rand::Rng;

const VOWELS: &[u8] = b"AEIOU";
const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const HOMOCLAVE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

fn pick<R: Rng + ?Sized>(rng: &mut R, chars: &[u8]) -> char {
    chars[rng.gen_range(0..chars.len())] as char
}

fn has_forbidden_prefix_four(prefix4: &str) -> bool {
    FORBIDDEN_WORD.iter().any(|&w| w == prefix4)
}

fn random_date_str<R: Rng + ?Sized>(rng: &mut R) -> String {
    let year = rng.gen_range(30..=99u32);
    let month = rng.gen_range(1..=12u32);
    let dim = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            let y = 1900 + year;
            if (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0) {
                29
            } else {
                28
            }
        }
    };
    let day = rng.gen_range(1..=dim);
    format!("{year:02}{month:02}{day:02}")
}

fn random_homoclave2<R: Rng + ?Sized>(rng: &mut R) -> String {
    format!("{}{}", pick(rng, HOMOCLAVE), pick(rng, HOMOCLAVE))
}

fn persona_fisica_prefix<R: Rng + ?Sized>(rng: &mut R) -> String {
    loop {
        let prefix = format!(
            "{}{}{}{}",
            pick(rng, LETTERS),
            pick(rng, VOWELS),
            pick(rng, LETTERS),
            pick(rng, LETTERS)
        );
        if !has_forbidden_prefix_four(&prefix) {
            return prefix;
        }
    }
}

fn persona_moral_prefix<R: Rng + ?Sized>(rng: &mut R) -> String {
    loop {
        let prefix = format!("{}{}{}", pick(rng, LETTERS), pick(rng, LETTERS), pick(rng, LETTERS));
        let probe = format!("{prefix}A");
        if !has_forbidden_prefix_four(&probe.chars().take(4).collect::<String>()) {
            return prefix;
        }
    }
}

pub struct RfcFaker;

impl RfcFaker {
    pub fn persona_std() -> String {
        Self::persona(&mut rand::thread_rng())
    }

    pub fn moral_std() -> String {
        Self::moral(&mut rand::thread_rng())
    }

    /// RFC aleatorio persona física (13 caracteres).
    pub fn persona<R: Rng + ?Sized>(rng: &mut R) -> String {
        loop {
            let prefix = persona_fisica_prefix(rng);
            let date = random_date_str(rng);
            let homo2 = random_homoclave2(rng);
            let base = format!("{prefix}{date}{homo2}");
            let digit = check_digit(&(base.clone() + "0"));
            let rfc = format!("{base}{digit}");
            if rfc.len() == 13 {
                return rfc;
            }
        }
    }

    /// RFC aleatorio persona moral (12 caracteres).
    pub fn moral<R: Rng + ?Sized>(rng: &mut R) -> String {
        loop {
            let prefix = persona_moral_prefix(rng);
            let date = random_date_str(rng);
            let homo2 = random_homoclave2(rng);
            let base = format!("{prefix}{date}{homo2}");
            let digit = check_digit(&(base.clone() + "0"));
            let rfc = format!("{base}{digit}");
            if rfc.len() == 12 {
                return rfc;
            }
        }
    }
}
