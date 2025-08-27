use confique::Config;
use std::sync::LazyLock;

static PIRACY_DRAMA: LazyLock<PiracyDrama> =
    LazyLock::new(|| PiracyDrama::from_file("config/drama/piracy_drama.toml").unwrap());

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
