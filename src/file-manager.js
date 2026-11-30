export async function mountFileManager(root, invoke, lang) {
  if (!root) return;
  const uk = lang === "uk";
  const words = uk
    ? { title:"Файли", desc:"Керуйте файлами та папками Windows", path:"Шлях до теки", up:"Вгору", open:"Перейти", refresh:"Оновити", folder:"Нова тека", folderName:"Введіть назву теки", empty:"Ця тека порожня", name:"Назва", size:"Розмір", modified:"Змінено", error:"Помилка", folders:"тек", files:"файлів", created:"Теку створено" }
    : { title:"Files", desc:"Browse and manage Windows files and folders", path:"Folder path", up:"Up", open:"Go", refresh:"Refresh", folder:"New folder", folderName:"Enter folder name", empty:"This folder is empty", name:"Name", size:"Size", modified:"Modified", error:"Error", folders:"folders", files:"files", created:"Folder created" };
  let currentPath = null;
  root.innerHTML = '<div class="page-heading file-heading"><div class="eyebrow">UA OS · WORKSPACE</div><h1>' + words.title + '</h1><p>' + words.desc + '</p></div>' +
    '<div class="file-toolbar"><button class="tool-button" id="fm-up">↑ ' + words.up + '</button><input id="fm-path" class="path-input" placeholder="' + words.path + '" aria-label="' + words.path + '"><button class="tool-button primary" id="fm-go">' + words.open + '</button><button class="tool-button" id="fm-refresh">↻ ' + words.refresh + '</button><button class="tool-button" id="fm-new">＋ ' + words.folder + '</button></div>' +
    '<div class="file-list-wrap"><div class="file-list-header"><span>' + words.name + '</span><span>' + words.size + '</span><span>' + words.modified + '</span><span></span></div><div id="fm-list" class="file-list"></div></div><div id="fm-status" class="file-message" role="status"></div>';
  const pathInput = root.querySelector("#fm-path");
  const list = root.querySelector("#fm-list");
  const status = root.querySelector("#fm-status");
  function message(value, error) { status.textContent = value; status.classList.toggle("error", !!error); }
  function size(bytes) {
    if (!bytes) return "0 B";
    const units = ["B","KB","MB","GB","TB"];
    const i = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), 4);
    return (bytes / Math.pow(1024, i)).toFixed(i ? 1 : 0) + " " + units[i];
  }
  async function load(path) {
    list.innerHTML = '<div class="file-loading">' + words.refresh + '…</div>';
    try {
      const data = await invoke("list_directory", { path: path || null });
      currentPath = data.path;
      pathInput.value = currentPath;
      list.innerHTML = "";
      if (!data.entries.length) {
        list.innerHTML = '<div class="file-empty">' + words.empty + '</div>';
      } else {
        data.entries.forEach((entry) => {
          const row = document.createElement("div");
          row.className = "file-row";
          const name = document.createElement("span");
          name.className = "file-name";
          const glyph = document.createElement("span");
          glyph.className = "file-type-icon";
          glyph.textContent = entry.is_dir ? "📁" : "📄";
          const label = document.createElement("span");
          label.textContent = entry.name;
          name.append(glyph, label);
          const fileSize = document.createElement("span");
          fileSize.className = "file-size";
          fileSize.textContent = entry.is_dir ? "—" : size(entry.size);
          const modified = document.createElement("span");
          modified.className = "file-date";
          modified.textContent = entry.modified ? new Date(entry.modified * 1000).toLocaleString() : "—";
          const open = document.createElement("button");
          open.className = "file-open";
          open.type = "button";
          open.textContent = entry.is_dir ? "→" : "↗";
          open.title = entry.is_dir ? words.open : "Open";
          const activate = () => {
            if (entry.is_dir) load(entry.path);
            else invoke("open_path", { path: entry.path }).catch((e) => message(String(e), true));
          };
          row.addEventListener("dblclick", activate);
          open.addEventListener("click", activate);
          row.append(name, fileSize, modified, open);
          list.append(row);
        });
      }
      const folderCount = data.entries.filter((x) => x.is_dir).length;
      const fileCount = data.entries.length - folderCount;
      message(folderCount + " " + words.folders + " · " + fileCount + " " + words.files);
    } catch (error) {
      list.innerHTML = '<div class="file-empty error">' + words.error + ': ' + String(error) + '</div>';
      message(String(error), true);
    }
  }
  root.querySelector("#fm-go").addEventListener("click", () => load(pathInput.value.trim()));
  pathInput.addEventListener("keydown", (e) => { if (e.key === "Enter") load(pathInput.value.trim()); });
  root.querySelector("#fm-refresh").addEventListener("click", () => load(currentPath));
  root.querySelector("#fm-up").addEventListener("click", async () => {
    try { const data = await invoke("list_directory", { path: currentPath }); if (data.parent) load(data.parent); }
    catch (e) { message(String(e), true); }
  });
  root.querySelector("#fm-new").addEventListener("click", async () => {
    const name = window.prompt(words.folderName);
    if (!name) return;
    try { await invoke("create_directory", { parent: currentPath, name }); await load(currentPath); message(words.created); }
    catch (e) { message(String(e), true); }
  });
  await load(null);
}