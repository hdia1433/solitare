use super::card::{Card, ESuit};
use rand::{rngs::ThreadRng, seq::SliceRandom};

pub struct Deck(Vec<Card>);

impl Deck
{
    pub fn new() -> Self
    {
        let mut deck:Vec<Card> = (1..=14).map(|i| Card::new(ESuit::Club, i)).collect();
        deck.extend((1..=14).map(|i| Card::new(ESuit::Diamond, i)));
        deck.extend((1..=14).map(|i| Card::new(ESuit::Heart, i)));
        deck.extend((1..=14).map(|i| Card::new(ESuit::Spade, i)));

        Self(deck)
    }

    pub fn shuffle(&mut self)
    {
        let mut rng: ThreadRng = rand::rng();

        self.0.shuffle(&mut rng);
    }
}