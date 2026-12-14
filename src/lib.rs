use std::io::{self, BufRead, Write};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CatOptions {
    pub number_all: bool,
    pub number_nonblank: bool,
    pub squeeze_blank: bool,
    pub show_ends: bool,
}

#[derive(Debug, Default)]
pub struct CatState {
    pub line_number: u64,
    pub prev_blank: bool,
}

/// Streams a single reader into writer while preserving line numbering and squeeze state across files.
pub fn cat_stream<R: BufRead, W: Write>(
    mut reader: R,
    writer: &mut W,
    opts: CatOptions,
    state: &mut CatState,
) -> io::Result<()> {
    // Fast path: raw byte copy when no line-level transformation is requested.
    if !opts.number_all && !opts.number_nonblank && !opts.squeeze_blank && !opts.show_ends {
        io::copy(&mut reader, writer)?;
        return Ok(());
    }

    let mut line = Vec::with_capacity(4096);
    loop {
        line.clear();
        let n = reader.read_until(b'\n', &mut line)?;
        if n == 0 {
            break;
        }

        let has_newline = line.ends_with(b"\n");
        let content_len = if has_newline { line.len() - 1 } else { line.len() };
        let is_blank = content_len == 0 || (content_len == 1 && line[0] == b'\r');

        if opts.squeeze_blank && is_blank {
            if state.prev_blank {
                continue;
            }
            state.prev_blank = true;
        } else {
            state.prev_blank = false;
        }

        if opts.number_nonblank {
            if !is_blank {
                state.line_number += 1;
                write!(writer, "{:>6}\t", state.line_number)?;
            }
        } else if opts.number_all {
            state.line_number += 1;
            write!(writer, "{:>6}\t", state.line_number)?;
        }

        if opts.show_ends && has_newline {
            writer.write_all(&line[..content_len])?;
            writer.write_all(b"$\n")?;
        } else {
            writer.write_all(&line)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn fast_path_copies_binary_exact() {
        let input: &[u8] = &[0x00, 0xFF, b'a', b'\n', 0xFE];
        let mut out = Vec::new();
        let mut state = CatState::default();
        cat_stream(Cursor::new(input), &mut out, CatOptions::default(), &mut state).unwrap();
        assert_eq!(out, input);
    }

    #[test]
    fn numbers_nonblank_and_squeezes_blanks() {
        let input = b"alpha\n\n\nbeta\n";
        let mut out = Vec::new();
        let mut state = CatState::default();
        let opts = CatOptions {
            number_nonblank: true,
            squeeze_blank: true,
            ..Default::default()
        };
        cat_stream(Cursor::new(input), &mut out, opts, &mut state).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "     1\talpha\n\n     2\tbeta\n");
    }

    #[test]
    fn state_persists_across_multiple_streams() {
        let mut out = Vec::new();
        let mut state = CatState::default();
        let opts = CatOptions { number_all: true, show_ends: true, ..Default::default() };
        cat_stream(Cursor::new(b"a\n"), &mut out, opts, &mut state).unwrap();
        cat_stream(Cursor::new(b"b\n"), &mut out, opts, &mut state).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "     1\ta$\n     2\tb$\n");
    }
}
