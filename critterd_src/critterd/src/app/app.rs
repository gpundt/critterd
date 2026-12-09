use crate::world::world::World;
use critterd_pet::critter::critter::Critter;
use crossterm::event::{self, Event, EventStream, KeyCode, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph},
};
use std::io;

use futures::StreamExt;
use std::time::Duration;
use tokio::time::interval;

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

    pub async fn run(&mut self, terminal: &mut DefaultTerminal, tick_ms: u64) -> io::Result<()> {
        let mut reader = EventStream::new();
        let mut ticker = interval(Duration::from_millis(tick_ms));

        while !self.exit {
            tokio::select! {
                // Ticker updates view
                _ = ticker.tick() => {
                    terminal.draw(|frame| self.draw(frame))?;
                    for critter in &mut self.critters {
                        critter.update();
                    }
                },

                // Non-blocking read of user input events
                Some(Ok(event)) = reader.next() => {
                    self.handle_events(event)?;
                }
            }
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

    fn handle_events(&mut self, event: Event) -> io::Result<()> {
        if let Event::Key(key) = event {
            if key.code == KeyCode::Char('q') {
                self.exit = true;
            }
        }
        Ok(())
    }
}
