document.addEventListener("DOMContentLoaded", function () {
  highlightWithShiki();
});

async function highlightWithShiki() {
  const shiki = window.RmdvwrShiki;
  if (!shiki || typeof shiki.codeToHtml !== "function") {
    console.warn("Shiki bundle was not loaded");
    markSyntaxStatus("Shiki bundle was not loaded");
    return;
  }

  const blocks = Array.from(document.querySelectorAll("pre > code"));
  for (const code of blocks) {
    if (code.dataset.highlighted === "true" || code.classList.contains("language-mermaid")) {
      continue;
    }

    const pre = code.parentElement;
    const language = normalizeLanguage(resolveLanguage(code));
    const theme = resolveShikiTheme();

    try {
      const html = await shiki.codeToHtml(code.textContent, {
        lang: language,
        theme: theme
      });
      const holder = document.createElement("div");
      holder.innerHTML = html;
      const highlighted = holder.firstElementChild;
      if (highlighted) {
        highlighted.classList.add("shiki-block");
        pre.replaceWith(highlighted);
      }
    } catch (error) {
      console.warn("Shiki highlight failed:", language, error);
      markSyntaxStatus("Shiki highlight failed: " + language);
      code.dataset.highlighted = "true";
    }
  }
}

function normalizeLanguage(language) {
  if (language === "ps1" || language === "ps") {
    return "powershell";
  }
  if (!language || language === "text" || language === "plain") {
    return "txt";
  }
  return language;
}

function resolveLanguage(code) {
  for (const name of code.classList) {
    if (name.startsWith("language-")) {
      const language = name.slice("language-".length).toLowerCase();
      return language || "text";
    }
  }
  return "text";
}

function resolveShikiTheme() {
  const theme = document.body.dataset.theme || "system";

  if (theme === "dark") {
    return "github-dark";
  }

  if (theme === "light") {
    return "github-light";
  }

  if (window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches) {
    return "github-dark";
  }

  return "github-light";
}

function markSyntaxStatus(message) {
  document.body.dataset.syntaxStatus = message;
}
