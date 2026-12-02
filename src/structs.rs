use crate::{BUCKET_LINK, SITE_LINK};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Eq, Hash, PartialEq)]
pub struct User {
	pub id: i32,
	pub name: String,
	pub pfp_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Session {
	pub token: String,
	pub user_id: i32,
	pub user_agent: String,
	pub last_seen: DateTime<Utc>,
	pub date_created: DateTime<Utc>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum Pages {
	Home,
	User,
	Comics,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OEmbed {
	pub title: String,
}

#[derive(Debug, Clone)]
pub struct Comic {
	pub id: i32,
	pub title: String,
	pub url_stub: String,
	pub page_hits: i64,
	pub fimfic_blog_url: Option<String>,
	pub blog_cutoff_panel: Option<Decimal>,
	pub comic_end_panel: Option<Decimal>,
	pub date_modified: DateTime<Utc>,
	pub date_created: DateTime<Utc>,
}

impl Comic {
	pub fn link(&self) -> String {
		format!("/comics/{}", self.url_stub)
	}

	pub fn full_link(&self) -> String {
		format!("{SITE_LINK}/comics/{}", self.url_stub)
	}
}

#[derive(Debug, Clone)]
pub struct Panel {
	pub comic_id: i32,
	pub number: Decimal,
	pub width: i32,
	pub height: i32,
	pub revision: i32,
	pub bytes_original: i32,
	pub bytes_compressed: i32,
	pub date_modified: DateTime<Utc>,
	pub date_created: DateTime<Utc>,
}

impl Panel {
	pub fn key(&self) -> String {
		format!("{}/{}-{}", self.comic_id, self.number, self.revision)
	}

	pub fn previous_key(&self) -> String {
		format!("{}/{}-{}", self.comic_id, self.number, self.revision - 1)
	}

	pub fn link(&self) -> String {
		format!(
			"{BUCKET_LINK}/{}/{}-{}",
			self.comic_id, self.number, self.revision
		)
	}
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ComicPanelData {
	pub panel_count: usize,
	pub bytes_original: i32,
	pub bytes_compressed: i32,
	pub latest_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ComicData {
	pub comics: i64,
	pub panels: i64,
	pub revisions: i64,
	pub bytes_original: i64,
	pub bytes_compressed: i64,
	pub page_hits: i128,
}

pub enum EmbedImage {
	Icon(String),
	Panel(String),
}
