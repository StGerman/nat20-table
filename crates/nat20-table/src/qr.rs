//! The table's link as a QR code in a terminal (TS `game/src/play/qr.ts`, CON-41): two rows of
//! modules per line with the upper half block, dark on light in colours set explicitly so it reads
//! on a dark terminal and a light one, with the four-module quiet zone a scanner needs.

use qrcode::{Color, EcLevel, QrCode};

const QUIET: usize = 4;
const DARK_FG: &str = "\x1b[30m";
const LIGHT_FG: &str = "\x1b[97m";
const DARK_BG: &str = "\x1b[40m";
const LIGHT_BG: &str = "\x1b[107m";
const RESET: &str = "\x1b[0m";

/// Whether each module of `text`'s code is dark, quiet zone included, row by row.
pub fn modules(text: &str) -> Vec<Vec<bool>> {
    let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::M)
        .expect("a table link fits a QR code");
    let n = code.width();
    let colors = code.to_colors();
    let size = n + 2 * QUIET;
    (0..size)
        .map(|row| {
            (0..size)
                .map(|col| {
                    (QUIET..n + QUIET).contains(&row)
                        && (QUIET..n + QUIET).contains(&col)
                        && colors[(row - QUIET) * n + (col - QUIET)] == Color::Dark
                })
                .collect()
        })
        .collect()
}

/// The link's QR code as terminal lines, one line per two rows of modules.
pub fn qr_lines(text: &str) -> Vec<String> {
    let grid = modules(text);
    let size = grid.len();
    (0..size)
        .step_by(2)
        .map(|row| {
            let mut line = String::new();
            for col in 0..size {
                let top = grid[row][col];
                let bottom = row + 1 < size && grid[row + 1][col];
                line.push_str(if top { DARK_FG } else { LIGHT_FG });
                line.push_str(if bottom { DARK_BG } else { LIGHT_BG });
                line.push('▀');
            }
            line.push_str(RESET);
            line
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINK: &str = "fineprint://table?host=192.168.1.5&port=7020&token=0123456789abcdef0123456789abcdef&table=t1";

    /// The lines read back: each half block's colours give two modules.
    fn read_back(lines: &[String]) -> Vec<Vec<bool>> {
        let mut rows = Vec::new();
        for line in lines {
            let (mut top, mut bottom) = (Vec::new(), Vec::new());
            for cell in line
                .trim_end_matches(RESET)
                .split('▀')
                .filter(|c| !c.is_empty())
            {
                top.push(cell.starts_with(DARK_FG));
                bottom.push(cell.ends_with(DARK_BG));
            }
            rows.push(top);
            rows.push(bottom);
        }
        rows
    }

    #[test]
    fn the_code_decodes_to_the_link() {
        let mut grid = read_back(&qr_lines(LINK));
        let size = grid[0].len();
        grid.truncate(size);
        let mut image = rqrr::PreparedImage::prepare_from_greyscale(size * 4, size * 4, |x, y| {
            if grid[y / 4][x / 4] { 0 } else { 255 }
        });
        let found = image.detect_grids();
        assert_eq!(found.len(), 1);
        let (_, content) = found[0].decode().unwrap();
        assert_eq!(content, LINK);
    }

    #[test]
    fn the_quiet_zone_is_light() {
        let grid = modules(LINK);
        assert!(grid[..QUIET].iter().all(|row| row.iter().all(|m| !m)));
        assert!(grid.iter().all(|row| row[..QUIET].iter().all(|m| !m)));
    }
}
