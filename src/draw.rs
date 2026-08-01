use super::*;
use yansi::Paint;

#[allow(dead_code)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
/// A Type that holds all characters used for drawing lines and boxes
pub struct Characters {
    /// Used to draw horizontal line segments
    /// Unicode: ─ Ascii: -
    pub hbar: char,
    /// Used to draw vertical line segments
    /// Unicode: │ Ascii: |
    pub vbar: char,
    /// Used to draw crossing line segments
    /// Unicode: ┼ Ascii: +
    pub xbar: char,
    /// Used to draw vertical line segments with a gap
    /// Unicode: ┆ Ascii: :
    pub vbar_gap: char,

    /// Used to point to a label from below
    /// Unicode: ▲ Ascii: ^
    pub uarrow: char,
    /// Used to point to a label from the right
    /// Unicode: ▶ Ascii: >
    pub rarrow: char,

    /// Used to draw the top-left corner of a line segment.
    /// Unicode: ╭ Ascii: ,
    pub ltop: char,
    /// Used to draw the bottom-left corner of a line segment.
    /// Unicode: ╰ Ascii: `
    pub lbot: char,
    /// Used to draw the bottom-right corner of a line segment.
    /// Unicode: ╯ Ascii: '
    pub rbot: char,
    /// Used to draw a bottom T-junction in a line segment.
    /// Unicode: ┴ Ascii: -
    pub mbot: char,

    /// Used to draw the left edge of a location label.
    /// Unicode: ┤ Ascii: [
    pub lbox: char,
    /// Used to draw the right edge of a location label.
    /// Unicode: │ Ascii: ]
    pub rbox: char,

    /// Used to draw a left T-junction in a line segment.
    /// Unicode: ├ Ascii: |
    pub lcross: char,
    /// Used to draw a right T-junction in a line segment.
    /// Unicode: ┤ Ascii: |
    pub rcross: char,

    /// Used to draw the left end of a label underline.
    /// Unicode: ┌ Ascii: -
    pub lunderbar: char,
    /// Used to draw the right end of a label underline.
    /// Unicode: ┐ Ascii: -
    pub runderbar: char,
    /// Used to draw the middle of a label underline.
    /// Unicode: ┬ Ascii: -
    pub munderbar: char,
    /// Used to draw a horizontal label underline.
    /// Unicode: ─ Ascii: -
    pub underline: char,
    /// Used to point to a single-character label from below.
    /// Unicode: ▲ Ascii: ^
    pub underbar_single: char,
}

impl Characters {
    /// Unicode version of Characters
    pub const fn unicode() -> Self {
        Self {
            hbar: '─',
            vbar: '│',
            xbar: '┼',
            vbar_gap: '┆',
            uarrow: '▲',
            // TODO: Revert when more commonly supported
            // uarrow: '🭯',
            rarrow: '▶',
            ltop: '╭',
            lbot: '╰',
            mbot: '┴',
            rbot: '╯',
            lbox: '┤',
            rbox: '│',
            lcross: '├',
            rcross: '┤',
            lunderbar: '┌',
            runderbar: '┐',
            munderbar: '┬',
            underline: '─',
            underbar_single: '▲',
            // TODO: Revert when more commonly supported
            // underbar_single: '🭯',
        }
    }

    /// Ascii version of Characters
    pub const fn ascii() -> Self {
        Self {
            hbar: '-',
            vbar: '|',
            xbar: '+',
            vbar_gap: ':',
            uarrow: '^',
            rarrow: '>',
            ltop: ',',
            lbot: '`',
            mbot: '-',
            rbot: '\'',
            lbox: '[',
            rbox: ']',
            lcross: '|',
            rcross: '|',
            lunderbar: '-',
            runderbar: '-',
            munderbar: '-',
            underline: '-',
            underbar_single: '^',
        }
    }

    pub(crate) fn arrow_bend(&self, is_top: bool) -> char {
        if is_top {
            self.ltop
        } else {
            self.lbot
        }
    }

    pub(crate) fn vbar(&self, is_gap: bool) -> char {
        if is_gap {
            self.vbar_gap
        } else {
            self.vbar
        }
    }
}
impl Default for Characters {
    fn default() -> Self {
        Self::unicode()
    }
}

/// Output stream to check for whether color is enabled.
#[derive(Clone, Copy, Debug)]
pub enum StreamType {
    /// Standard Output
    Stdout,
    /// Standard Error
    Stderr,
}

#[cfg(feature = "concolor")]
impl From<StreamType> for concolor::Stream {
    fn from(s: StreamType) -> Self {
        match s {
            StreamType::Stdout => concolor::Stream::Stdout,
            StreamType::Stderr => concolor::Stream::Stderr,
        }
    }
}

/// A trait used to add formatting attributes to displayable items intended to be written to a
/// particular stream (`stdout` or `stderr`).
///
/// Attributes specified through this trait are not composable (i.e: the behaviour of two nested attributes each with a
/// conflicting attribute is left unspecified).
pub trait StreamAwareFmt: Sized {
    #[cfg(feature = "concolor")]
    /// Returns true if color is enabled for the given stream.
    fn color_enabled_for(s: StreamType) -> bool {
        concolor::get(s.into()).color()
    }

    #[cfg(not(feature = "concolor"))]
    #[doc(hidden)]
    fn color_enabled_for(_: StreamType) -> bool {
        true
    }

    /// Give this value the specified foreground colour, when color is enabled for the specified stream.
    fn fg<C: Into<Option<Color>>>(self, color: C, stream: StreamType) -> Foreground<Self> {
        if Self::color_enabled_for(stream) {
            Foreground(self, color.into())
        } else {
            Foreground(self, None)
        }
    }

    /// Give this value the specified background colour, when color is enabled for the specified stream.
    fn bg<C: Into<Option<Color>>>(self, color: C, stream: StreamType) -> Background<Self> {
        if Self::color_enabled_for(stream) {
            Background(self, color.into())
        } else {
            Background(self, None)
        }
    }

    /// Give this value the specified background colour, when color is enabled for the specified stream.
    fn style<S: Into<Option<Style>>>(self, style: S, stream: StreamType) -> Styled<Self> {
        if Self::color_enabled_for(stream) {
            Styled(self, style.into())
        } else {
            Styled(self, None)
        }
    }
}

impl<T: fmt::Display> StreamAwareFmt for T {}

/// A trait used to add formatting attributes to displayable items.
///
/// If using the `concolor` feature, this trait assumes that the items are going to be printed to
/// `stderr`. If you are printing to `stdout`, `use` the [`StdoutFmt`] trait instead.
///
/// Attributes specified through this trait are not composable (i.e: the behaviour of two nested attributes each with a
/// conflicting attribute is left unspecified).
pub trait Fmt: Sized {
    /// Give this value the specified foreground colour.
    fn fg<C: Into<Option<Color>>>(self, color: C) -> Foreground<Self>
    where
        Self: fmt::Display,
    {
        if cfg!(feature = "concolor") {
            StreamAwareFmt::fg(self, color, StreamType::Stderr)
        } else {
            Foreground(self, color.into())
        }
    }

    /// Give this value the specified background colour.
    fn bg<C: Into<Option<Color>>>(self, color: C) -> Background<Self>
    where
        Self: fmt::Display,
    {
        if cfg!(feature = "concolor") {
            StreamAwareFmt::bg(self, color, StreamType::Stdout)
        } else {
            Background(self, color.into())
        }
    }
}

impl<T: fmt::Display> Fmt for T {}

/// A trait used to add formatting attributes to displayable items intended to be written to `stdout`.
///
/// Attributes specified through this trait are not composable (i.e: the behaviour of two nested attributes each with a
/// conflicting attribute is left unspecified).
#[cfg(any(feature = "concolor", doc))]
pub trait StdoutFmt: StreamAwareFmt {
    /// Give this value the specified foreground colour, when color is enabled for `stdout`.
    fn fg<C: Into<Option<Color>>>(self, color: C) -> Foreground<Self> {
        StreamAwareFmt::fg(self, color, StreamType::Stdout)
    }

    /// Give this value the specified background colour, when color is enabled for `stdout`.
    fn bg<C: Into<Option<Color>>>(self, color: C) -> Background<Self> {
        StreamAwareFmt::bg(self, color, StreamType::Stdout)
    }
}

#[cfg(feature = "concolor")]
impl<T: fmt::Display> StdoutFmt for T {}

#[derive(Copy, Clone, Debug)]
pub struct Foreground<T>(T, Option<Color>);
impl<T: fmt::Display> fmt::Display for Foreground<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(col) = self.1 {
            write!(f, "{}", Paint::new(&self.0).fg(col))
        } else {
            write!(f, "{}", self.0)
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Background<T>(T, Option<Color>);
impl<T: fmt::Display> fmt::Display for Background<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(col) = self.1 {
            write!(f, "{}", Paint::new(&self.0).bg(col))
        } else {
            write!(f, "{}", self.0)
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Styled<T>(T, Option<Style>);
impl<T: fmt::Display> fmt::Display for Styled<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(style) = self.1 {
            write!(f, "{}", Paint::new(&self.0).paint(style))
        } else {
            write!(f, "{}", self.0)
        }
    }
}

#[allow(clippy::large_enum_variant)]
pub(crate) enum WrappedWriter<W: Write> {
    Strip(strip_ansi_escapes::Writer<W>),
    Keep(W),
}

impl<W: Write> WrappedWriter<W> {
    pub(crate) fn new(w: W, config: &Config) -> Self {
        match config.ansi_mode {
            AnsiMode::Off => Self::Strip(strip_ansi_escapes::Writer::new(w)),
            AnsiMode::On => Self::Keep(w),
        }
    }
}

impl<W: Write> Write for WrappedWriter<W> {
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Strip(w) => w.flush(),
            Self::Keep(w) => w.flush(),
        }
    }

    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Strip(w) => w.write(buf),
            Self::Keep(w) => w.write(buf),
        }
    }
}

/// A type that can generate distinct 8-bit colors.
pub struct ColorGenerator {
    state: [u16; 3],
    min_brightness: f32,
}

impl Default for ColorGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorGenerator {
    /// Create a new [`ColorGenerator`] with the given pre-chosen state.
    ///
    /// The minimum brightness can be used to control the colour brightness (0.0 - 1.0). The default is 0.5.
    pub const fn from_state(state: [u16; 3], min_brightness: f32) -> Self {
        Self {
            state,
            min_brightness: min_brightness.max(0.0).min(1.0),
        }
    }

    /// Create a new [`ColorGenerator`] with the default state.
    pub const fn new() -> Self {
        Self::from_state([30000, 15000, 35000], 0.5)
    }

    /// Generate the next colour in the sequence.
    #[allow(clippy::should_implement_trait)]
    pub const fn next(&mut self) -> Color {
        // `for i in n..m` not supported in const fn, so workaround that
        let mut i = 0;
        while i < 3 {
            // magic constant, one of only two that have this property!
            self.state[i] = (self.state[i] as usize).wrapping_add(40503 * (i * 4 + 1130)) as u16;
            i += 1;
        }
        Color::Fixed(
            16 + ((self.state[2] as f32 / 65535.0 * (1.0 - self.min_brightness)
                + self.min_brightness)
                * 5.0
                + (self.state[1] as f32 / 65535.0 * (1.0 - self.min_brightness)
                    + self.min_brightness)
                    * 30.0
                + (self.state[0] as f32 / 65535.0 * (1.0 - self.min_brightness)
                    + self.min_brightness)
                    * 180.0) as u8,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn const_colors() {
        const COLORS: [Color; 3] = {
            let mut gen = ColorGenerator::new();
            [gen.next(), gen.next(), gen.next()]
        };
        assert_ne!(COLORS[0], COLORS[1]);
        assert_ne!(COLORS[1], COLORS[2]);
        assert_ne!(COLORS[2], COLORS[0]);
    }
}
