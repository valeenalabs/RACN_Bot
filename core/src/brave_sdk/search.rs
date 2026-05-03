use derive_builder::Builder;
use derive_new::new;
use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SearchRequest {
	/// The user’s search query term. Query can not be empty. Maximum of 400 characters and 50 words in the query.
	#[serde(rename = "q")]
	pub query: String,
	/// The 2 character country code where the search results come from.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub country: Option<Country>,
	/// The 2 or more character language code for which the search results are provided.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub search_lang: Option<SearchLang>,
	/// User interface language preferred in response. Usually of the format <language_code>-<country_code>
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ui_lang: Option<String>,
	/// The number of search results returned in response. T
	/// The maximum is 20. The actual number delivered may be less than requested. Combine this
	/// parameter with offset to paginate search results.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub count: Option<i32>,
	/// The zero based offset that indicates number of search result pages (count) to skip before returning the result.
	/// The default is 0 and the maximum is 9. The actual number delivered may be less than requested.
	/// Use this parameter along with the count parameter to page results.
	/// For example, if your user interface displays 10 search results per page, set count to 10 and offset to 0 to get the first page of results.
	/// For each subsequent page, increment offset by 1 (for example, 0, 1, 2). It is possible for multiple pages to include some overlap in results.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub offset: Option<i32>,
	/// Filters search results for adult content. The following values are supported:
	//
	//     off - No filtering is done.
	//     moderate - Filters explicit content, like images and videos, but allows adult domains in the search results.
	//     strict - Drops all adult content from search results.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub safe_search: Option<SafeSearch>,
	/// Filters search results by page age. The age of a page is determined by the most relevant date reported by the content, such as its published or last modified date.
	/// The following values are supported:
	/// pd - Pages aged 24 hours or less.
	/// pw - Pages aged 7 days or less.
	/// pm - Pages aged 31 days or less.
	/// py - Pages aged 365 days or less.
	/// YYYY-MM-DDtoYYYY-MM-DD - A custom date range is also supported by specifying start and
	/// end dates e.g. 2022-04-01to2022-07-30.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub freshness: Option<String>,
	/// Whether display strings (e.g. result snippets) should include decoration markers (e.g. highlighting characters).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub text_decorations: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub result_filter: Option<Vec<String>>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub units: Option<Units>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub extra_snippets: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub summary: Option<bool>,
	/// Enable rich callback. Allows you to get real time rich results via a callback URL when they are relevant to your query.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub enable_rich_callback: Option<bool>,
	/// Include fetch metadata.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub include_fetch_metadata: Option<bool>,
	/// Whether to include search operators
	#[serde(skip_serializing_if = "Option::is_none")]
	pub operators: Option<bool>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SearchHeaders {
	/// The latitude of the client’s geographical location in degrees, to provide relevant local results.
	/// The latitude must be greater than or equal to -90.0 degrees and less than or equal to +90.0 degrees.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-loc-last")]
	pub x_loc_last: Option<f32>,
	/// The longitude of the client’s geographical location in degrees, to provide relevant local results.
	/// The longitude must be greater than or equal to -180.0 and less than or equal to +180.0 degrees.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-loc-long")]
	pub x_loc_long: Option<f32>,
	/// The IANA timezone for the client’s device. For complete list of IANA timezones and location mappings see IANA Database and Geonames Database.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-loc-timezone")]
	pub x_loc_timezone: Option<String>,
	/// The generic name of the client city.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-log-city")]
	pub x_loc_city: Option<String>,
	/// A code which could be up to three characters, that represent the client’s state/region. The region is the first-level subdivision (the broadest or least specific) of the ISO 3166-2 code.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-log-state")]
	pub x_loc_state: Option<String>,
	/// The name of the client’s state/region. The region is the first-level subdivision (the broadest or least specific) of the ISO 3166-2 code
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-log-state-name")]
	pub x_loc_state_name: Option<String>,
	/// The two letter country code for the client’s country. For a list of country codes, see ISO 3166-1 alpha-2.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-log-country")]
	pub x_loc_country: Option<String>,
	/// The client's postal code
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-loc-postal-code")]
	pub x_loc_postal_code: Option<String>
}

#[derive(Debug, Serialize, Deserialize, Clone, new)]
pub struct SearchResponse {
	#[serde(rename = "type")]
	pub response_type: String,
	pub query: Query,
}

#[derive(Debug, Serialize, Deserialize, Clone, new)]
pub struct Query {
	pub original: String,
	pub show_strict_warning: bool,
	pub altered: String,
	pub cleaned: String,
	pub safesearch: SafeSearch,
	pub is_navigational: bool,
	pub is_geolocal: bool,
	pub local_decision: String,
	pub local_locations_idx: u32,
	pub is_trending: bool,
	pub is_news_breaking: bool,
	pub ask_for_location: bool,
	pub language: String,
	pub spellcheck_off: bool,
	pub country: Country,
	pub bad_results: bool,
	pub should_fallback: bool,
	pub lat: String,
	pub long: String,
	pub postal_code: String,
	pub city: String,
	pub header_country: String,
	pub more_results_available: bool,
	pub state: String,
	pub custom_location_label: String,
	pub reddit_cluster: String,
	pub summary_key: String,
	pub search_operators: SearchOperators,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SearchOperators {
	pub applied: bool,
	pub cleaned_query: String,
	pub sites: Vec<String>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum Units {
	Imperial,
	Metric
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum SafeSearch {
	Off,
	Moderate,
	Strict,
}

#[derive(Serialize, Deserialize, Clone, Debug, EnumIter, Display)]
#[serde(rename_all = "lowercase")]
pub enum SearchLang {
	AR,
	EU,
	Bn,
	BG,
	CA,
	#[serde(rename = "zh-hans")]
	#[strum(serialize = "zh-hans")]
	ZhHans,
	#[serde(rename = "zh-hant")]
	#[strum(serialize = "zh-hant")]
	ZhHant,
	HR,
	CS,
	DA,
	NL,
	EN,
	#[serde(rename = "en-gb")]
	#[strum(serialize = "en-gb")]
	EnGB,
	ET,
	FI,
	FR,
	GL,
	DE,
	EL,
    GU,
	HE,
	HI,
	HU,
	IS,
	IT,
	JP,
	KN,
	KO,
	LV,
	LT,
	MS,
	ML,
	MR,
	NB,
	PL,
	#[strum(serialize = "pt-br")]
	#[serde(rename = "pt-br")]
	PtBR,
	#[strum(serialize = "pt-bt")]
	#[serde(rename = "pt-bt")]
	PtBt,
	PA,
	RO,
	RU,
	SR,
	SK,
	SL,
	ES,
	SV,
	TA,
	TE,
	TH,
	TR,
	UK,
	VI
}
#[derive(Serialize, Deserialize, Clone, Debug, EnumIter, Display)]
pub enum Country {
	AR,
	AU,
	AT,
	BE,
	BR,
	CA,
	CL,
	DK,
	FI,
	FR,
	DE,
	GR,
	HK,
	IN,
	ID,
	IT,
	JP,
	KR,
	MY,
	MX,
	NL,
	NZ,
	NO,
	CN,
	PL,
	PT,
	PH,
	RU,
	SA,
	ZA,
	ES,
	SE,
	CH,
	TW,
	TR,
	GB,
	US,
	ALL,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Discussions {
	#[serde(rename = "type")]
	search_type: SearchType,
	results: DiscussionsResult,
	mutated_by_goggles: bool
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DiscussionsResult {
	pub title: String,
	pub url: String,
	pub is_source_local: bool,
	pub is_source_both: bool,
	pub description: String,
	pub page_age: String,
	pub page_fetched: String,
	pub fetched_content_timestamp: i64,
	pub profile: SearchResultsProfile,
	pub language: String,
	pub family_friendly: bool,
	#[serde(rename = "type")]
	pub search_type: SearchType,
	pub subtype: String,
	pub is_live: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeepResults {
	pub news: DeepResultsNews,
	pub buttons: DeepResultsButtons,
	pub videos: DeepResultsVideos,
	pub images: DeepResultsImages
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeepResultsNews {
	pub title: String,
	pub url: String,
	pub is_source_local: bool,
	pub is_source_both: bool,
	pub description: String,
	pub page_age: String,
	pub page_fetched: String,
	pub fetched_content_timestamp: i64,
	pub profile: SearchResultsProfile,
	pub language: String,
	pub family_friendly: bool,
	pub meta_url: Vec<String>,
	pub source: String,
	pub breaking: bool,
	pub is_live: bool,
	pub thumbnail: Thumbnail,
	pub age: String,
	pub extra_snippets: Vec<String>,
	pub icons: Icons

}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FAQ {
	#[serde(rename = "type")]
	pub search_type: SearchType,
	pub results: FAQResults
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FAQResults {
	pub question: String,
	pub answer: String,
	pub title: String,
	pub url: String,
	pub meta_url: MetaUrl
}

pub mod infobox {
	pub use super::*;

	#[derive(Serialize, Deserialize, Debug, Clone)]
	pub struct InfoboxStruct {
		#[serde(rename = "type")]
		pub search_type: SearchType,
		pub results: InfoboxResults
	}

	#[derive(Serialize, Deserialize, Debug, Clone)]
	pub struct InfoboxResults {
		pub title: String,
		pub url: String,
		pub is_source_local: bool,
		pub is_source_both: bool,
		pub description: String,
		pub page_age: String,
		pub page_fetched: String,
		pub fetched_content_timestamp: i64,
		pub profile: SearchResultsProfile,
		pub language: String,
		pub family_friendly: bool,
		#[serde(rename = "type")]
		pub search_type: SearchType,
		pub position: i64,
		pub label: String,
		pub category: String,
		pub long_desc: String,
		pub thumbnail: Thumbnail,
		pub attributes: Vec<String>,
		pub profiles: Vec<SearchResultsProfile>,
		pub website_url: String,
		pub ratings: Ratings,
		pub providers: Providers,
		pub distance: Distance,
	}
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Distance {
	pub value: i64,
	pub units: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Providers {
	#[serde(rename = "type")]
	pub search_type: SearchType,
	pub name: String,
	pub url: String,
	pub long_name: String,
	pub img: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Ratings {
	#[serde(rename = "ratingValue")]
	pub rating_value: i64,
	#[serde(rename = "best_rating")]
	pub best_rating: i64,
	#[serde(rename = "review_count")]
	pub review_count: i64,
	pub profile: SearchResultsProfile,
	pub is_tripadvisor: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Icons {
	pub href: String,
	pub sizes: String,
	pub rel: String,
	#[serde(rename = "type")]
	pub icons_type: String,
	pub ext: String,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Thumbnail {
	pub src: String,
	pub alt: String,
	pub height: i64,
	pub width: i64,
	pub bg_color: String,
	pub original: String,
	pub logo: bool,
	pub duplicated: bool,
	pub theme: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeepResultsButtons {
	pub button_type: DeepResultsType,
	pub title: String,
	pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeepResultsVideos {
	pub title: String,
	pub url: String,
	pub is_source_local: bool,
	pub is_source_both: bool,
	pub description: String,
	pub page_age: String,
	pub page_fetched: String,
	pub fetched_content_timestamp: i64,
	pub profile: SearchResultsProfile,
	pub language: String,
	pub family_friendly: bool,
	#[serde(rename = "type")]
	pub deep_results_type: DeepResultsType,
	pub video: Video,
	pub meta_url: MetaUrl,
	pub age: String,
	pub publisher: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MetaUrl {
	pub scheme: String,
	pub netloc: String,
	pub hostname: String,
	pub favicon: String,
	pub path: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Video {
	pub duration: String,
	pub views: String,
	pub creator: String,
	pub publisher: String,
	pub thumbnail: Thumbnail,
	pub tags: Vec<String>,
	pub author: Author,
	pub requires_subscription: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Author {
	pub name: String,
	pub url: String,
	pub long_name: String,
	pub img: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeepResultsImages {
	pub thumbnail: Thumbnail,
	pub url: String,
	pub properties: ImageProperties
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImageProperties {
	pub url: String,
	pub resized: String,
	pub placeholder: String,
	pub height: i64,
	pub width: i64,
	pub format: String,
	pub content_size: String,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DeepResultsType {
	Button
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SearchResultsProfile {
	pub name: String,
	pub url: String,
	pub long_name: String,
	pub img: String
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum SearchType {
	Discussion,
	Search,
	Videos,
	FAQ,
	Infobox,
	Locations,
	Mixed,
	News,
	Summarizer,
	Rich
}