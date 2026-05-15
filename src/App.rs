use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

pub enum AppState {
    Running,
    Exiting,
}

#[derive(Debug)]
pub enum CurrentView {
    Startup,
    Login,
    Search,
    Player,
}

#[derive(Debug)]
pub struct App {
    pub key_input: String,
    pub current_view: CurrentView,
    pub exit: bool,
}

impl App {
    pub fn new() -> App {
        App {
            key_input: String::new(),
            current_view: CurrentView::Startup,
            exit: false,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events();
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Esc => self.exit(),
            KeyCode::Left => self.next_track(),
            KeyCode::Right => self.last_track(),
            _ => {}
        }
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn next_track(&mut self) {
        todo!()
    }

    fn last_track(&mut self) {
        todo!()
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Ratafy ".bold());

        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);

        todo!()
    }
}
