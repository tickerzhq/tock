#[derive(Deserialize, Clone)]
pub struct Message {
    at: i64,
    who: String,
    text: String,
}

pub type In = Vec<Message>;

#[derive(Serialize)]
pub struct Block<'a> {
    who: &'a str,
    first: i64,
    last: i64,
    text: String,
    reply: Option<&'a str>,
}

pub fn solve(messages: &In) -> Vec<Block<'_>> {
    let mut blocks: Vec<Block> = Vec::new();
    for m in messages {
        let mut text = m.text.as_str();
        let mut reply = None;
        if text.starts_with('@') {
            if let Some(space) = text.find(' ').filter(|&i| i > 1) {
                reply = Some(&text[1..space]);
                text = &text[space + 1..];
            }
        }
        match blocks.last_mut() {
            Some(b) if reply.is_none() && b.who == m.who && m.at - b.last <= 5 => {
                b.last = m.at;
                b.text.push_str(" / ");
                b.text.push_str(text);
            }
            _ => blocks.push(Block { who: &m.who, first: m.at, last: m.at, text: text.to_string(), reply }),
        }
    }
    blocks
}
