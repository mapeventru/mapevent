use super::FakeEntity;
use chrono::{Duration, Utc};
use domain::dto::commands::event::EventCreationData;
use domain::entities::coordinates::{Coordinates, Latitude, Longitude};
use domain::entities::event::{Event, EventStatus};
use domain::entities::identifiers::{
    CategoryID, EventID, Identifier, LocationID, OrganizerID, UserID,
};
use lazy_static::lazy_static;
use rand::rngs::ThreadRng;
use rand::seq::IndexedRandom;
use rand::Rng;
use rand_distr::weighted::WeightedIndex;
use rand_distr::{Distribution, Exp};

lazy_static! {
    static ref TITLE_PREFIXES: Vec<&'static str> = vec![
        "Annual",
        "Global",
        "Virtual",
        "Exclusive",
        "Premium",
        "International",
        "Local",
        "Epic",
    ];
    static ref TITLE_PRE_MAIN_PARTS: Vec<&'static str> = vec![
        "Rust",
        "C++",
        "BMSTU",
        "Python",
        "FPGA",
        "Honey",
        "Chocolate",
        "Apple",
        "Minecraft",
        "OG Buda",
        "Linux",
        "Java",
        "AMD",
        "Intel",
        "Beer",
        "Sausage",
        "Pancakes"
    ];
    static ref TITLE_MAIN_PARTS: Vec<&'static str> = vec![
        "Tech Summit",
        "Music Fest",
        "Hackathon",
        "Workshop",
        "Exhibition",
        "Conference",
        "Meetup",
        "Run",
        "Food Festival"
    ];
    static ref TITLE_SUFFIXES: Vec<&'static str> = vec![
        "2023",
        "Edition",
        "Experience",
        "Challenge",
        "Series",
        "Festival",
        "Awards",
    ];
    static ref DESCRIPTION_INTRO_PHRASES: Vec<&'static str> = vec![
        "Join us for",
        "Don't miss",
        "Be part of",
        "A day full of activities at",
        "We invite you to",
        "Get ready for",
        "Welcome to",
        "Get inspired at",
        "Experience the best of",
        "Celebrate the spirit of",
        "This year's event,",
        "A must-attend event,",
        "Join",
        "Mark your calendars for",
        "Explore cutting-edge innovations at",
        "Don't miss out on",
        "Network, learn, and grow at",
    ];
    static ref DESCRIPTION_MAIN_PARTS: Vec<&'static str> = vec![
        "exciting {EVENT_NAME} where experts share insights.",
        "{EVENT_NAME}, a unique gathering of professionals.",
        "{EVENT_NAME}, where innovation meets inspiration.",
        "{EVENT_NAME} brings together industry leaders for a day of learning and networking.",
        "{EVENT_NAME}, discover new trends and connect with like-minded professionals.",
        "{EVENT_NAME}, where creativity and innovation collide.",
        "{EVENT_NAME} with live demos, contests, and prizes.",
        "{EVENT_NAME}. Whether you're a beginner or expert, it has something for everyone.",
        "{EVENT_NAME}, where ideas turn into reality.",
        "{EVENT_NAME}. It's ultimate gathering for enthusiasts and experts alike.",
        "{EVENT_NAME}, the event of the year.",
        "{EVENT_NAME} is back with bigger venues, more speakers, and endless opportunities.",
        "{EVENT_NAME}. From panel discussions to live Q&A, this event covers it all.",
        "{EVENT_NAME} that's curated just for you.",
        "{EVENT_NAME}, where the community comes alive.",
        "{EVENT_NAME} features groundbreaking talks, workshops, and more.",
        "{EVENT_NAME} offers hands-on sessions and keynote speeches.",
        "{EVENT_NAME}. It's unforgettable journey into the future of the industry.",
    ];
    static ref DESCRIPTION_CONCLUSIONS: Vec<&'static str> = vec![
        "Register today!",
        "Limited seats available!",
        "Early bird discounts!",
        "Have fun!",
        "See you there!",
    ];
}

fn generate_title_and_description(rng: &mut ThreadRng) -> (String, String) {
    let title_prefix = TITLE_PREFIXES.choose(rng).unwrap();
    let title_main_part = TITLE_MAIN_PARTS.choose(rng).unwrap();
    let title_suffix = TITLE_SUFFIXES.choose(rng).unwrap();
    let title = if Rng::random_bool(rng, 0.3) {
        let title_pre_main_part = TITLE_PRE_MAIN_PARTS.choose(rng).unwrap();
        format!(
            "{} {} {} {}",
            title_prefix, title_pre_main_part, title_main_part, title_suffix
        )
    } else {
        format!("{} {} {}", title_prefix, title_main_part, title_suffix)
    };

    let description_intro = DESCRIPTION_INTRO_PHRASES.choose(rng).unwrap();
    let description_main_part = DESCRIPTION_MAIN_PARTS
        .choose(rng)
        .unwrap()
        .replace("{EVENT_NAME}", &title);
    let description_conclusion = DESCRIPTION_CONCLUSIONS.choose(rng).unwrap();
    let description = format!(
        "{} the {}\\n{}",
        description_intro, description_main_part, description_conclusion
    );

    (title, description)
}

use std::collections::HashSet;

const CATEGORIES_AMOUNT: usize = 5;
const SECONDS_IN_DAY: f64 = 86400.0;

impl<ID: Identifier> FakeEntity<ID> for Event<ID> {
    fn generate(id: ID) -> Self {
        let mut rng = rand::rng();
        let categories_amount_rand_var = Exp::new(1.0).unwrap();
        let start_random_seconds = rng.random_range(0.0..SECONDS_IN_DAY * 30.0);
        let end_random_seconds = rng.random_range(0.0..SECONDS_IN_DAY * 30.0);
        let start_datetime = Utc::now() + Duration::seconds(start_random_seconds as i64);
        let end_datetime = start_datetime + Duration::seconds(end_random_seconds as i64);
        let (title, description) = generate_title_and_description(&mut rng);
        let latitude_raw = rng.random_range(-90.0..=90.0);
        let longitude_raw = rng.random_range(-180.0..=180.0);
        let latitude = Latitude::new(latitude_raw).unwrap();
        let longitude = Longitude::new(longitude_raw).unwrap();
        let coordinates = Coordinates::new(latitude, longitude);
        let raw_user_id = ID::random(&mut rng);
        let raw_location_id = ID::random(&mut rng);
        let raw_organizer_id = ID::random(&mut rng);
        let raw_categories_amount: f64 = categories_amount_rand_var.sample(&mut rng);
        let categories_amount =
            f64::min(1.0 + raw_categories_amount, CATEGORIES_AMOUNT as f64) as usize;
        let mut raw_category_ids: HashSet<ID> = HashSet::new();
        while raw_category_ids.len() < categories_amount {
            let id = ID::random(&mut rng);
            raw_category_ids.insert(id);
        }
        let category_ids = raw_category_ids
            .iter()
            .map(|id| CategoryID::new(id.to_owned()))
            .collect::<HashSet<CategoryID<ID>>>();
        let weights = [10, 90];
        let dist = WeightedIndex::new(weights).ok().unwrap();
        let status = match dist.sample(&mut rng) {
            0 => Some(EventStatus::OnModeration),
            1 => Some(EventStatus::Published),
            _ => None,
        }
        .unwrap();

        let data = EventCreationData::new(
            title,
            description,
            UserID::new(raw_user_id),
            LocationID::new(raw_location_id),
            OrganizerID::new(raw_organizer_id),
            category_ids,
            coordinates,
            start_datetime,
            end_datetime,
            "/".to_string(),
        )
        .unwrap();
        let mut event = Self::new(EventID::new(id), data);
        event.set_status(status);
        event
    }
}
