use crate::{errors::AppError::InvalidCardValue, model::card::{Card, ESuit}};
use anyhow::{Result, Ok};

pub fn displayCard(card: &Card) -> Result<()>
{
    let suit: &str = match card.gSuit()
    {
        ESuit::Club => "\u{2667}",
        ESuit::Diamond => "\u{2662}",
        ESuit::Heart => "\u{2661}",
        ESuit::Spade => "\u{2664}",
        ESuit::Joker => "\u{1F0DF}", 
    };

    if *card.gSuit() == ESuit::Joker
    {
        print!("{}", suit);
        return Ok(());
    }

    let value: &str = match card.gValue()
    {
        2..=10 => &card.gValue().to_string(),
        1 => "A",
        11 => "J",
        12 => "Q",
        13 => "K",
        _ => return Err(InvalidCardValue(*card.gValue()).into())
    };

    print!("{}{}", value, suit);

    Ok(())
}