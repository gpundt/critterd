use crate::world::world::World;
use critterd_pet::critter::critter::Critter;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph},
};
use std::io;

pub enum AppMode {
    Interactive,
    Idle,
}

pub struct App {
    mode: AppMode,
    world: World,
    critters: Vec<Box<dyn Critter>>,
    selected_critter: Option<usize>,
    exit: bool,
}

impl App {
    pub fn new(mode: AppMode, world: World) -> Self {
        Self {
            mode,
            world,
            critters: Vec::new(),
            selected_critter: None,
            exit: false,
        }
    }
    pub fn add_critter(&mut self, critter: Box<dyn Critter>) {
        self.critters.push(critter);
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let title = Line::from("Critter World".bold()).centered();
        let block = Block::bordered().title(title);

        let content = self
            .critters
            .iter()
            .map(|critter| critter.to_string())
            .collect::<Vec<_>>()
            .join("\n\n");

        let text = Paragraph::new(content).centered().block(block);
        frame.render_widget(text, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if let Event::Key(key_event) = event::read()? {
            if key_event.kind == KeyEventKind::Press {
                match key_event.code {
                    KeyCode::Char('q') => self.exit = true,
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
