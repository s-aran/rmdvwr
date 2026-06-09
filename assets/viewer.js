document.addEventListener("DOMContentLoaded", async function () {
  installKeyboardShortcuts();
  installFileDrop();

  const blocks = document.querySelectorAll("pre > code.language-mermaid");

  blocks.forEach(function (code) {
    const holder = document.createElement("div");
    holder.className = "mermaid";
    holder.textContent = code.textContent;
    code.parentElement.replaceWith(holder);
  });

  if (blocks.length === 0) {
    return;
  }

  if (!window.mermaid) {
    document.querySelectorAll(".mermaid").forEach(function (node) {
      node.classList.add("missing-mermaid");
      node.setAttribute("data-label", document.body.dataset.mermaidStatus || "Mermaid.js could not be loaded");
    });
    return;
  }

  mermaid.initialize({
    startOnLoad: false,
    securityLevel: "strict",
    theme: resolveMermaidTheme()
  });

  try {
    if (typeof mermaid.run === "function") {
      await mermaid.run({ querySelector: ".mermaid" });
    } else if (typeof mermaid.init === "function") {
      mermaid.init(undefined, document.querySelectorAll(".mermaid"));
    }
  } catch (error) {
    document.querySelectorAll(".mermaid").forEach(function (node) {
      node.classList.add("missing-mermaid");
      node.setAttribute("data-label", "Mermaid render error: " + error.message);
    });
  }
});

function installKeyboardShortcuts() {
  document.addEventListener("keydown", function (event) {
    const key = event.key.toLowerCase();

    if ((event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && key === "o") {
      event.preventDefault();
      postHostMessage({
        type: "app-command",
        command: "open"
      });
      return;
    }

    if ((event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && key === "r") {
      event.preventDefault();
      postHostMessage({
        type: "app-command",
        command: "reload"
      });
      return;
    }

    if ((event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && key === "w") {
      event.preventDefault();
      postHostMessage({
        type: "app-command",
        command: "raw"
      });
      return;
    }

    if ((event.ctrlKey || event.metaKey) && event.shiftKey && !event.altKey && key === "c") {
      event.preventDefault();
      postHostMessage({
        type: "app-command",
        command: "copy-raw"
      });
      return;
    }

    if ((event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && (event.key === "+" || event.key === "=")) {
      event.preventDefault();
      postHostMessage({
        type: "app-command",
        command: "font-up"
      });
      return;
    }

    if ((event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && event.key === "-") {
      event.preventDefault();
      postHostMessage({
        type: "app-command",
        command: "font-down"
      });
      return;
    }

    if (!event.ctrlKey && !event.metaKey && !event.shiftKey && !event.altKey && event.key === "F5") {
      event.preventDefault();
      postHostMessage({
        type: "app-command",
        command: "reload"
      });
    }
  });
}

function installFileDrop() {
  document.addEventListener("dragover", function (event) {
    if (event.dataTransfer && event.dataTransfer.types.includes("Files")) {
      event.preventDefault();
      event.dataTransfer.dropEffect = "copy";
    }
  });

  document.addEventListener("drop", async function (event) {
    if (!event.dataTransfer || !event.dataTransfer.files.length) {
      return;
    }

    event.preventDefault();

    const file = Array.from(event.dataTransfer.files).find(function (item) {
      const name = item.name.toLowerCase();
      return name.endsWith(".md") || name.endsWith(".markdown");
    });

    if (!file) {
      document.body.dataset.mermaidStatus = "Markdown file was not dropped";
      return;
    }

    const content = await file.text();
    postHostMessage({
      type: "drop-markdown",
      name: file.name,
      path: droppedFilePath(file, event.dataTransfer),
      content: content
    });
  });
}

function droppedFilePath(file, dataTransfer) {
  if (typeof file.path === "string" && file.path.length > 0) {
    return file.path;
  }

  for (const format of ["text/uri-list", "text/plain", "URL"]) {
    try {
      const value = dataTransfer.getData(format);
      if (value) {
        return value;
      }
    } catch (_) {
    }
  }

  return "";
}

function resolveMermaidTheme() {
  const theme = document.body.dataset.theme || "system";

  if (theme === "dark") {
    return "dark";
  }

  if (theme === "light") {
    return "default";
  }

  if (window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches) {
    return "dark";
  }

  return "default";
}

function postHostMessage(message) {
  const payload = JSON.stringify(message);

  if (window.rmdvwr && typeof window.rmdvwr.postMessage === "function") {
    window.rmdvwr.postMessage(payload);
    return;
  }

  if (window.chrome && window.chrome.webview && typeof window.chrome.webview.postMessage === "function") {
    window.chrome.webview.postMessage(payload);
  }
}
