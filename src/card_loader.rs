use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

use indicium::simple::SearchIndex;

use crate::models::card::Card;
use crate::models::card_rating::CardRating;

const CARD_DATA_PATH: &str = "./resource/eternal-cards.json";

const CARD_RATING_PATH: &str = "./resource/card_rating.txt";
const CARD_RATING_FORMAT: &str = "14.0";

pub fn load_card_data() -> Vec<Card> {
    let card_data = std::fs::read_to_string(CARD_DATA_PATH).expect("failed to read card data");
    let cards: Vec<Card> = serde_json::from_str(&card_data).expect("failed to parse card data");

    cards
}

pub fn load_card_hashmap_by_name() -> HashMap<String, Card> {
    let cards = load_card_data();
    let mut card_hashmap = HashMap::new();

    for card in cards {
        card_hashmap.insert(card.name.clone(), card);
    }

    card_hashmap
}

pub fn load_card_rating() -> HashMap<String, String> {
    let mut card_ratings: HashMap<String, String> = HashMap::new();

    let file = File::open(CARD_RATING_PATH).unwrap();
    let reader = BufReader::new(file);

    let rating_remap: HashMap<&str, &str> =
        HashMap::from([("4 deliveries", "D+"), ("10 cylices", "D")]);

    reader.lines().skip(1).for_each(|line| {
        let line = line.unwrap();
        let mut iter = line.split("\t");
        let rating = iter.next().unwrap();

        while let Some(name) = iter.next() {
            if name.is_empty() {
                continue;
            }
            let rating = rating_remap.get(rating).unwrap_or(&rating);
            card_ratings.insert(name.to_string(), rating.to_string());
        }
    });

    let all_ratings = card_ratings.values().collect::<HashSet<_>>();

    card_ratings
}

pub fn get_card_rating_list() -> Vec<CardRating> {
    load_card_rating()
        .iter()
        .map(|(name, rating)| CardRating {
            format: CARD_RATING_FORMAT.to_string(),
            name: name.to_string(),
            rating: rating.to_string(),
        })
        .collect()
}

/// Creates a search index from card data for efficient fuzzy searching.
/// The index maps card names to their card data.
pub fn load_card_search_index() -> SearchIndex<String> {
    let card_data = load_card_hashmap_by_name();
    let mut card_index = SearchIndex::default();

    for (key, _value) in card_data.iter() {
        card_index.insert(key, key);
    }

    card_index
}

/// Creates a search index from a list of cards (for capture mode).
/// The index maps card names to the card name strings (not Card objects).
pub fn create_card_search_index(cards: &[Card]) -> SearchIndex<String> {
    cards.iter().fold(SearchIndex::default(), |mut acc, card| {
        acc.insert(&card.name, &card.name);
        acc
    })
}

/// Creates a search index from a list of strings.
/// Useful for searching within a subset of items (e.g., current draft picks).
pub fn create_string_search_index(items: &[String]) -> SearchIndex<String> {
    items.iter().fold(SearchIndex::default(), |mut acc, item| {
        acc.insert(item, item);
        acc
    })
}
