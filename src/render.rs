use std::io::{self, Write};

use crossterm::{cursor, queue, style};

use crate::types::{Cell, TermColor};

/// Double-buffered terminal renderer. Keeps a front buffer (what's on screen)
/// and a back buffer (what we're drawing). Only pushes diffs to the terminal
/// for performance — this is key to hitting 60 FPS.
pub struct Renderer {
    pub width: u16,
    pub height: u16,
    front: Vec<Cell>,
    back: Vec<Cell>,
    /// Track whether we need a full redraw (e.g. after resize).
    force_redraw: bool,
}

impl Renderer {
    pub fn new(width: u16, height: u16) -> Self {
        let size = (width as usize) * (height as usize);
        Self {
            width,
            height,
            front: vec![Cell::empty(); size],
            back: vec![Cell::empty(); size],
            force_redraw: true,
        }
    }

    /// Resize the buffers when the terminal size changes.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        let size = (width as usize) * (height as usize);
        self.front = vec![Cell::empty(); size];
        self.back = vec![Cell::empty(); size];
        self.force_redraw = true;
    }

    /// Clear the back buffer so we can start drawing a new frame.
    pub fn clear(&mut self) {
        for cell in self.back.iter_mut() {
            *cell = Cell::empty();
        }
    }

    /// Set a cell in the back buffer at the given position.
    pub fn set(&mut self, x: u16, y: u16, cell: Cell) {
        if x < self.width && y < self.height {
            let idx = (y as usize) * (self.width as usize) + (x as usize);
            self.back[idx] = cell;
        }
    }

    /// Draw a character with a foreground color at the given position.
    pub fn draw_char(&mut self, x: u16, y: u16, ch: char, fg: TermColor) {
        self.set(x, y, Cell::new(ch, fg));
    }

    /// Draw a string starting at the given position.
    pub fn draw_str(&mut self, x: u16, y: u16, s: &str, fg: TermColor) {
        for (i, ch) in s.chars().enumerate() {
            let col = x + i as u16;
            if col < self.width {
                self.draw_char(col, y, ch, fg);
            }
        }
    }

    /// Flush the back buffer to the terminal, only writing cells that changed.
    /// This diff-based approach is what makes 60 FPS possible in the terminal.
    pub fn flush(&mut self) -> io::Result<()> {
        let mut stdout = io::stdout();
        let mut last_fg = TermColor::Reset;

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = (y as usize) * (self.width as usize) + (x as usize);
                let new_cell = self.back[idx];
                let old_cell = self.front[idx];

                // Only update cells that have actually changed.
                if new_cell != old_cell || self.force_redraw {
                    queue!(stdout, cursor::MoveTo(x, y))?;

                    // Only change color when it differs from the last one we set.
                    if new_cell.fg != last_fg || self.force_redraw {
                        queue!(
                            stdout,
                            style::SetForegroundColor(new_cell.fg.to_crossterm_color())
                        )?;
                        last_fg = new_cell.fg;
                    }

                    queue!(stdout, style::Print(new_cell.ch))?;
                    self.front[idx] = new_cell;
                }
            }
        }

        self.force_redraw = false;
        stdout.flush()?;
        Ok(())
    }
}
