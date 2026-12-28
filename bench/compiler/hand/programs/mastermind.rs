#[derive(Deserialize, Clone)]
pub struct Guess {
    letters: String,
    black: i64,
    white: i64,
}

#[derive(Deserialize, Clone)]
pub struct In {
    colors: String,
    guesses: Vec<Guess>,
}

#[derive(Serialize)]
pub struct Out {
    left: i64,
    first: Option<String>,
}

fn fits(letters: &[u8], secret: &[u8; 3], turn: &Guess) -> bool {
    let guess = turn.letters.as_bytes();
    let mut exact = 0;
    for i in 0..3 {
        if guess[i] == secret[i] {
            exact += 1;
        }
    }
    if exact != turn.black {
        return false;
    }
    let mut shared = 0;
    for &c in letters {
        let (mut g, mut s) = (0, 0);
        for i in 0..3 {
            if guess[i] == c {
                g += 1;
            }
            if secret[i] == c {
                s += 1;
            }
        }
        shared += i64::min(g, s);
    }
    shared - exact == turn.white
}

pub fn solve(x: &In) -> Out {
    let mut letters = x.colors.as_bytes().to_vec();
    letters.sort();
    let mut left = 0;
    let mut first = None;
    for &a in &letters {
        for &b in &letters {
            for &c in &letters {
                let secret = [a, b, c];
                if !x.guesses.iter().all(|g| fits(&letters, &secret, g)) {
                    continue;
                }
                left += 1;
                if first.is_none() {
                    first = Some(String::from_utf8(secret.to_vec()).unwrap());
                }
            }
        }
    }
    Out { left, first }
}
