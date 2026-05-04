use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use derive_builder::Builder;
use serde_inline_default::serde_inline_default;
use strum::{Display, EnumIter, EnumString};
use thiserror::Error;
use tracing::info;
use crate::brave_sdk::web::WebResult;

const API_URL: &str = "https://api.search.brave.com/res/v1/web/search";
static BRAVE_API_KEY: OnceLock<String> = OnceLock::new();


#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
	#[serde(rename = "type")]
	pub response_type: String,
	pub query: Query,
	pub web: Option<WebResult>
}


#[serde_inline_default]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Query {
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub original: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub show_strict_warning: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub altered: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub cleaned: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub safesearch: Option<SafeSearch>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub is_navigational: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub is_geolocal: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub local_decision: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub local_locations_idx: Option<u32>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub is_trending: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub is_news_breaking: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub ask_for_location: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub language: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub spellcheck_off: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	#[serde(rename = "lowercase")]
	pub country: Option<Country>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub bad_results: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub should_fallback: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub lat: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub long: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub postal_code: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub city: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub header_country: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub more_results_available: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub state: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub custom_location_label: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub reddit_cluster: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub summary_key: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub search_operators: Option<SearchOperators>,
}

#[derive(Error, Debug, Deserialize)]
pub enum SearchError {
	#[error("SearchResponse deserialization failed with code {status:?}: {err:?}")]
	DeserializeError {
		status: Option<u16>,
		err: String
	},
	#[error("Failed to deserialzie Error from response: {parse_err:?} (body: {body_text:?})")]
	ParseError {
		parse_err: String,
		body_text: String
	}
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
pub struct SearchRequest {
	/// The user’s search query term. Query can not be empty. Maximum of 400 characters and 50 words in the query.
	#[serde(rename = "q")]
	pub query: String,
	/// The 2 character country code where the search results come from.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = Some(Country::ALL))]
	pub country: Option<Country>,
	/// The 2 or more character language code for which the search results are provided.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = Some(SearchLang::EN))]
	pub search_lang: Option<SearchLang>,
	/// User interface language preferred in response. Usually of the format <language_code>-<country_code>
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub ui_lang: Option<String>,
	/// The number of search results returned in response. T
	/// The maximum is 20. The actual number delivered may be less than requested. Combine this
	/// parameter with offset to paginate search results.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(setter(into), default = Some(5))]
	pub count: Option<i32>,
	/// The zero based offset that indicates number of search result pages (count) to skip before returning the result.
	/// The default is 0 and the maximum is 9. The actual number delivered may be less than requested.
	/// Use this parameter along with the count parameter to page results.
	/// For example, if your user interface displays 10 search results per page, set count to 10 and offset to 0 to get the first page of results.
	/// For each subsequent page, increment offset by 1 (for example, 0, 1, 2). It is possible for multiple pages to include some overlap in results.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub offset: Option<i32>,
	/// Filters search results for adult content. The following values are supported:
	//
	//     off - No filtering is done.
	//     moderate - Filters explicit content, like images and videos, but allows adult domains in the search results.
	//     strict - Drops all adult content from search results.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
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
	#[builder(default = None)]
	pub freshness: Option<String>,
	/// Whether display strings (e.g. result snippets) should include decoration markers (e.g. highlighting characters).
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub text_decorations: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub result_filter: Option<Vec<String>>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub units: Option<Units>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub extra_snippets: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub summary: Option<bool>,
	/// Enable rich callback. Allows you to get real time rich results via a callback URL when they are relevant to your query.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub enable_rich_callback: Option<bool>,
	/// Include fetch metadata.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub include_fetch_metadata: Option<bool>,
	/// Whether to include search operators
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub operators: Option<bool>
}

#[serde_inline_default]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SearchHeaders {
	/// The latitude of the client’s geographical location in degrees, to provide relevant local results.
	/// The latitude must be greater than or equal to -90.0 degrees and less than or equal to +90.0 degrees.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-loc-last")]
	#[serde_inline_default(None)]
	pub x_loc_last: Option<f32>,
	/// The longitude of the client’s geographical location in degrees, to provide relevant local results.
	/// The longitude must be greater than or equal to -180.0 and less than or equal to +180.0 degrees.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-loc-long")]
	#[serde_inline_default(None)]
	pub x_loc_long: Option<f32>,
	/// The IANA timezone for the client’s device. For complete list of IANA timezones and location mappings see IANA Database and Geonames Database.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-loc-timezone")]
	#[serde_inline_default(None)]
	pub x_loc_timezone: Option<String>,
	/// The generic name of the client city.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-log-city")]
	#[serde_inline_default(None)]
	pub x_loc_city: Option<String>,
	/// A code which could be up to three characters, that represent the client’s state/region. The region is the first-level subdivision (the broadest or least specific) of the ISO 3166-2 code.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-log-state")]
	#[serde_inline_default(None)]
	pub x_loc_state: Option<String>,
	/// The name of the client’s state/region. The region is the first-level subdivision (the broadest or least specific) of the ISO 3166-2 code
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-log-state-name")]
	#[serde_inline_default(None)]
	pub x_loc_state_name: Option<String>,
	/// The two letter country code for the client’s country. For a list of country codes, see ISO 3166-1 alpha-2.
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-log-country")]
	#[serde_inline_default(None)]
	pub x_loc_country: Option<String>,
	/// The client's postal code
	#[serde(skip_serializing_if = "Option::is_none", rename = "x-loc-postal-code")]
	#[serde_inline_default(None)]
	pub x_loc_postal_code: Option<String>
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

#[derive(Serialize, Deserialize, Clone, Debug, EnumIter, EnumString, Display)]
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

#[derive(Serialize, Deserialize, Clone, Debug, EnumIter, EnumString, Display)]
#[serde(rename_all = "UPPERCASE")]
pub enum Country {
	AR,
	AU,
	AT,
	BE,
	BR,
	CA,
	Cl,
	Dk,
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
	ALL
}

impl SearchRequest {
    pub async fn send(
        &self,
        client: reqwest::Client,
    ) -> Result<SearchResponse, anyhow::Error> {
	    let api_key = BRAVE_API_KEY.get_or_init(|| {
		    dotenvy::var("BRAVE_API_KEY").expect("BRAVE_API_KEY not set!")
	    });

	    info!("SearchRequest received!");
	    let response = client
		    .post(API_URL)
		    .header("Accept", "application/json")
		    .header("Accept-Encoding", "gzip")
		    .header("X-Subscription-Token", api_key)
		    .header("Content-Type", "application/json")
		    .json(&self)
		    .send()
		    .await?;

	    info!("{}", response.status());

        self.handle_response(response).await
    }

	pub async fn handle_response(&self, res: reqwest::Response) -> Result<SearchResponse,
		anyhow::Error> {
		let status = res.status();
		let body_text = res.text().await.unwrap_or_else(|_| "(failed to read body".to_string());

		info!("{}", body_text);
		if status.is_success() {
			serde_json::from_str::<SearchResponse>(&body_text)
				.map_err(|err| {
					anyhow!(SearchError::DeserializeError { status: Some(status.as_u16()), err:
						err.to_string()})
				})
	 	} else {
			match serde_json::from_str::<SearchError>(&body_text) {
				Ok(err) => bail!(err),
				Err(parse_err) => bail!(SearchError::ParseError { parse_err: parse_err.to_string(),
					body_text })
			}
		}
	}
}
