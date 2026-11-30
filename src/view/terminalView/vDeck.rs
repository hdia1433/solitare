use crate::model::Deck;
use super::vCard;
use anyhow::{Ok, Result};

pub fn displayDeck(deck: &Deck) -> Result<()>
{
    for card in deck.gCards()
    {
        vCard::displayCard(card)?;
        print!(" ");
    }

    println!();

    Ok(())
}