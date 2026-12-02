use crate::structs::*;
use crate::utility::{css_url, format_bytes, js_url};
use crate::{BUCKET_LINK, SITE_LINK, SITE_NAME};
use bon::builder;
use maud::{DOCTYPE, PreEscaped, html};
use pony::number_format::format_number_i128;
use url::form_urlencoded;

#[builder]
fn html_builder(
	head: PreEscaped<String>, header: PreEscaped<String>, mane: PreEscaped<String>,
) -> String {
	let body_content = html! {
		header { (header) }
		main { (mane) }
	};
	let body = html! {body { (body_content) }};
	html!(
		(DOCTYPE) html lang = "en" {
			head { (head) }
			(body)
		}
	)
	.into()
}

pub fn user_settings_html(users: Vec<User>, sessions: Vec<Session>) -> String {
	let heading = "User Settings";
	let title: String = format!("{heading} - {SITE_NAME}");
	let description = "Authorized users, user updates, & user sessions.";
	let link = format!("{SITE_LINK}/user-settings");
	let mane = html! {
		h1 { (heading) }
		p { (description) }
		(authorized_user_html(users)) hr;
		(user_sessions_html(sessions))
	};
	html_builder()
		.head(head_html(&title, description, &link, None))
		.header(header_html(Pages::User, true))
		.mane(mane)
		.call()
}

fn authorized_user_html(users: Vec<User>) -> PreEscaped<String> {
	html!(
		h2 { "Authorized Users" }
		p { "Update, remove, & add users." }
		p {
			"Authorized users can create, manage, and upload comics, so be \
			careful who you give access to this site. Once someone is added \
			to the list below they can login at "
			a href = "/login/fimfic" { "this" sup { "↗" } } " link."
		}
		h3 { "User List:" }
		p { "Click the buttons below to update or remove a user." }
		@for user in users {
			span class = "row" {
			(user_inline_html(&user))
			@let link = format!("/user/update/{}", user.id);
			(button_link("Update", &link))
			@let link = format!("/user/remove/{}", user.id);
			button
				class = "danger"
				onclick = (format!("openDialog({})", user.id))
					{ "Remove" }
			dialog id = (user.id) closedby = "any" {
				h2 { "Remove User" }
				p {
					"Are you sure you want to remove "
					(user.name)
					" from the authorized users list?"
				}
				span class = "spaced-row" {
					button onclick = (format!("closeDialog({})", user.id)) { "Close" }
					button
						type = "button"
						class = "danger"
						onclick = (format!("window.location.href='{link}';"))
							{ "Remove" }
				}
			}
		}
		}
		p { "This site pulls user information from Fimfiction. \
			If anyone updates their name or profile picture on Fimfiction, \
			we have no idea unless you click the button to re-fetch the data." }
		h3 { "Add Authorized User" }
		p { "Add a new authorized user with their Fimfiction ID below:" }
		form class = "row" method = "get" action = "/user/add" {
			label for = "id" { "User ID:" }
			(input_text_numeric_required("id", "id", 1, 6))
			button type = "submit" { "Add" }
		}
	)
}

pub fn user_sessions_html(sessions: Vec<Session>) -> PreEscaped<String> {
	html! {
		form method = "post" action = "/user/revoke-sessions" {
			h1 { "Sessions" }
			table role = "table" {
				caption role = "caption" { "Active User Sessions" }
				thead role = "rowgroup" {
					tr role = "row" {
						th role = "columnheader" { "Revoke?" }
						th role = "columnheader" { "User Agent" }
						th role = "columnheader" { "Created" }
						th role = "columnheader" { "Last Seen" }
					}
				}
				tbody role = "rowgroup" {
					(session_table_row(&sessions[0], 0))
					@for (num, session) in sessions.iter().enumerate().skip(1) {
						(session_table_row(session, num))
					}
				}
			}
			button type = "submit" { "Revoke Sessions" }
		}
	}
}

fn session_table_row(session: &Session, num: usize) -> PreEscaped<String> {
	html! (
		tr role = "row" {
			td role = "cell" data-cell = "Revoke: "
				{ input type = "checkbox" id = (num) name = (num) value = (session.token) {} }
			@if num == 0 {
				td role = "cell" data-cell = "User Agent: " { b { "(Active) " } (session.user_agent) }
			} @else {
				td role = "cell" data-cell = "User Agent: " { (session.user_agent) }
			}
			td role = "cell" data-cell = "Created: "
			{
				span class = "date" { (session.date_created.format("%y-%m-%d")) }
				span class = "time" { (session.date_created.format("%H:%M")) }
			}
			td role = "cell" data-cell = "Last Seen: "
			{
				span class = "date" { (session.last_seen.format("%y-%m-%d")) }
				span class = "time" { (session.last_seen.format("%H:%M")) }
			}
		}
	)
}

pub fn home_html(user: Option<User>) -> String {
	let heading = "Home";
	let title: String = format!("{heading} - {SITE_NAME}");
	let description = "Nothing to see here…";
	let mane = html! {
		h1 { (SITE_NAME) }
		p { (description) }
	};
	html_builder()
		.head(head_html(&title, description, SITE_LINK, None))
		.header(header_html(Pages::Home, user.is_some()))
		.mane(mane)
		.call()
}

pub fn comic_html(comics: Vec<(Comic, ComicPanelData)>, data: ComicData) -> String {
	let heading = "Comics";
	let title: String = format!("{heading} - {SITE_NAME}");
	let description = "Comic list, statistics and a new comic form.";
	let link = format!("{SITE_LINK}/comics");
	let mane = html! {
		h1 { (heading) }
		p { (description) }
		h2 { "New Comic" }
		form class = "row" method = "post" action = "/comics/new" {
			label for = "title" { "Title:" }
			(input_text_required("title", "title", 1, 256))
			button type = "submit" { "Create" }
		}
		h2 { "Comic Statistics" }
		p {
			b { "Comics: " }
			(data.comics)
			b { " Panels: " }
			(format_number_i128(data.panels.into()))
			b { " Panel Revisions: " }
			(format_number_i128(data.revisions.into())) br;
			b { "Bytes Original/Compressed: " }
			(&format_bytes(data.bytes_original))
			"/"
			(&format_bytes(data.bytes_compressed))
			b { " Page Hits: " }
			(format_number_i128(data.page_hits))
		}
		h2 { "Comic List" }
		@for (comic, panel_data) in comics {
			span class = "list-item" {
				h3 { a href = (format!("/comics/{}", comic.url_stub)) { (comic.title) sup { "↗" } } }
				p {
					b { "Panels: " }
					(panel_data.panel_count)
					b { " Bytes Original/Compressed: " }
					(&format_bytes(panel_data.bytes_original.into()))
					"/"
					(&format_bytes(panel_data.bytes_compressed.into()))
					b { " Page Hits: " }
					(format_number_i128(comic.page_hits.into()))
					" "
					a href = (format!("/comics/manage/{}", comic.url_stub)) { "Manage" sup { "↗" } }
				}
				p {
					b { "Created: " }
					(comic.date_created.format("%y-%m-%d %H:%M"))
					b { " Last Edit: " }
					(comic.date_modified.format("%y-%m-%d %H:%M"))
					@if let Some(date) = panel_data.latest_date {
						b { " Last Panel Edit: " }
						(date.format("%y-%m-%d %H:%M"))
					}
				}
			}
		}
	};
	html_builder()
		.head(head_html(&title, description, &link, None))
		.header(header_html(Pages::Comics, true))
		.mane(mane)
		.call()
}

pub fn manage_comic_html(comic: Comic, panels: Vec<Panel>) -> String {
	let heading = format!("{} - Manage", comic.title);
	let title: String = format!("{heading} - {SITE_NAME}");
	let description = "Comic and panel management.";
	let link = format!("{SITE_LINK}/comics/manage/{}", comic.url_stub);
	let mane = html! {
		h1 { a href = (comic.link()) { (comic.title) sup { "↗" } } " - Manage" }
		p { (description) }
		h2 { "Comic Settings" }
		p { "Rename the comic. (Updates the link in the process.)" }
		form class = "row" method = "get" action = (format!("/comics/rename/{}", comic.id)) {
			label for = "title" { "Title:" }
			(input_text_required("title", "title", 1, 256))
			button type = "submit" { "Rename" }
		}
		p { "Fimfiction blog link." }
		form class = "row" method = "get" action = (format!("/comics/update/{}/blog-url", comic.id)) {
			label for = "blog_url" { "Link:" }
			(input_text_value_required("blog_url", "blog_url", 1, 256, &comic.fimfic_blog_url))
			button type = "submit" { "Update" }
		}
		p { "Fimfiction blog cutoff panel." }
		form class = "row" method = "get" action = (format!("/comics/update/{}/blog-cutoff", comic.id)) {
			label for = "blog_cutoff" { "Cutoff panel:" }
			select id = "blog_cutoff" name = "blog_cutoff" {
				option value = "none" { "None" }
				@if let Some(setting) = comic.blog_cutoff_panel {
					@for panel in &panels {
						@match setting == panel.number {
							true => option value = (panel.number) selected { (panel.number) },
							false => option value = (panel.number) { (panel.number) },
						}
					}
				} @else {
					@for panel in &panels {
						option value = (panel.number) { (panel.number) }
					}
				}
			}
			button type = "submit" { "Update" }
		}
		p { "End panel for comment reminder." }
		form class = "row" method = "get" action = (format!("/comics/update/{}/end-panel", comic.id)) {
			label for = "end_panel" { "Ending panel:" }
			select id = "end_panel" name = "end_panel" {
				option value = "none" { "None" }
				@if let Some(setting) = comic.comic_end_panel {
					@for panel in &panels {
						@match setting == panel.number {
							true => option value = (panel.number) selected { (panel.number) },
							false => option value = (panel.number) { (panel.number) },
						}
					}
				} @else {
					@for panel in &panels {
						option value = (panel.number) { (panel.number) }
					}
				}
			}
			button type = "submit" { "Update" }
		}
		h2 { "Copy Data" }
		p { "Copy relevant data to the comic." }
		span class = "row" {
			button onclick = (format!(r#"copyText("{}")"#, comic.full_link())) { "Copy Link" }
			button onclick = (format!(r#"copyText("{}")"#, comic.title)) { "Copy Title" }
			button onclick = (format!("copyBbcode({})", comic.id)) { "Copy BBCode" }
		}
		h2 { "Deletions" }
		p { "Delete all panels and/or the comic as a whole." }
		span class = "row" {
			@if !panels.is_empty() {
				button class = "danger" onclick = r#"openDialog("delete-panels")"# { "Delete Panels" }
				dialog id = "delete-panels" closedby = "any" {
					h2 { "Delete Panels" }
					p {
						"Delete all "
						(panels.len())
						" panels for this comic."
					}
					span class = "row" {
						input type = "checkbox" id = "delete-panels-1" name = "delete-panels-1" autocomplete = "off" {}
						label for = "delete-panels-1" { "Are you sure?" }
					}
					span class = "row" {
						input type = "checkbox" id = "delete-panels-2" name = "delete-panels-2" autocomplete = "off" {}
						label for = "delete-panels-2" { "Are you super sure?" }
					}
					span class = "row" {
						input type = "checkbox" id = "delete-panels-3" name = "delete-panels-3" autocomplete = "off" {}
						label for = "delete-panels-3" { "Are you super-duper sure?" }
					}
					span class = "spaced-row" {
						button onclick = r#"closeDialog("delete-panels")"# { "Close" }
						button
							class = "danger"
							onclick = r#"deleteData("panels")"#
							{ "Delete" }
					}
				}
			}
			button class = "danger" onclick = r#"openDialog("delete-comic")"# { "Delete Comic" }
			dialog id = "delete-comic" closedby = "any" {
				h2 { "Delete Comic" }
				p {
					"Delete the comic and all "
					(panels.len())
					" panels."
				}
				span class = "row" {
					input type = "checkbox" id = "delete-comic-1" name = "delete-comic-1" autocomplete = "off" {}
					label for = "delete-comic-1" { "Are you sure?" }
				}
				span class = "row" {
					input type = "checkbox" id = "delete-comic-2" name = "delete-comic-2" autocomplete = "off" {}
					label for = "delete-comic-2" { "Are you super sure?" }
				}
				span class = "row" {
					input type = "checkbox" id = "delete-comic-3" name = "delete-comic-3" autocomplete = "off" {}
					label for = "delete-comic-3" { "Are you super-duper sure?" }
				}
				span class = "spaced-row" {
					button onclick = r#"closeDialog("delete-comic")"# { "Close" }
					button
						class = "danger"
						onclick = r#"deleteData("comic")"#
						{ "Delete" }
				}
			}
		}
		h2 { "Upload Panels" }
		p { label { "Select and upload comic panels." } }
		input
			type = "file"
			id = "pony-up"
			accept = "image/png"
			class = "hidden"
			onchange = "previewFiles()"
			autocomplete = "off"
			multiple {}
		span class = "row" {
			button onclick = "selectFiles()" { "Select Files" }
			button
				class = "danger"
				onclick = "clearSelection()"
					{ "Clear Selection" }
			button onclick = "uploadFiles()" { "Upload Files" }
		}
		dialog id = "clear-selection" closedby = "any" {
			h2 { "Clear Selected Files" }
			p {
				"Are you sure you want to clear all "
				span id = "panel-count" {}
				" selected files for upload?"
			}
			span class = "spaced-row" {
				button onclick = r#"closeDialog("clear-selection")"# { "Close" }
				button
					type = "button"
					class = "danger"
					onclick = "clearFiles()"
						{ "Clear" }
			}
		}
		div id = "preview-panels" class = "manage-panels" {}
		h2 { "Active Panels" }
		div id = "active-panels" class = "manage-panels" {
			@for panel in panels {
				div
					id = (format!("active-{}", panel.number))
					data-panel-number = (panel.number)
					class = "panel-div" {
					img class = "panel" src = (format!("{BUCKET_LINK}/{}", panel.key())) loading = "lazy" {}
					div class = "panel-info" {
						p {
							b { "Number: " }
							(panel.number)
							b { " Revision: " }
							(panel.revision)
							b { " Bytes Original/Compressed: " }
							(format_bytes(panel.bytes_original.into()))
							"/"
							(format_bytes(panel.bytes_compressed.into()))
							br;
							b { "Created: " }
							(&panel.date_created.format("%y-%m-%d %H:%M"))
							b { " Modified: " }
							(&panel.date_modified.format("%y-%m-%d %H:%M"))
						}
						button
							class = "danger"
							onclick = (format!(r#"openDialog({})"#, panel.number))
							{ "Delete" }
					}
					dialog id = (panel.number) closedby = "any" {
						h2 { "Delete Panel" }
						img src = (format!("{BUCKET_LINK}/{}", panel.key())) loading = "lazy" {}
						p { "Are you sure you want to delete delete this panel?" }
						span class = "spaced-row" {
							button
								onclick = (format!("closeDialog({})", panel.number))
								{ "Close" }
							button
								class = "danger"
								onclick = (format!("deletePanel({})", panel.number))
								{ "Delete" }
						}
					}
				}
			}
		}
		dialog id = "panel-upload" closedby = "none" data-comic-id = (comic.id) {
				h2 { "Automating Panels" }
				img id = "upload-preview" class = "upload-preview" {}
				p { "The panel above is being:" }
				ol {
					li { "Uploaded to the server." }
					li { "Compressed on the server." }
					li { "Uploaded to online storage." }
				}
				label for = "progress" {
					p {
						"Panel Progress: "
						span id = "panel-index" { "1" }
						"/"
						span id = "panel-total" {}
						", "
						span id = "panel-percent" { "0.00" }
						"%"
					}
				}
				progress id = "progress" {} br;
				p {
					"Runtime: "
					span id = "runtime" { "0 seconds" }
				}
				p {
					"Time remaining: "
					span id = "time-left" { "Calculating…" }
				}
				p {
					"Hit the cancel button to stop uploads "
					"after the current panel has completed."
				}
				button
					type = "button"
					class = "danger"
					onclick = "cancelUpload()"
						{ "Cancel" }
			}
	};
	html_builder()
		.head(head_html(&title, description, &link, None))
		.header(header_html(Pages::Comics, true))
		.mane(mane)
		.call()
}

pub fn read_comic_html(
	comic: Comic, panels: Vec<Panel>, panel: Option<String>, admin: bool,
) -> String {
	let heading = comic.title.to_string();
	let title: String = format!("{heading} - {SITE_NAME}");
	let description = "Comics by Aragón";
	let link = format!("{SITE_LINK}/comics/{}", comic.url_stub);
	let panel = panel.map(EmbedImage::Panel);
	let mane = html! {
		h1 { (heading) }
		@for panel in panels {
			div id = (panel.number) class = "panel" {
				img src = (format!("{BUCKET_LINK}/{}", panel.key()))
					loading = "lazy" width = (panel.width) height = (panel.height) {}
			}
			@if let Some(ref blog_url) = comic.fimfic_blog_url &&
				let Some(number) = comic.comic_end_panel
				&& number == panel.number {
				div class = "comment-reminder" {
					p {
						"Thank you for reading my comic! If you decide to stop reading here, "
						"I would appreciate any comments left on my blog for this comic on Fimfiction."
					}
					h2 { a href = (format!("{blog_url}#add_comment_box")) { "Click here to leave a comment!" sup { "↗" } } }
					h2 { a href = (format!("{blog_url}#story_comments")) { "Click here to read all comments!" sup { "↗" } } }
				}
			}
		}
		@if let Some(ref blog_url) = comic.fimfic_blog_url {
			div class = "comment-reminder" {
				p {
					"Thank you for reading my comic! If you would be so kind, I appreciate "
					"any comments left on my blog for this comic on Fimfiction."
				}
				h2 { a href = (format!("{blog_url}#add_comment_box")) { "Click here to leave a comment!" sup { "↗" } } }
				h2 { a href = (format!("{blog_url}#story_comments")) { "Click here to read all comments!" sup { "↗" } } }
			}
		}
		script { "scrollToPanel()" }
	};
	html_builder()
		.head(head_html(&title, description, &link, panel))
		.header(header_html(Pages::Comics, admin))
		.mane(mane)
		.call()
}

// HTML components go below this comment:

pub fn head_html(
	title: &str, description: &str, link: &str, image: Option<EmbedImage>,
) -> PreEscaped<String> {
	html! {
		title { (title) };
		meta charset = "UTF-8";
		meta http-equiv = "X-UA-Compatible" content = "IE=edge";
		meta name = "viewport" content = "width=device-width,initial-scale=1";
		meta name = "theme-color" content = "#ffb58a";
		link rel = "stylesheet" href = (css_url());
		link rel = "canonical" href = (link);
		meta property = "og:title" content = (title);
		meta property = "og:description" content = (description);
		meta property = "og:url" content = (link);
		meta property = "og:type" content = "website";
		meta property = "og:site_name" content = (SITE_NAME);
		@if let Some(image) = image {
			@let url = match image {
				EmbedImage::Icon(ref url) | EmbedImage::Panel(ref url) => url,
			};
			meta property = "og:image" content = (url);
			@if matches!(image, EmbedImage::Panel(_)) {
				meta name = "twitter:card" content = "summary_large_image";
			}
		}
		@let encode = encode_url(title);
		link
			rel = "alternate"
			type = "application/json+oembed"
			href = { (SITE_LINK) "/oembed?" (encode) };
		script src = (js_url()) {}

	}
}

fn encode_url(title: &str) -> String {
	let mut encode = form_urlencoded::Serializer::new(String::new());
	encode.append_pair("title", title);
	encode.finish()
}

fn header_html(page: Pages, admin: bool) -> PreEscaped<String> {
	html!(
		@if admin {
			nav {
				span class = "nav" {
					(header_link_html("/", "Home", page == Pages::Home))
					"•"
					(header_link_html("/user", "User", page == Pages::User))
					"•"
					(header_link_html("/comics", "Comics", page == Pages::Comics))
				}
			}
		}
	)
}

fn header_link_html(link: &str, text: &str, checked: bool) -> PreEscaped<String> {
	html!(
		@if checked {
			a href = (link) class = "underlined" { (text) }
		} @ else {
			a href = (link) { (text) }
		}
	)
}

fn input_text_required(id: &str, name: &str, min: u32, max: u32) -> PreEscaped<String> {
	html!	(
		input
			id = (id)
			type = "text"
			name = (name)
			minlength = (min)
			maxlength = (max)
			required {}
	)
}

fn input_text_value_required(
	id: &str, name: &str, min: u32, max: u32, value: &Option<String>,
) -> PreEscaped<String> {
	html!	(
		input
			id = (id)
			type = "text"
			name = (name)
			minlength = (min)
			maxlength = (max)
			value = (value.clone().unwrap_or_default())
			required {}
	)
}

fn input_text_numeric_required(id: &str, name: &str, min: u32, max: u32) -> PreEscaped<String> {
	html!	(
		input
			id = (id)
			type = "text"
			name = (name)
			inputmode = "numeric"
			pattern = r"\d*"
			minlength = (min)
			maxlength = (max)
			required {}
	)
}

fn button_link(text: &str, endpoint: &str) -> PreEscaped<String> {
	html! (
		button type = "button" onclick = (format!("window.location.href='{endpoint}';")) { (text) }
	)
}

fn user_inline_html(user: &User) -> PreEscaped<String> {
	html! {
		@if let Some(pfp_url) = &user.pfp_url {
			img src = (format!("{pfp_url}-32")) alt = (user.name) {}
			" - "
		}
		a href = (format!("https://www.fimfiction.net/user/{}/", user.id)) { (user.name) sup { "↗" } }
	}
}
