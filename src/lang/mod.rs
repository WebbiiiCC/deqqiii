const LANG_EN: &str = include_str!("en.lang");
const LANG_DE: &str = include_str!("de.lang");
const LANG_RU: &str = include_str!("ru.lang");

pub fn lang(id: &str, name: &str) -> &'static str {
    let tl = match id {
        "DE" => LANG_DE,
        "EN" => LANG_EN,
        "RU" => LANG_RU,
        _ => panic!("Invalid Language: {}", id)
    };
    let tl = tl.split("\n");
    for tl in tl {
        if let Some((key, value)) = tl.split_once('=') {
            if key == name {
                return value;
            }
        }
    }
    panic!("Invalid Translation Key: {}", name)
}