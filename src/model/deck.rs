use super::card::{Card, ESuit};
use rand::{rngs::ThreadRng, seq::SliceRandom};

pub struct Deck
{
    cards: Vec<Card>
}

impl Deck
{
    pub fn new() -> Self
    {
        let mut cards:Vec<Card> = (1..=13).map(|i| Card::new(ESuit::Club, i)).collect();
        cards.extend((1..=13).map(|i| Card::new(ESuit::Diamond, i)));
        cards.extend((1..=13).map(|i| Card::new(ESuit::Heart, i)));
        cards.extend((1..=13).map(|i| Card::new(ESuit::Spade, i)));
        for _ in 0..2
        {
            cards.push(Card::newNoValue(ESuit::Joker));
        }

        Self{cards}
    }

    pub fn gCards(&self) -> &Vec<Card>
    {
        &self.cards
    }

    pub fn shuffle(&mut self)
    {
        let mut rng: ThreadRng = rand::rng();

        self.cards.shuffle(&mut rng);
    }
}