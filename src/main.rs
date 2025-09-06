use color_eyre::{
    Result,
    eyre::{WrapErr, bail},
};
use ratatui::{
    Frame,
    buffer::Buffer,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    layout::Rect,
    prelude::{Constraint, Layout},
    style::{Color, Modifier, Style, Stylize},
    symbols::border,
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};
use std::{
    fmt::{Display, Error, Formatter},
    string::ToString,
};
//use as_bytes::AsBytes;
mod tui;

fn main() -> Result<()> {
    pub trait SwapBytes {
        // Required method
        fn swap_bytes_mut(&mut self);
    }

    pub trait Display {
        // Required method
        fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error>;
    }
    pub trait ToString {
        // Required method
        fn to_string(&self, _: impl std::fmt::Display) -> String;
    }

    color_eyre::install()?;
    let mut terminal = tui::init()?;
    let app_result = App::default().run(&mut terminal);
    if let Err(err) = tui::restore() {
        eprintln!(
            "failed to restore terminal. Run `reset` or restart your terminal to recover: {err}"
        );
    }
    app_result
}

#[derive(Debug, Default)]
pub struct App<'a> {
    counter: u8,
    counter2: u8,
    is_Space: u8,
    exit: bool,
    isDown: u8,
    Write: String,
    Write2: String,
    Write3: String,
    Text: String,
    Text2: String,
    stupid: String,
    damnitworks: String,
    Text3: String,
    Text4: String,
    Text5: String,
    counter3: f32,
    symbl: &'a str,
    Output: f32,
    textthing: String,
}

impl App<'_> {
    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut tui::Tui) -> Result<()> {
        self.counter3 = 0.0;
        self.callnum();
        self.change_symbl();
        while !self.exit {
            terminal.draw(|frame| self.render_frame(frame))?;
            self.handle_events().wrap_err("handle events failed")?;
        }
        Ok(())
    }
    fn render_frame(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    /// updates the application's state based on user input
    fn handle_events(&mut self) -> Result<()> {
        self.callDown();
        match event::read()? {
            // it's important to check that the event is a key press event as
            // crossterm also emits key release and repeat events on Windows.
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => self
                .handle_key_event(key_event)
                .wrap_err_with(|| format!("handling key event failed:\n{key_event:#?}")),
            _ => Ok(()),
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> Result<()> {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.decrement_counter()?,
            KeyCode::Right => self.increment_counter()?,
            KeyCode::Down => self.Down_counter()?,
            KeyCode::Up => self.Up_counter()?,

            _ => {}
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn decrement_counter(&mut self) -> Result<()> {
  //      if self.isDown == 0 {if self.counter > 0 {self.counter -= 1; } return Ok(()); }else if self.isDown == 1 { if self.counter2 > 0 {self.counter2 -= 1; } else if self.isDown == 2 if self.counter3 > 0.0 { self.counter3 - 1.0 }  }
        match self.isDown {
        0 => if self.counter > 0 {self.counter -= 1;},
        1 => if self.counter2 > 0 {self.counter2 -= 1;},
        2_u8..=u8::MAX => if self.counter3 > 0.0 {self.counter3 -= 1.0;},
  }   
        self.callDown();
        
        Ok(())
    }

    fn Up_counter(&mut self) -> Result<()> {
        if self.isDown > 0 {
            self.isDown -= 1;
        }
        self.callDown();

        Ok(())
    }
    fn Down_counter(&mut self) -> Result<()> {
        self.isDown += 1;
        self.callDown();
        Ok(())
    }

    fn increment_counter(&mut self) -> Result<()> {
           
      match self.isDown {
        0 => self.counter += 1,
        1 => self.counter2 += 1,
        2_u8..=u8::MAX => if self.counter3 < 3.0 {self.counter3 += 1.0;},
      }
        

        self.callDown();
        Ok(())
    }

    fn callnum(&mut self) {
        self.Write = "<0>".to_string();
        self.Write2 = "0".to_string();
        self.stupid = ">".to_string();
        self.damnitworks = "<".to_string();
        self.Text2 = "Value2: ".to_string();
        self.Text = "Value1: ".to_string();
        self.Text3 = "Operator: ".to_string();
        self.Text4 = " Output ".to_string();
        self.Text5 = ":".to_string();
    }

    fn callDown(&mut self) {
        if self.isDown == 0 {
            let mut count = vec![
                self.damnitworks.to_string().into(),
                self.counter.to_string().into(),
                self.stupid.to_string(),
            ];
            let s: String = count.into_iter().collect();
            self.Write = s;
            let mut count2 = vec![self.counter2.to_string()];
            let s: String = count2.into_iter().collect();
            self.Write2 = s;
            self.change_symbl();
            let mut count3 = vec![self.counter3.to_string()];
            let s: String = count3.into_iter().collect();
            self.Write3 = s;
        } else if self.isDown == 1 {
            let mut count2 = vec![
                self.damnitworks.to_string().into(),
                self.counter2.to_string().into(),
                self.stupid.to_string(),
            ];
            let s: String = count2.into_iter().collect();
            self.Write2 = s;
            let mut count = vec![self.counter.to_string()];
            let s: String = count.into_iter().collect();
            self.Write = s;
            self.change_symbl();
            let mut count3 = vec![self.counter3.to_string()];
            let s: String = count3.into_iter().collect();
            self.Write3 = s;
        } else if self.isDown == 2 {
            self.change_symbl();
            let mut count3 = vec![
                self.damnitworks.to_string().into(),
                self.symbl.to_string().into(),
                self.stupid.to_string(),
            ];
            let s: String = count3.into_iter().collect();
            self.Write3 = s;

            let mut count = vec![self.counter.to_string()];
            let s: String = count.into_iter().collect();
            self.Write = s;
            let mut count2 = vec![self.counter2.to_string()];
            let s: String = count2.into_iter().collect();
            self.Write2 = s;
        } else if self.isDown == 3 {
            let thing: f32 = self.counter as f32;
            let thing1: f32 = self.counter2 as f32;
          match self.counter3 {
            0.0 => self.Output = thing + thing1,
            1.0 => self.Output = thing - thing1,
            2.0 => self.Output = thing * thing1,
            3.0 => self.Output = thing / thing1,
            _ => self.Output = 3404.0,
        }

        }
    }
    fn change_symbl(&mut self) {
        match self.counter3 {
            0.0 => self.symbl = "+",
            1.0 => self.symbl = "-",
            2.0 => self.symbl = "X",
            3.0 => self.symbl = "÷",
            _ => self.symbl = "÷"
        }
    }
}

impl Widget for &App<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let areas = Layout::vertical([Constraint::Max(9); 6]).split(area);
        let title = Line::from(" TUI Rust Calculator ".bold());
        let instructions = Line::from(vec![
            " Decrement ".into(),
            "<Left>".blue().bold(),
            " Up ".into(),
            "<Up>".blue().bold(),
            " Down ".bold(),
            "<Down>".blue().bold(),
            " Increment ".into(),
            "<Right>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        let block = Block::default()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .borders(Borders::ALL)
            .border_set(border::THICK);

        let counter_text = Text::from(vec![Line::from(vec![
            self.Text.to_string().into(),
            self.Write.to_string().yellow(),
        ])]);

        let counter2_text = Text::from(vec![Line::from(vec![
            self.Text2.to_string().into(),
            self.Write2.to_string().yellow(),
        ])]);

        let counter3_text = Text::from(vec![Line::from(vec![
            self.Text3.to_string().into(),
            self.Write3.to_string().yellow(),
        ])]);

        let counter4_text = Text::from(vec![Line::from(vec![self.Text4.to_string().white()])]);

        let counter5_text = Text::from(vec![Line::from(vec![
            self.Text5.to_string().yellow().into(),
            self.Output.to_string().yellow(),
        ])]);

        let textOutput = Text::raw(format!(
            "{counter_text}\n{counter2_text}\n{counter3_text}\n{counter4_text}\n{counter5_text}"
        ));

        Paragraph::new(textOutput)
            .wrap(Wrap { trim: false })
            .centered()
            .block(block)
            .render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use ratatui::style::Style;

    use super::*;

    #[test] //this does not work 
    fn render() {
        let app = App::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));

        app.render(buf.areas, &mut buf);

        let mut expected = Buffer::with_lines(vec![
            "┏━━━━━━━━━━━━━━━━━━━━━━━━━━TUI Rust Calculator━━━━━━━━━━━━━━━━━━━━━━━┓",
            "┃                             Value1: <0>                            ┃",
            "┃                             Value2:  0                             ┃",
            "┃                             Operator:                              ┃",
            "┃                             Output                                 ┃",
            "┃                                :                                   ┃",
            "┃                                                                    ┃",
            "┃                                                                    ┃",
            "┗━ Decrement <Left> Up <Up> Down <Down> Increment <Right> Quit <Q> ━━┛",
        ]);
        let title_style = Style::new().bold();
        let counter_style = Style::new().yellow();
        let key_style = Style::new().blue().bold();
        expected.set_style(Rect::new(14, 0, 22, 1), title_style);
        expected.set_style(Rect::new(28, 1, 1, 1), counter_style);
        expected.set_style(Rect::new(13, 3, 6, 1), key_style);
        expected.set_style(Rect::new(30, 3, 7, 1), key_style);
        expected.set_style(Rect::new(43, 3, 4, 1), key_style);

        assert_eq!(buf, expected);
    }

    #[test]
    fn handle_key_event() {
        let mut app = App::default();
        app.handle_key_event(KeyCode::Right.into()).unwrap();
        assert_eq!(app.counter, 1);

        app.handle_key_event(KeyCode::Left.into()).unwrap();
        assert_eq!(app.counter, 0);

        let mut app = App::default();
        app.handle_key_event(KeyCode::Char('q').into()).unwrap();
        assert!(app.exit);
    }

    #[test]
    #[should_panic(expected = "attempt to subtract with overflow")]
    fn handle_key_event_panic() {
        let mut app = App::default();
        let _ = app.handle_key_event(KeyCode::Left.into());
    }

    #[test]
    fn handle_key_event_overflow() {
        let mut app = App::default();
        assert!(app.handle_key_event(KeyCode::Right.into()).is_ok());
        assert!(app.handle_key_event(KeyCode::Right.into()).is_ok());
        assert_eq!(
            app.handle_key_event(KeyCode::Right.into())
                .unwrap_err()
                .to_string(),
            "counter overflow"
        );
    }
}
