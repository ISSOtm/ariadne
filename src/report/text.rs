use super::*;
use core::fmt;

/// Allows styling of text-like things.
pub trait Styleable: Sized {
    /// Mark the receiver as being of a particular named style.
    fn style<'a>(self, name: &'a str) -> Styled<'a, Self> {
        Styled { inner: self, name }
    }
}

impl<T: fmt::Display> Styleable for T {}

#[derive(Copy, Clone, Debug)]
pub struct Styled<'a, T> {
    inner: T,
    name: &'a str,
}

const TAG_START: char = '\x13';
const TAG_END: char = '\x11';

impl<'a, T: fmt::Display> fmt::Display for Styled<'a, T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // In-line tags start with 0x13 and end up 0x11. Possible values within tags:
        // "@{<name>": start a new tag with <name>
        // "@}": end a tag
        write!(
            f,
            "{TAG_START}@{{{}{TAG_END}{}{TAG_START}@}}{TAG_END}",
            self.name, self.inner
        )
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Text<'a> {
    Text(&'a str),
    Tagged(&'a str, Vec<Self>),
}

impl<'a> Text<'a> {
    pub(crate) fn parse(s: &'a str) -> Vec<Self> {
        let mut open_tags = vec![("", Vec::new())];

        let mut plain_start = 0;
        let mut i = 0;
        loop {
            let Some(c) = s.as_bytes().get(i) else {
                open_tags
                    .last_mut()
                    .unwrap()
                    .1
                    .push(Text::Text(&s[plain_start..i]));
                break open_tags.pop().unwrap().1;
            };
            // Parse a tag
            if *c == TAG_START as u8 {
                open_tags
                    .last_mut()
                    .unwrap()
                    .1
                    .push(Text::Text(&s[plain_start..i]));
                i += 1;
                let tag_start = i;
                loop {
                    match s.as_bytes().get(i) {
                        Some(c) if *c == TAG_END as u8 => {
                            let tag = &s[tag_start..i];
                            if tag.starts_with("@{") {
                                // Style opener
                                open_tags.push((&tag[2..], Vec::new()));
                            } else if tag == "@}" {
                                // Style closer
                                let (tag, children) = open_tags.pop().unwrap();
                                open_tags
                                    .last_mut()
                                    .unwrap()
                                    .1
                                    .push(Text::Tagged(tag, children));
                            } else {
                                // Any other tag contents get ignored during parsing to maximise compatibility
                                open_tags.last_mut().unwrap().1.pop().unwrap(); // Undo the text-pushing we did earlier
                                i += 1;
                                break;
                            }
                            i += 1;
                            plain_start = i;
                            break;
                        }
                        Some(_) => i += 1,
                        None => break,
                    }
                }
            } else {
                i += 1;
            }
        }
    }

    pub(crate) fn display<'b>(ts: &'b [Text<'b>], config: &'b Config) -> impl fmt::Display + 'b {
        struct Display<'a>(&'a [Text<'a>], &'a Config);

        impl<'a> fmt::Display for Display<'a> {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                for t in self.0 {
                    match t {
                        Text::Text(s) => write!(f, "{s}")?,
                        Text::Tagged(name, ts) => {
                            use yansi::Paint;
                            let style = self.1.get_style(name);
                            write!(f, "{}", Display(ts, self.1).paint(style))?;
                        }
                    }
                }
                Ok(())
            }
        }

        Display(ts, config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style() {
        assert_eq!(
             Text::parse("foo\x13@{s\x11bar\x13@\x11foo2\x13@{s2\x11bar2\x13@}\x11boz\x13@{s3\x11bar3\x13@}\x11baz2\x13@}\x11baz"),
             vec![
                Text::Text("foo"),
                Text::Tagged("s", vec![
                    Text::Text("bar\x13@\x11foo2"),
                    Text::Tagged("s2", vec![
                        Text::Text("bar2"),
                    ]),
                    Text::Text("boz"),
                    Text::Tagged("s3", vec![
                        Text::Text("bar3"),
                    ]),
                    Text::Text("baz2"),
                ]),
                Text::Text("baz"),
             ],
        );

        assert_eq!(
            Text::parse(&format!("foo {} baz", "bar".style("s1"))),
            vec![
                Text::Text("foo "),
                Text::Tagged("s1", vec![Text::Text("bar")]),
                Text::Text(" baz"),
            ],
        )
    }
}
