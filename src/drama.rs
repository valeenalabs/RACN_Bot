use confique::Config;
use rand::seq::SliceRandom;
use regex::Regex;
use std::sync::LazyLock;

static BORING_DRAMA: LazyLock<DramaGenerator> =
    LazyLock::new(|| DramaGenerator::from_file("config/drama/boring_drama.toml").unwrap());

static PIRACY_DRAMA: LazyLock<PiracyDrama> =
    LazyLock::new(|| PiracyDrama::from_file("config/drama/piracy_drama.toml").unwrap());

// Macro definition
macro_rules! define_placeholders {
    ($($category:ident),* $(,)?) => {
        #[derive(Debug, Config)]
        pub struct DramaGenerator {
            // Manually add phrases field for templates
            phrases: Vec<String>,
            // Generated placeholder fields
            $($category: Vec<String>,)*
        }

        #[derive(Debug, Clone, Hash, Eq, PartialEq)]
        enum PlaceholderCategory {
            $(
                #[allow(non_camel_case_types)]
                $category,
            )*
        }

        impl PlaceholderCategory {
            const ALL: &'static [PlaceholderCategory] = &[
                $(PlaceholderCategory::$category,)*
            ];

            fn as_str(&self) -> &'static str {
                match self {
                    $(PlaceholderCategory::$category => stringify!($category),)*
                }
            }
        }

        impl std::str::FromStr for PlaceholderCategory {
            type Err = String;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s.to_lowercase().as_str() {
                    $(stringify!($category) => Ok(PlaceholderCategory::$category),)*
                    _ => Err(format!("Unknown category: {}", s)),
                }
            }
        }

        impl DramaGenerator {
            fn get_category_items(&self, category: &PlaceholderCategory) -> &Vec<String> {
                match category {
                    $(PlaceholderCategory::$category => &self.$category,)*
                }
            }
        }
    };
}

define_placeholders!(
    person,
    room,
    location,
    space,
    event,
    activity,
    item,
    food,
    weekday,
    time_period,
    department,
    number,
    weekend
);

impl DramaGenerator {
    pub fn generate_drama() -> String {
        let mut rng = rand::thread_rng();
        let template = &BORING_DRAMA.phrases.choose(&mut rng);
        Self::replace_placeholders(template.unwrap())
    }

    // CHANGED: Use regex to replace each placeholder occurrence individually with different random values
    fn replace_placeholders(template: &str) -> String {
        let mut result = template.to_string();
        let mut rng = rand::thread_rng(); // CHANGED: Single RNG instance for better performance

        for category in PlaceholderCategory::ALL {
            let placeholder_pattern = format!(r"\{{{}\}}", regex::escape(category.as_str()));
            let re = Regex::new(&placeholder_pattern).unwrap();

            // CHANGED: Replace each match individually with a new random value
            result = re
                .replace_all(&result, |_: &regex::Captures| {
                    Self::get_random_placeholder(category, &mut rng)
                        .unwrap_or(&format!("{{{}}}", category.as_str()))
                        .clone()
                })
                .to_string();
        }

        result
    }

    // CHANGED: Accept mutable RNG reference to avoid creating new RNG instances
    fn get_random_placeholder(
        category: &PlaceholderCategory,
        rng: &mut impl rand::Rng,
    ) -> Option<&'static String> {
        let items = BORING_DRAMA.get_category_items(category); // CHANGED: Removed unnecessary & reference
        items.choose(rng)
    }
}

// ==========================
// Piracy Drama
// ==========================

#[derive(Config)]
pub struct PiracyDrama {
    people: Vec<String>,
    servers: Vec<String>,
    bsoftware: Vec<String>,
    phrases: Vec<String>,
}

impl PiracyDrama {
    pub fn generate_drama() -> String {
        let phrase = &PIRACY_DRAMA.phrases[fastrand::usize(..PIRACY_DRAMA.phrases.len())];
        let mut result = phrase.clone();

        // Replace each %s with a different random server
        while let Some(pos) = result.find("{server}") {
            let server = Self::generate_server();
            result.replace_range(pos..pos + 2, server);
        }

        // Replace each %p with a different random person
        while let Some(pos) = result.find("{person}") {
            let person = Self::generate_people();
            result.replace_range(pos..pos + 2, person);
        }

        // Replace each %b with a different random software
        while let Some(pos) = result.find("{bsoftware}") {
            let software = Self::generate_bsoftware();
            result.replace_range(pos..pos + 2, software);
        }

        result
    }

    fn generate_people() -> &'static str {
        let people_vec = &PIRACY_DRAMA.people;
        let rand = fastrand::usize(..people_vec.len());
        people_vec[rand].as_str()
    }

    fn generate_server() -> &'static str {
        let server_vec = &PIRACY_DRAMA.servers;
        let rand = fastrand::usize(..server_vec.len());
        server_vec[rand].as_str()
    }

    fn generate_bsoftware() -> &'static str {
        let bloatware_vec = &PIRACY_DRAMA.bsoftware;
        let rand = fastrand::usize(..bloatware_vec.len());
        bloatware_vec[rand].as_str()
    }
}
