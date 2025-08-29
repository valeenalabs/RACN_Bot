use confique::Config;
use rand::seq::SliceRandom;
use std::sync::LazyLock;
use regex::Regex;

static BORING_DRAMA: LazyLock<DramaGenerator> = LazyLock::new(||
	DramaGenerator::from_file("config/drama/boring_drama.toml").unwrap());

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
    person, room, location, space, event,
    activity, item, food, weekday, time_period,
    department, number, weekend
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
			result = re.replace_all(&result, |_: &regex::Captures| {
				Self::get_random_placeholder(category, &mut rng)
					.unwrap_or(&format!("{{{}}}", category.as_str()))
					.clone()
			}).to_string();
		}

		result
	}

	// CHANGED: Accept mutable RNG reference to avoid creating new RNG instances
	fn get_random_placeholder(category: &PlaceholderCategory, rng: &mut impl rand::Rng) -> Option<&'static String> {
		let items = BORING_DRAMA.get_category_items(category); // CHANGED: Removed unnecessary & reference
		items.choose(rng)
	}
}
