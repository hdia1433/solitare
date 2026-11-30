use crate::{model::Deck, view::terminalView::vDeck};
use anyhow::{Ok, Result};

pub struct Controller
{
    deck: Deck
}

impl Controller
{
    pub fn new() -> Self
    {
        let deck = Deck::new();
        Self {deck}
    }

    pub fn start(&mut self) -> Result<()>
    {
        vDeck::displayDeck(&self.deck)?;
        self.deck.shuffle();
        vDeck::displayDeck(&self.deck)?;

        Ok(())
    }
}