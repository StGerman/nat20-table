// The table's link as a QR code in the Mac's terminal (CON-41; nat20-app #13 §7.6, #14 §5.3 L8): the
// phone's app scans it and sits at the table, so nobody types or pastes a link. Two rows of modules
// per line with the upper half block, dark on light in the terminal's own colours set explicitly,
// so it reads on a dark terminal and a light one, with the four-module quiet zone a scanner needs.
import qrcode from "qrcode-generator";

const QUIET = 4;
const DARK_FG = "\x1b[30m";
const LIGHT_FG = "\x1b[97m";
const DARK_BG = "\x1b[40m";
const LIGHT_BG = "\x1b[107m";
const RESET = "\x1b[0m";

/** The link's QR code as terminal lines, one line per two rows of modules. */
export function qrLines(text: string): string[] {
  const code = qrcode(0, "M");
  code.addData(text, "Byte");
  code.make();
  const n = code.getModuleCount();
  const size = n + 2 * QUIET;
  const dark = (row: number, col: number) => row >= QUIET && col >= QUIET && row < n + QUIET && col < n + QUIET && code.isDark(row - QUIET, col - QUIET);
  const lines: string[] = [];
  for (let row = 0; row < size; row += 2) {
    let line = "";
    for (let col = 0; col < size; col++) line += `${dark(row, col) ? DARK_FG : LIGHT_FG}${row + 1 < size && dark(row + 1, col) ? DARK_BG : LIGHT_BG}▀`;
    lines.push(line + RESET);
  }
  return lines;
}
