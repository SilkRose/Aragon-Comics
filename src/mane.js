function openDialog(id) {
	window.document.getElementById(id).showModal();
}

function closeDialog(id) {
	window.document.getElementById(id).close();
}

function selectFiles() {
	document.getElementById('pony-up').click();
}

function previewFiles() {
	const input = document.getElementById("pony-up");
	const files = Array.from(input.files);
	if (files.length == 0) {
		return;
	}
	files.sort((a, b) =>
		Number(a.name.toLowerCase().replace(".png", "")) -
		Number(b.name.toLowerCase().replace(".png", ""))
	);
	const sorted_files = new DataTransfer();
	for (const file of files) {
		sorted_files.items.add(file);
	}
	input.files = sorted_files.files;
	const preview = document.getElementById('preview-panels');
	if (preview) {
		preview.innerHTML = "";
	}
	for (const file of input.files) {
		const div = document.createElement("div");
		div.classList.add("panel-div");
		div.id = `preview-${file.name}`;
		const panel = document.createElement("img");
		panel.setAttribute("loading", "lazy");
		panel.src = URL.createObjectURL(file);
		div.appendChild(panel);
		const sub_div = document.createElement("div");
		sub_div.classList.add("panel-info");
		const p = document.createElement("p");
		p.innerHTML = `<b>Filename:</b> ${file.name}`;
		sub_div.appendChild(p);
		const button = document.createElement("button");
		button.classList.add("danger");
		button.textContent = "Remove";
		button.onclick = () => openDialog(file.name);
		sub_div.appendChild(button);
		div.appendChild(sub_div);
		const dialog = document.createElement("dialog");
		dialog.id = file.name;
		dialog.closedBy = "any";
		const dialog_title = document.createElement("h2");
		dialog_title.innerText = "Remove Panel";
		dialog.appendChild(dialog_title);
		let dialog_panel = document.createElement("img");
		dialog_panel.setAttribute("loading", "lazy");
		dialog_panel.src = URL.createObjectURL(file);
		dialog.appendChild(dialog_panel);
		const dialog_text = document.createElement("p");
		dialog_text.innerText = "Are you sure you want to remove this panel before it's uploaded?";
		dialog.appendChild(dialog_text);
		const dialog_span = document.createElement("span");
		dialog_span.classList.add("spaced-row");
		const dialog_close_button = document.createElement("button");
		dialog_close_button.textContent = "Close";
		dialog_close_button.onclick = () => closeDialog(file.name);
		dialog_span.appendChild(dialog_close_button);
		const dialog_remove_button = document.createElement("button");
		dialog_remove_button.classList.add("danger");
		dialog_remove_button.textContent = "Remove";
		dialog_remove_button.onclick = () => removeFile(file.name);
		dialog_span.appendChild(dialog_remove_button);
		dialog.appendChild(dialog_span);
		div.appendChild(dialog);
		preview.appendChild(div);
	}
}

function removeFile(name) {
	const input = document.getElementById("pony-up");
	const panel = document.getElementById(`preview-${name}`);
	const new_files = new DataTransfer();
	for (const file of input.files) {
		if (file.name !== name) {
			new_files.items.add(file);
		}
	}
	if (panel) {
		panel.remove();
	}
	input.files = new_files.files;
}

function clearSelection() {
	let count = document.getElementById('pony-up').files.length;
	if (count > 0) {
		document.getElementById("panel-count").innerText = count;
		openDialog("clear-selection");
	}
}

function clearFiles() {
	document.getElementById('pony-up').value = null;
	const preview = document.getElementById('preview-panels');
	if (preview) {
		preview.innerHTML = "";
	}
	closeDialog("clear-selection");
}

let abort_upload = false;

function cancelUpload() {
	abort_upload = true;
}

async function uploadFiles() {
	abort_upload = false;
	const upload = window.document.getElementById("panel-upload");
	const input = window.document.getElementById("pony-up");
	const files = input.files;
	const count = files.length;
	if (count == 0) {
		return;
	}
	const comic_id = upload.getAttribute("data-comic-id");
	const endpoint = `/comics/manage/${comic_id}/panel`;
	window.document.getElementById("panel-total").innerText = count;
	const panel_index = window.document.getElementById("panel-index");
	const panel_percent = window.document.getElementById("panel-percent");
	const panel_progress = document.getElementById("progress");
	panel_progress.max = count;
	const panel_preview = document.getElementById("upload-preview");
	const countdown = document.getElementById("time-left");
	const runtime = document.getElementById("runtime");
	const start_time = Date.now();
	setInterval(function () {
		let time = (new Date() - start_time) / 1000;
		let timer = calculateTime(time);
		runtime.innerHTML = timer;
	}, 500);
	upload.showModal();
	let i = 1;
	const times = [];
	let total_time = 0;
	let interval = null;
	for (const file of files) {
		const start_time = new Date();
		panel_index.innerText = i;
		panel_progress.value = i;
		if (abort_upload) {
			upload.close();
			break;
		}
		if (file.type !== "image/png") {
			alert("Invalid file in list!");
			break;
		}
		panel_preview.src = URL.createObjectURL(file);
		if (times.length) {
			const average = total_time / times.length;
			const remaining = average * (count - i);
			const target = new Date(Date.now() + remaining);
			if (!interval && i > 1 || i % 10 == 0) {
				if (interval) {
					clearInterval(interval);
				}
				interval = setInterval(function () {
					let remaining = Math.max(0, (target - new Date()) / 1000);
					let timer = calculateTime(remaining);
					countdown.innerHTML = timer;
					if (remaining <= 0) {
						clearInterval(interval);
						countdown.innerHTML = "soon™";
					}
				}, 500);
			}
		}
		try {
			await uploadFile(file, endpoint);
		} catch (error) {
			alert(error.message);
		}
		panel_percent.innerText = ((i++ / count) * 100).toFixed(2);
		const time = new Date() - start_time;
		total_time += time;
		times.push(time);
	}
	window.document.location.reload();
}

function calculateTime(time) {
	let days = Math.floor(time / 86400);
	let hours = Math.floor((time % 86400) / 3600);
	let minutes = Math.floor((time % 3600) / 60);
	let secs = Math.floor(time % 60);
	let parts = [];
	if (days) parts.push(formatPlural(days, "day"));
	if (hours) parts.push(formatPlural(hours, "hour"));
	if (minutes) parts.push(formatPlural(minutes, "minute"));
	if (secs) parts.push(formatPlural(secs, "second"));
	if (parts.length === 0) {
		parts.push("0 seconds");
	}
	return parts.join(", ");
}

function formatPlural(value, unit) {
	return `${value} ${unit}${value !== 1 ? "s" : ""}`;
}

function uploadFile(file, endpoint) {
	return new Promise((resolve, reject) => {
		const xhr = new XMLHttpRequest();
		xhr.open("POST", `${endpoint}/${file.name}`);
		xhr.setRequestHeader("Content-Type", "image/png");
		xhr.onload = () => {
			if (xhr.status < 200 || xhr.status >= 300) {
				return reject(new Error(`Error processing file: ${file.name}`));
			}
			return resolve(xhr.responseText);
		};
		xhr.onerror = () => {
			reject(new Error(`Failed to upload file: ${file.name}`));
		};
		xhr.send(file);
	});
}

async function deletePanel(number) {
	const panel = document.getElementById(`active-${number}`);
	const dialog = document.getElementById(number);
	try {
		await deleteReq(number);
	} catch (error) {
		alert(error.message);
	}
	dialog.close();
	panel.remove();
}

function deleteReq(panel_number) {
	const upload = window.document.getElementById("panel-upload");
	const comic_id = upload.getAttribute("data-comic-id");
	return new Promise((resolve, reject) => {
		const xhr = new XMLHttpRequest();
		xhr.open("DELETE", `/comics/manage/${comic_id}/panel/${panel_number}`);
		xhr.onload = () => {
			if (xhr.status < 200 || xhr.status >= 300) {
				return reject(new Error(`Error deleting panel: ${panel_number}`));
			}
			return resolve(xhr.responseText);
		};
		xhr.onerror = () => {
			reject(new Error(`Failed to delete panel: ${file.name}`));
		};
		xhr.send();
	});
}

function copyText(text) {
	navigator.clipboard.writeText(text);
}

async function copyBbcode(comic_id) {
	try {
		let bbcode = await bbcodeReq(comic_id);
		navigator.clipboard.writeText(bbcode);
	} catch (error) {
		alert(error.message);
	}
}

function bbcodeReq(comic_id) {
	return new Promise((resolve, reject) => {
		const xhr = new XMLHttpRequest();
		xhr.open("GET", `/comics/manage/${comic_id}/bbcode`);
		xhr.onload = () => {
			if (xhr.status < 200 || xhr.status >= 300) {
				return reject(new Error('Error getting bbcode.'));
			}
			return resolve(xhr.responseText);
		};
		xhr.onerror = () => {
			reject(new Error('Failed to get bbcode.'));
		};
		xhr.send();
	});
}

let abort_deletion = false;

function cancelDeletion() {
	abort_deletion = true;
}

async function deleteData(id) {
	abort_deletion = false;
	const upload = window.document.getElementById("panel-upload");
	const comic_id = upload.getAttribute("data-comic-id");
	const check1 = document.getElementById(`delete-${id}-1`).checked;
	const check2 = document.getElementById(`delete-${id}-2`).checked;
	const check3 = document.getElementById(`delete-${id}-3`).checked;
	if (!check1 || !check2 || !check3) {
		alert("Check all 3 checkboxes to perform this action.")
		return;
	}
	const panel_children = document.getElementById("active-panels").children;
	const count = panel_children.length;
	if (count == 0 && id == "panels") {
		alert("No panels to delete.")
		return;
	}
	const panels = Array.from(panel_children);
	panels.sort((a, b) =>
		Number(a.getAttribute("data-panel-number")) -
		Number(b.getAttribute("data-panel-number"))
	);
	const dialog = document.getElementById(`delete-${id}`);
	dialog.closedBy = "none";
	const new_dialog = document.createElement("dialog");
	const dialog_header = document.createElement("h2");
	dialog_header.innerText = dialog.firstChild.innerText;
	new_dialog.appendChild(dialog_header);
	const new_text = `<label for="delete-progress"><p>Deleting panel <span id="delete-index">1</span>/${count}</p></label>`;
	new_dialog.innerHTML += new_text;
	const progress = `<progress id="delete-progress" max="${count}"></progress>`;
	new_dialog.innerHTML += progress;
	const button = `<button class="danger" onclick="cancelDeletion()">Abort</button>`;
	new_dialog.innerHTML += button;
	dialog.innerHTML = new_dialog.innerHTML;
	const panel_index = window.document.getElementById("delete-index");
	const panel_progress = window.document.getElementById("delete-progress");
	let i = 1;
	for (const panel of panels) {
		if (abort_deletion) {
			dialog.close();
			window.document.location.reload();
			return;
		}
		panel_index.innerText = i;
		panel_progress.value = i;
		let number = panel.getAttribute("data-panel-number");
		console.log(number);
		try {
			await deleteReq(number);
		} catch (error) {
			alert(error.message);
		}
		panel.remove();
		i++;
	}
	if (id === "panels") {
		dialog.close();
	} else {
		window.document.location = `/comics/manage/${comic_id}/delete`;
	}
}

function scrollToPanel() {
	const params = new URLSearchParams(window.location.search);
	let panel = params.get("panel") ?? window.location.hash.slice(1);
	if (!panel) return;
	panel = panel.replace(/^panel-/, "");
	document.getElementById(panel)?.scrollIntoView({
		behavior: "auto",
		block: "center"
	});
}
