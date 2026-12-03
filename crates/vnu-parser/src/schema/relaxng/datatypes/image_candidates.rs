//! `ImageCandidateStrings` and `ImageCandidateStringsWidthRequired`: the `srcset`
//! and `imagesrcset` values, which the Assertions checker validates (the schema
//! types them as plain strings).

use super::Html5Datatype;
use super::is_whitespace;
use super::numbers::FloatingPointExponentPositive;
use super::url::ImageCandidateUrl;

const CLIP_LIMIT: usize = 15;
const ELIDE_LIMIT: usize = 50;
const NO_WIDTH: i32 = -1;
const NO_DENSITY: f32 = -1.0;
const ONE: f32 = 1.0;
const WHEN_SIZES_IS_PRESENT: &str = " (When the “sizes” attribute is present";
const ALL_MUST_SPECIFY_WIDTH: &str = ", all image candidate strings must specify a width.)";

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    SplittingLoop,
    Url,
    CollectingDescriptorTokens,
    InParens,
    AfterToken,
}

/// `checkValid` of `ImageCandidateStrings` (or `ImageCandidateStringsWidthRequired`
/// when `width_required`). `Ok` tells whether a width descriptor was seen (the
/// `imageCandidateString.hasWidth` property); `Err` is the message Assertions puts
/// after "Bad value … on element …: ".
pub fn check_image_candidate_strings(literal: &str, width_required: bool) -> Result<bool, String> {
    let (has_width, result) = check_image_candidate_strings_width(literal, width_required);
    result.map(|()| has_width)
}

/// [`check_image_candidate_strings`], with the `hasWidth` property as the
/// check leaves it even when it fails: it is set as soon as a width descriptor
/// token is seen, before that token is validated.
pub fn check_image_candidate_strings_width(
    literal: &str,
    width_required: bool,
) -> (bool, Result<(), String>) {
    let mut checker = Checker {
        width_required,
        has_width: false,
        urls: Vec::new(),
        widths: Vec::new(),
        denses: Vec::new(),
    };
    let result = checker.check(literal);
    (checker.has_width, result)
}

struct Checker {
    width_required: bool,
    has_width: bool,
    urls: Vec<String>,
    widths: Vec<i32>,
    denses: Vec<f32>,
}

impl Checker {
    fn check(&mut self, literal: &str) -> Result<(), String> {
        if literal.is_empty() {
            return Err("Must contain one or more image candidate strings.".into());
        }
        let chars: Vec<char> = literal.chars().collect();
        let mut url = String::new();
        let mut tok = String::new();
        let mut extract = String::new();
        let mut waiting_for_candidate = true;
        let mut ix = 0;
        let mut state = State::SplittingLoop;
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            extract.push(c);
            let eof = i == chars.len() - 1;
            let mut reprocess = false;
            // Java's switch, with its fall-throughs.
            let mut case = state;
            loop {
                match case {
                    State::SplittingLoop => {
                        if is_whitespace(c) {
                            break;
                        } else if c == ',' {
                            if self.urls.is_empty() {
                                return Err("Starts with empty image-candidate string.".into());
                            }
                            if waiting_for_candidate {
                                return Err(err_empty(&extract));
                            }
                            comma_handler(&extract)?;
                            waiting_for_candidate = true;
                            url.clear();
                            break;
                        }
                        case = State::Url;
                    }
                    State::Url => {
                        waiting_for_candidate = false;
                        if eof || is_whitespace(c) {
                            if !is_whitespace(c) {
                                url.push(c);
                            }
                            state = State::CollectingDescriptorTokens;
                            if ends_with_comma(&url)? {
                                url.pop();
                                waiting_for_candidate = true;
                                state = State::SplittingLoop;
                            }
                            ImageCandidateUrl
                                .check(&url)
                                .map_err(|e| e.message.unwrap_or_default())?;
                            self.urls.push(std::mem::take(&mut url));
                            tok.clear();
                            if eof || waiting_for_candidate {
                                self.adjust_widths(ix)?;
                                self.adjust_denses(ix)?;
                                ix += 1;
                            }
                        } else {
                            url.push(c);
                            state = State::Url;
                        }
                        break;
                    }
                    State::CollectingDescriptorTokens => {
                        if is_whitespace(c) {
                            self.check_token(&tok, &extract, ix)?;
                            tok.clear();
                            state = State::AfterToken;
                        } else if c == ',' {
                            self.check_token(&tok, &extract, ix)?;
                            ix += 1;
                            waiting_for_candidate = true;
                            state = State::SplittingLoop;
                        } else if c == '(' {
                            tok.push(c);
                            state = State::InParens;
                        } else if eof {
                            tok.push(c);
                            self.check_token(&tok, &extract, ix)?;
                        } else {
                            tok.push(c);
                        }
                        break;
                    }
                    State::InParens => {
                        if c == ')' {
                            tok.push(c);
                            if eof {
                                self.check_token(&tok, &extract, ix)?;
                                break;
                            }
                            state = State::CollectingDescriptorTokens;
                            case = State::AfterToken;
                        } else if eof {
                            return Err(format!(
                                "Expected right parenthesis character but found {} at {}.",
                                code(&tok),
                                clip(&extract)
                            ));
                        } else {
                            tok.push(c);
                            break;
                        }
                    }
                    State::AfterToken => {
                        if is_whitespace(c) {
                            if eof {
                                self.check_token(&tok, &extract, ix)?;
                            }
                        } else {
                            reprocess = true;
                            extract.pop();
                            state = State::CollectingDescriptorTokens;
                        }
                        break;
                    }
                }
            }
            if !reprocess {
                i += 1;
            }
        }
        self.check_widths()?;
        if waiting_for_candidate {
            return Err("Ends with empty image-candidate string.".into());
        }
        Ok(())
    }

    fn url(&self, i: usize) -> &str {
        self.urls.get(i).map_or("", String::as_str)
    }

    fn check_token(&mut self, tok: &str, extract: &str, ix: usize) -> Result<(), String> {
        let (Some(first), Some(last)) = (tok.chars().next(), tok.chars().last()) else {
            return Ok(());
        };
        if self.widths.len() > ix || self.denses.len() > ix {
            return Err(format!(
                "Expected single descriptor but found extraneous descriptor {} at {}.",
                code(tok),
                clip(extract)
            ));
        }
        if last != 'w' && self.width_required {
            return Err(format!(
                "Expected width descriptor but found {} at {}.{WHEN_SIZES_IS_PRESENT}{ALL_MUST_SPECIFY_WIDTH}",
                code(tok),
                clip(extract)
            ));
        }
        if last != 'w' && last != 'x' {
            return Err(format!(
                "Expected number followed by “w” or “x” but found {} at {}.",
                code(tok),
                clip(extract)
            ));
        }
        let num = &tok[..tok.len() - last.len_utf8()];
        if first == '-' {
            return Err(err_not_greater_than_zero(num, extract));
        }
        if first == '+' {
            return Err(format!(
                "Expected number without leading plus sign but found {} at {}.",
                code(num),
                clip(extract)
            ));
        }
        if last == 'w' {
            self.has_width = true;
            let Ok(width) = num.parse::<i32>() else {
                return Err(format!(
                    "Expected integer but found {} at {}.",
                    code(num),
                    clip(extract)
                ));
            };
            if width <= 0 {
                return Err(err_not_greater_than_zero(num, extract));
            }
            if let Some(same) = self.widths.iter().position(|&w| w == width) {
                return Err(format!(
                    "Width for image {} is identical to width for image {}.",
                    elide(self.url(ix)),
                    elide(self.url(same))
                ));
            }
            self.widths.push(width);
            self.denses.push(NO_DENSITY);
        } else {
            if let Err(e) = FloatingPointExponentPositive.check(num) {
                let mut message = e.message.unwrap_or_default();
                message.pop();
                return Err(format!("{message} at {}.", clip(extract)));
            }
            let Ok(density) = num.parse::<f32>() else {
                return Err(format!(
                    "Expected floating-point number but found {} at {}.",
                    code(num),
                    clip(extract)
                ));
            };
            if let Some(same) = self.denses.iter().position(|&d| d == density) {
                return Err(err_same_density(self.url(ix), self.url(same)));
            }
            self.denses.push(density);
            self.widths.push(NO_WIDTH);
        }
        Ok(())
    }

    fn check_widths(&self) -> Result<(), String> {
        let Some(no_width) = self.widths.iter().position(|&w| w == NO_WIDTH) else {
            return Ok(());
        };
        if self.widths.iter().all(|&w| w == NO_WIDTH) {
            return Ok(());
        }
        let max = self.widths.iter().max().copied().unwrap_or(NO_WIDTH);
        let max_at = self.widths.iter().position(|&w| w == max).unwrap_or(0);
        Err(err_no_width(self.url(no_width), Some(self.url(max_at))))
    }

    fn adjust_widths(&mut self, ix: usize) -> Result<(), String> {
        if self.widths.len() == ix || self.widths.get(ix) == Some(&NO_WIDTH) {
            if self.width_required {
                return Err(err_no_width(self.url(ix), None));
            } else if self.widths.len() == ix {
                self.widths.push(NO_WIDTH);
            }
        }
        Ok(())
    }

    fn adjust_denses(&mut self, ix: usize) -> Result<(), String> {
        if self.denses.len() == ix {
            if let Some(same) = self.denses.iter().position(|&d| d == ONE) {
                return Err(err_same_density(self.url(ix), self.url(same)));
            }
            self.denses.push(ONE);
        }
        Ok(())
    }
}

/// `commaHandler`: fails on a run of commas at the end of `cs`.
fn comma_handler(cs: &str) -> Result<(), String> {
    // Only the last two characters matter; the extract grows with the attribute.
    let mut last = cs.chars().rev();
    if last.next() != Some(',') {
        return Ok(());
    }
    if last.next() == Some(',') && cs.chars().nth(2).is_some() {
        return Err(err_empty(cs));
    }
    Ok(())
}

fn ends_with_comma(cs: &str) -> Result<bool, String> {
    comma_handler(cs)?;
    Ok(cs.ends_with(','))
}

fn err_empty(extract: &str) -> String {
    format!("Empty image-candidate string at {}.", clip(extract))
}

fn err_not_greater_than_zero(num: &str, extract: &str) -> String {
    format!(
        "Expected number greater than zero but found {} at {}.",
        code(num),
        clip(extract)
    )
}

fn err_same_density(url1: &str, url2: &str) -> String {
    format!(
        "Density for image {} is identical to density for image {}.",
        elide(url1),
        elide(url2)
    )
}

fn err_no_width(url1: &str, url2: Option<&str>) -> String {
    let mut msg = format!("No width specified for image {}.", elide(url1));
    match url2 {
        None => msg.push_str(WHEN_SIZES_IS_PRESENT),
        Some(url2) => msg.push_str(&format!(
            " (Because one or more image candidate strings specify a width (e.g., the string for image {})",
            elide(url2)
        )),
    }
    msg.push_str(ALL_MUST_SPECIFY_WIDTH);
    msg
}

fn clip(cs: &str) -> String {
    let len = cs.chars().count();
    if len > CLIP_LIMIT {
        let tail: String = cs.chars().skip(len - CLIP_LIMIT).collect();
        return code(&format!("…{tail}"));
    }
    code(cs)
}

/// The first and last 25 characters around "…" when `cs` is 50 or longer.
pub(super) fn elide(cs: &str) -> String {
    let len = cs.chars().count();
    if len < ELIDE_LIMIT {
        return code(cs);
    }
    let head: String = cs.chars().take(ELIDE_LIMIT / 2).collect();
    let tail: String = cs.chars().skip(len - ELIDE_LIMIT / 2).collect();
    code(&format!("{head}…{tail}"))
}

fn code(cs: &str) -> String {
    format!("“{cs}”")
}

#[cfg(test)]
mod tests {
    use super::check_image_candidate_strings as check;

    #[test]
    fn java_messages() {
        assert_eq!(
            check("a.png?resize=50,50 100w, b.png?x=1,2 200w", true),
            Ok(true)
        );
        assert_eq!(
            check("a.png 1x, b.png", true).unwrap_err(),
            "Expected width descriptor but found “1x” at “a.png 1x,”. (When the “sizes” attribute is present, all image candidate strings must specify a width.)"
        );
        assert_eq!(
            check("a.png 1e5x, b.png 0x", false).unwrap_err(),
            "Bad positive floating point number: Zero is not a valid positive floating point number at “… 1e5x, b.png 0x”."
        );
        assert_eq!(
            check("a.png 1x,, b.png 2x", false).unwrap_err(),
            "Empty image-candidate string at “a.png 1x,,”."
        );
        assert_eq!(
            check("a.png 100w, b.png", false).unwrap_err(),
            "No width specified for image “b.png”. (Because one or more image candidate strings specify a width (e.g., the string for image “a.png”), all image candidate strings must specify a width.)"
        );
    }
}
