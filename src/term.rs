pub fn clear_screen() {
    print!("{esc}c", esc = 27 as char);
}

pub fn move_cursor(x: usize, y: usize) {
    print!("{esc}[{y};{x}H", esc = 27 as char, x = x, y = y);
}

pub fn hide_cursor() {
    print!("{esc}[?25l", esc = 27 as char);
}

pub fn unhide_cursor() {
    print!("{esc}[?25h", esc = 27 as char);
}

pub fn print_char_at(x: usize, y: usize, c: char) {
    move_cursor(x, y);
    print!("{}", c);
    hide_cursor();
}

