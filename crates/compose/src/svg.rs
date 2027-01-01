//! The outlines of small drawings in SVG: what their `d` attributes say, as absolute lines and curves.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move((f32, f32)),
    Line((f32, f32)),
    Cubic((f32, f32), (f32, f32), (f32, f32)),
    Quad((f32, f32), (f32, f32)),
    /// Radii, the turn of the ellipse in degrees, the long way round, clockwise, and where it ends.
    Arc((f32, f32), f32, bool, bool, (f32, f32)),
    Close,
}

/// The `d` of every path of a drawing.
pub fn paths(svg: &str) -> impl Iterator<Item = &str> {
    svg.split(" d=\"").skip(1).filter_map(|rest| rest.split('"').next())
}

/// One `d`. What cannot be read ends it there.
pub fn outline(d: &str) -> Vec<Seg> {
    let mut r = Reader(d.as_bytes());
    let mut out = Vec::new();
    let (mut at, mut start, mut command) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32), b' ');
    // The control points of the curve before, which `S` and `T` mirror.
    let (mut cubic, mut quad) = (None, None);
    loop {
        match r.command() {
            Some(c) => command = c,
            // Numbers without a letter repeat the one before.
            None if r.0.is_empty() || matches!(command, b' ' | b'Z' | b'z') => return out,
            None => {}
        }
        let base = if command.is_ascii_lowercase() { at } else { (0.0, 0.0) };
        let mirrored = |c: Option<(f32, f32)>| c.map_or(at, |(x, y)| (2.0 * at.0 - x, 2.0 * at.1 - y));
        let (was_cubic, was_quad) = (cubic.take(), quad.take());
        let seg = (|| {
            Some(match command.to_ascii_uppercase() {
                b'M' => Seg::Move(r.point(base)?),
                b'L' => Seg::Line(r.point(base)?),
                b'H' => Seg::Line((base.0 + r.number()?, at.1)),
                b'V' => Seg::Line((at.0, base.1 + r.number()?)),
                b'C' => Seg::Cubic(r.point(base)?, r.point(base)?, r.point(base)?),
                b'S' => Seg::Cubic(mirrored(was_cubic), r.point(base)?, r.point(base)?),
                b'Q' => Seg::Quad(r.point(base)?, r.point(base)?),
                b'T' => Seg::Quad(mirrored(was_quad), r.point(base)?),
                b'A' => Seg::Arc((r.number()?, r.number()?), r.number()?, r.flag()?, r.flag()?, r.point(base)?),
                b'Z' => Seg::Close,
                _ => return None,
            })
        })();
        let Some(seg) = seg else { return out };
        at = match seg {
            Seg::Move(p) => {
                start = p;
                // Further pairs of a move are lines.
                command = if command == b'm' { b'l' } else { b'L' };
                p
            }
            Seg::Line(p) | Seg::Arc(.., p) => p,
            Seg::Cubic(_, c, p) => {
                cubic = Some(c);
                p
            }
            Seg::Quad(c, p) => {
                quad = Some(c);
                p
            }
            Seg::Close => start,
        };
        out.push(seg);
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn skip(&mut self) {
        while self.0.first().is_some_and(|c| c.is_ascii_whitespace() || *c == b',') {
            self.0 = &self.0[1..];
        }
    }
    fn command(&mut self) -> Option<u8> {
        self.skip();
        let c = *self.0.first().filter(|c| c.is_ascii_alphabetic())?;
        self.0 = &self.0[1..];
        Some(c)
    }
    /// They are written as close as they can be: `1.5.5` is two, and so is `3-4`.
    fn number(&mut self) -> Option<f32> {
        self.skip();
        let (mut n, mut dot, mut exp) = (0, false, false);
        while let Some(&c) = self.0.get(n) {
            match c {
                b'0'..=b'9' => {}
                b'-' | b'+' if n == 0 || matches!(self.0[n - 1], b'e' | b'E') => {}
                b'.' if !dot && !exp => dot = true,
                b'e' | b'E' if !exp && n > 0 => exp = true,
                _ => break,
            }
            n += 1;
        }
        let (head, tail) = self.0.split_at(n);
        let v = std::str::from_utf8(head).ok()?.parse().ok()?;
        self.0 = tail;
        Some(v)
    }
    /// One digit, which may stand right before the next number.
    fn flag(&mut self) -> Option<bool> {
        self.skip();
        let v = match self.0.first()? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.0 = &self.0[1..];
        Some(v)
    }
    fn point(&mut self, base: (f32, f32)) -> Option<(f32, f32)> {
        Some((base.0 + self.number()?, base.1 + self.number()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_become_absolute() {
        use Seg::*;
        assert_eq!(outline("M1,2l3,4H10v-1.5.5Z"), [Move((1.0, 2.0)), Line((4.0, 6.0)), Line((10.0, 6.0)), Line((10.0, 4.5)), Line((10.0, 5.0)), Close]);
        assert_eq!(outline("m1 1 2 0 0 2z m1 0"), [Move((1.0, 1.0)), Line((3.0, 1.0)), Line((3.0, 3.0)), Close, Move((2.0, 1.0))]);
        assert_eq!(outline("M0,0a8,8,0,012-3"), [Move((0.0, 0.0)), Arc((8.0, 8.0), 0.0, false, true, (2.0, -3.0))]);
        assert_eq!(outline("M0,0C0,1,1,2,2,2s2,1,2,2"), [Move((0.0, 0.0)), Cubic((0.0, 1.0), (1.0, 2.0), (2.0, 2.0)), Cubic((3.0, 2.0), (4.0, 3.0), (4.0, 4.0))]);
        assert_eq!(outline("M1,1junk"), [Move((1.0, 1.0))]);
    }

    #[test]
    fn the_paths_of_a_drawing_are_found() {
        assert_eq!(paths(r#"<svg viewBox="0 0 256 256"><path d="M1,1Z"/><path opacity="1" d="M2,2"/></svg>"#).collect::<Vec<_>>(), ["M1,1Z", "M2,2"]);
    }
}
